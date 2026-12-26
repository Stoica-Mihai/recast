//! Patterns that look at what is before or after a match.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;

use predicates::str::contains;

use report::{one_line, report};
use support::{fixture, recast};

/// The steps of a search grow with the text, and the default limit of the
/// library was passed in a text of 700 KB without a match.
#[test]
fn a_rewrite_with_a_lookbehind_finds_nothing_on_a_second_run_in_a_small_and_a_large_file() {
    let line = "let value = compute(argument, 42); // ReadOutcome\n";
    let large = line.repeat(1_050_000 / line.len());
    for text in ["", &large] {
        let dir = fixture(&[("a.txt", &format!("{text}Outcome ReadOutcome\n"))]);
        let args = ["--apply", "(?<!Read)Outcome", "ReadOutcome", "a.txt"];
        assert_eq!(report(dir.path(), &args)["total_matches"], 1);
        let after = fs::read_to_string(dir.path().join("a.txt")).unwrap();
        assert!(after == format!("{text}ReadOutcome ReadOutcome\n"), "{} bytes", text.len());
        recast()
            .current_dir(dir.path())
            .args(args)
            .assert()
            .code(2)
            .stderr(contains("found 0, required at least 1"));
    }
}

#[test]
fn matches_that_share_what_is_between_them_are_all_rewritten() {
    let dir = fixture(&[("a.txt", " x x x ")]);
    report(dir.path(), &["--apply", r"(?<=\s)x(?=\s)", "y", "a.txt"]);
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), " y y y ");
}

#[test]
fn a_search_a_script_and_text_from_stdin_take_lookaround_too() {
    let dir =
        fixture(&[("a.txt", "fooBar foo_x\nFoo foobar\n"), ("mark.rhai", "captures[1] + \"!\"")]);
    let found = report(dir.path(), &["--search", "foo(?!bar)", "a.txt"]);
    let places = found["files"][0]["matches"].as_array().unwrap().iter();
    let places: Vec<_> = places.map(|place| (&place["line"], &place["column"])).collect();
    assert_eq!(places, [(&1.into(), &1.into()), (&1.into(), &8.into())]);

    let from_stdin = |args: &[&str], expected: &'static str| {
        recast()
            .current_dir(dir.path())
            .arg("--stdin")
            .args(args)
            .write_stdin("fooBar foo_x\nFoo foobar\n")
            .assert()
            .success()
            .stdout(expected);
    };
    from_stdin(&["(?<a>f)oo(?!bar)", "<$1${a}>"], "<ff>Bar <ff>_x\nFoo foobar\n");
    from_stdin(&["--word", "--ignore-case", "foo(?!_)", "X"], "fooBar foo_x\nX foobar\n");
    #[cfg(feature = "script")]
    {
        from_stdin(&["--script", "mark.rhai", "(f)oo(?!bar)", ""], "f!Bar f!_x\nFoo foobar\n");
        report(dir.path(), &["--apply", "--script", "mark.rhai", "(f)oo(?!bar)", "", "a.txt"]);
        let after = fs::read_to_string(dir.path().join("a.txt")).unwrap();
        assert_eq!(after, "f!Bar f!_x\nFoo foobar\n");
    }
}

/// `--at-least 0` accepts a run without a match, but not one that gave up.
#[test]
fn a_file_that_is_too_much_for_the_pattern_ends_the_run_and_nothing_is_written() {
    let large = "a".repeat(1_100_000);
    let dir = fixture(&[("a.txt", "xzzz\n"), ("large.txt", &large)]);
    let pattern = "(?<!q).+(?=zzz)";
    let message = "the limit for patterns with lookaround was reached in ./large.txt; make the \
                   pattern simpler, or leave that file out";
    for mode in [&["--apply", pattern, ""][..], &["--check", pattern, ""], &["--search", pattern]] {
        let args = [&["--json", "--at-least", "0"], mode, &["."]].concat();
        let run = recast().current_dir(dir.path()).args(&args).assert().code(3);
        let error = one_line(&run.get_output().stdout);
        assert_eq!(error["error"], "pattern_too_complex", "{args:?}: {error}");
        assert_eq!(error["message"], message, "{args:?}");
        assert_eq!(error["remedies"], serde_json::json!([]), "{args:?}");
    }
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "xzzz\n");
    recast()
        .args(["--stdin", "--at-least", "0", pattern, ""])
        .write_stdin(large)
        .assert()
        .code(3)
        .stdout("")
        .stderr(contains("was reached in the input; make the pattern simpler"));
}
