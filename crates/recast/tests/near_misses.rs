//! What a run says when nothing matched.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use predicates::prelude::*;
use predicates::str::contains;
use serde_json::{Value, json};
use tempfile::TempDir;

use report::one_line;
use support::{fixture, recast};

const NO_MATCH: &str = "match-count guard violated: found 0, required at least 1";

/// The error of a run in which nothing matched.
fn no_match(dir: &Path, args: &[&str]) -> Value {
    let run = recast().current_dir(dir).arg("--json").args(args).assert().code(2);
    let report = one_line(&run.get_output().stdout);
    assert_eq!(report["error"], "too_few_matches", "{args:?}: {report}");
    report
}

fn message(report: &Value) -> &str {
    report["message"].as_str().unwrap()
}

/// `foo` as a word is in none of the files that a plain run searches.
fn near_foo() -> TempDir {
    fixture(&[
        ("a.txt", "Foo FOO\nfoobar\n"),
        (".env", "foo\n"),
        ("target/b.txt", "foo foo\n"),
        ("target/.cache/c.txt", "foo foo foo\n"),
        (".gitignore", "target/\n"),
        (".git/config", "foo\n"),
    ])
}

#[test]
fn every_near_miss_is_counted_and_offered() {
    let dir = near_foo();
    for args in [
        &["--word", "foo", "x", "."][..],
        &["--word", "--literal", "foo", "x", "."],
        &["--word", "--check", "foo", "x", "."],
        &["--word", "--apply", "foo", "x", "."],
        &["--word", "--at-least", "3", "foo", "x", "."],
        &["--word", "--search", "foo", "."],
    ] {
        let report = no_match(dir.path(), args);
        assert_eq!(
            report["near_misses"],
            json!({
                "ignoring_case": 2,
                "without_word": 1,
                "in_hidden_files": 1,
                "in_ignored_files": 2,
                "in_hidden_and_ignored_files": 3,
            }),
            "{args:?}: {report}"
        );
        assert_eq!(
            report["remedies"],
            json!(["ignore_case", "without_word", "hidden", "no_ignore"])
        );
        assert!(
            message(&report).ends_with(
                "; there would be 2 match(es) ignoring case, 1 inside longer words, 1 in hidden \
                 files, 2 in ignored files, 3 in files that are both hidden and ignored"
            ),
            "{report}"
        );
    }
    recast()
        .current_dir(dir.path())
        .args(["--word", "foo", "x", "."])
        .assert()
        .code(2)
        .stderr(contains("; see --ignore-case / without --word / --hidden / --no-ignore\n"));
}

#[test]
fn a_near_miss_of_zero_is_left_out() {
    let dir = near_foo();
    let report = no_match(dir.path(), &["nowhere", "x", "."]);
    assert_eq!(report.get("near_misses"), None, "{report}");
    assert_eq!(report["remedies"], json!([]));
    assert_eq!(message(&report), NO_MATCH);
    recast()
        .current_dir(dir.path())
        .args(["nowhere", "x", "."])
        .assert()
        .code(2)
        .stderr(format!("recast: {NO_MATCH}\n"));
}

#[test]
fn what_is_already_switched_on_is_not_offered() {
    let dir = near_foo();
    for (args, near_misses, remedies) in [
        // `foobar` is a match without --word, so only case is left.
        (&["foobaR", "x", "."][..], json!({"ignoring_case": 1}), json!(["ignore_case"])),
        (
            &["--word", "--ignore-case", "foob", "x", "."],
            json!({"without_word": 1}),
            json!(["without_word"]),
        ),
        (
            &["--hidden", "foo foo", "x", "."],
            json!({"ignoring_case": 1, "in_ignored_files": 2}),
            json!(["ignore_case", "no_ignore"]),
        ),
        (&["--no-ignore", "^foo$", "x", "."], json!({"in_hidden_files": 1}), json!(["hidden"])),
    ] {
        let report = no_match(dir.path(), args);
        let found = report.get("near_misses").cloned().unwrap_or(json!({}));
        assert_eq!(found, near_misses, "{args:?}: {report}");
        assert_eq!(report["remedies"], remedies, "{args:?}: {report}");
    }
    let report = no_match(dir.path(), &["--hidden", "--no-ignore", "nowhere", "x", "."]);
    assert_eq!(report.get("near_misses"), None, "{report}");
}

#[test]
fn a_rename_and_a_batch_count_what_they_have_no_option_for() {
    let dir = near_foo();
    let batch = r#"{"rewrites":[{"paths":["."],"rename":{"foo":"x"}},
                                {"paths":["a.txt"],"rename":{"fo":"y"}}]}"#;
    fs::write(dir.path().join("batch.txt"), batch).unwrap();
    for (args, without_word) in [
        (&["--rename", "foo=x", "."][..], 1),
        // `Foo`, `FOO` and `foobar` hold `fo` once each, whatever the case.
        (&["--batch", "batch.txt"], 2),
    ] {
        fs::write(dir.path().join(".gitignore"), "target/\nbatch.txt\n").unwrap();
        let report = no_match(dir.path(), args);
        let near_misses = &report["near_misses"];
        assert_eq!(near_misses["ignoring_case"], 2, "{args:?}: {report}");
        assert_eq!(near_misses["without_word"], without_word, "{args:?}: {report}");
        assert_eq!(near_misses["in_hidden_files"], 1, "{args:?}: {report}");
        assert_eq!(report["remedies"], json!(["hidden", "no_ignore"]), "{args:?}: {report}");
    }
}

#[cfg(feature = "script")]
#[test]
fn a_script_run_counts_near_misses_without_running_the_script() {
    let dir = fixture(&[("a.txt", "FOO\n"), (".env", "foo\n")]);
    let scripts = fixture(&[("fail.txt", "throw \"must not run\"")]);
    let script = scripts.path().join("fail.txt");
    let report = no_match(dir.path(), &["--script", script.to_str().unwrap(), "foo", "", "."]);
    assert_eq!(report["near_misses"], json!({"ignoring_case": 1, "in_hidden_files": 1}));
}

#[cfg(feature = "lang-rust")]
#[test]
fn a_structural_run_counts_matches_in_the_files_it_left_out() {
    let dir = fixture(&[
        ("a.rs", "fn Other() {}\n"),
        (".hidden.rs", "fn wanted() {}\n"),
        ("target/b.rs", "fn wanted() {}\nmod m { fn wanted() {} }\n"),
        (".gitignore", "target/\n"),
    ]);
    let pattern = ["--lang", "rust", "--ast", "fn wanted() {}"];
    for rest in [&["ignored", "fn new_name() {}", "."][..], &["--search", "."]] {
        let args = [&pattern[..], rest].concat();
        // A structural search takes the first positional as the pattern.
        let args = if rest[0] == "--search" {
            [&args[..4], &["--search", "x", "."]].concat()
        } else {
            args
        };
        let report = no_match(dir.path(), &args);
        assert_eq!(
            report["near_misses"],
            json!({"in_hidden_files": 1, "in_ignored_files": 2}),
            "{args:?}: {report}"
        );
        assert_eq!(report["remedies"], json!(["hidden", "no_ignore"]));
    }
}

#[test]
fn a_run_over_stdin_looks_at_the_text_and_at_no_file() {
    let dir = fixture(&[(".env", "foo\n")]);
    let run = |args: &[&str], input: &str| {
        let mut run = recast();
        run.current_dir(dir.path()).arg("--stdin").args(args).write_stdin(input.to_owned());
        String::from_utf8(run.assert().code(2).get_output().stderr.clone()).unwrap()
    };
    let word = run(&["--word", "foo", "x"], "Foo\nfoobar\n");
    let expected = format!(
        "recast: {NO_MATCH}; there would be 1 match(es) ignoring case, 1 inside longer words; \
         see --ignore-case / without --word\n"
    );
    assert_eq!(word, expected);
    let rename = run(&["--rename", "foo=x"], "Foo\n");
    assert_eq!(rename, format!("recast: {NO_MATCH}; there would be 1 match(es) ignoring case\n"));
    let line_end = run(&["foo$", "x"], "foo\r\n");
    assert!(line_end.contains("CR LF"), "{line_end}");
}

#[test]
fn a_pattern_that_only_misses_the_line_ends_is_told_so() {
    let dir = fixture(&[("a.txt", "the end\r\nthe end\r\n"), ("b.txt", "other\n")]);
    for (args, count) in [
        (&["end$", "x", "."][..], 2),
        (&["--search", "end\nthe"], 1),
        (&["--literal", "end\nthe", "x"], 1),
    ] {
        let report = no_match(dir.path(), args);
        assert_eq!(report["near_misses"], json!({"with_lf_line_ends": count}), "{report}");
        assert_eq!(report["remedies"], json!([]), "{report}");
        let expected = format!(
            "{NO_MATCH}; {count} match(es) fail only because the lines end in CR LF, which `\\r?$` \
             and `\\r?\\n` allow for"
        );
        assert_eq!(message(&report), expected);
    }
    // The advice works.
    assert_eq!(report::report(dir.path(), &[r"end\r?$", "x", "."])["total_matches"], 2);
    // Lines that end in LF alone are no reason.
    let dir = fixture(&[("a.txt", "the end \n")]);
    assert_eq!(no_match(dir.path(), &["end$", "x", "."]).get("near_misses"), None);
}

/// `found 0` alone says that the text is not there.
#[test]
fn matches_that_the_replacement_leaves_alone_are_named() {
    let dir = fixture(&[("a.txt", "Foo foo\n")]);
    let report = no_match(dir.path(), &["Foo", "Foo", "."]);
    assert_eq!(report["near_misses"], json!({"unchanged": 1, "ignoring_case": 1}));
    let expected = "; 1 match(es) already read as the replacement does; there would be 1 \
                    match(es) ignoring case";
    assert_eq!(message(&report), format!("{NO_MATCH}{expected}"));
}

#[cfg(feature = "lang-rust")]
#[test]
fn matches_that_a_template_leaves_alone_are_named() {
    let dir = fixture(&[("a.rs", "fn same() {}\n")]);
    let args = ["--lang", "rust", "--ast", "fn same() {}", "unused", "fn same() {}", "."];
    assert_eq!(no_match(dir.path(), &args)["near_misses"], json!({"unchanged": 1}));
}

#[test]
fn the_search_of_a_large_ignored_folder_stops_and_says_so() {
    let dir =
        fixture(&[("a.txt", "x\n"), (".gitignore", "target/\nnear.txt\n"), ("near.txt", "foo\n")]);
    let deep = dir.path().join("target/deep/deeper");
    fs::create_dir_all(&deep).unwrap();
    // `.gitignore`, `near.txt`, `target`, `deep` and `deeper` count as well.
    for n in 0..9_995 {
        fs::write(deep.join(n.to_string()), "").unwrap();
    }
    let args = ["foo", "x", "."];
    let whole = no_match(dir.path(), &args);
    assert_eq!(whole["near_misses"], json!({"in_ignored_files": 1}));

    fs::write(deep.join("one_more"), "foo\n").unwrap();
    let cut = no_match(dir.path(), &args);
    // What is near the top is searched first.
    assert_eq!(cut["near_misses"], json!({"in_ignored_files": 1, "incomplete": true}));
    assert!(
        message(&cut).ends_with("; the search of hidden and ignored files stopped at its limit"),
        "{cut}"
    );
    // Zero matches there does not mean none.
    let nothing = no_match(dir.path(), &["nowhere", "x", "."]);
    assert_eq!(nothing["near_misses"], json!({"incomplete": true}));
    assert_eq!(nothing["remedies"], json!([]));
}

#[test]
fn a_run_that_may_match_nothing_is_not_explained() {
    let dir = near_foo();
    recast()
        .current_dir(dir.path())
        .args(["--word", "--at-least", "0", "foo", "x", "."])
        .assert()
        .success()
        .stdout(contains("already applied").and(contains("case").not()))
        .stderr("");
}
