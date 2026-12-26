//! A quoted glob in place of a path.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/mode.rs"]
mod mode;
#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use predicates::prelude::*;
use predicates::str::contains;
use serde_json::{Value, json};
use tempfile::TempDir;

use mode::set_mode;
use report::{one_line, report};
use support::{fixture, recast};

/// The files that `foo` is found in, as they are shown.
fn found(dir: &Path, paths: &[&str]) -> Vec<String> {
    let found = report(dir, &[&["--search", "foo"], paths].concat());
    let files = found["files"].as_array().unwrap();
    files.iter().map(|file| file["path"].as_str().unwrap().to_owned()).collect()
}

/// The error of a run that is refused before it searches.
fn refused(dir: &Path, args: &[&str]) -> Value {
    let run = recast().current_dir(dir).arg("--json").args(args).assert().code(3);
    one_line(&run.get_output().stdout)
}

fn sources() -> TempDir {
    fixture(&[
        ("top.rs", "foo\n"),
        ("src/a.rs", "foo\n"),
        ("src/a.txt", "foo\n"),
        ("src/deep/er/b.rs", "foo\n"),
        ("tests/c.rs", "foo\n"),
    ])
}

#[test]
fn a_glob_is_a_path_in_every_mode() {
    let batch = fixture(&[(
        "batch.txt",
        r#"{"rewrites":[{"paths":["src/**/*.rs"],"rename":{"foo":"bar"}}]}"#,
    )]);
    let batch = batch.path().join("batch.txt");
    for args in [
        &["foo", "bar", "src/**/*.rs"][..],
        &["--rename", "foo=bar", "src/**/*.rs"],
        &["--batch", batch.to_str().unwrap()],
        #[cfg(feature = "lang-rust")]
        &["--lang", "rust", "--query", "(identifier) @root", "unused", "bar", "src/**/*.rs"],
    ] {
        let dir = sources();
        let preview = report(dir.path(), args);
        let changes = preview["changes"].as_array().unwrap();
        let paths: Vec<&str> = changes.iter().map(|file| file["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["src/a.rs", "src/deep/er/b.rs"], "{args:?}");

        let digest = preview["digest"].as_str().unwrap();
        report(dir.path(), &[&["--apply", "--expect", digest], args].concat());
        let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
        assert_eq!((read("src/a.rs"), read("src/deep/er/b.rs")), ("bar\n".into(), "bar\n".into()));
        for path in ["top.rs", "src/a.txt", "tests/c.rs"] {
            assert_eq!(read(path), "foo\n", "{args:?} changed {path}");
        }
    }
    let dir = sources();
    assert_eq!(found(dir.path(), &["src/**/*.rs"]), ["src/a.rs", "src/deep/er/b.rs"]);
}

#[test]
fn a_glob_matches_as_a_shell_expands_it() {
    let dir = sources();
    for (glob, expected) in [
        ("*.rs", &["top.rs"][..]),
        ("./*.rs", &["./top.rs"]),
        ("src/*.rs", &["src/a.rs"]),
        ("src/?.rs", &["src/a.rs"]),
        ("src/[a-c].*", &["src/a.rs", "src/a.txt"]),
        ("{src,tests}/*.rs", &["src/a.rs", "tests/c.rs"]),
        ("{src/deep,tests}/**/*.rs", &["src/deep/er/b.rs", "tests/c.rs"]),
        ("**/?.rs", &["src/a.rs", "src/deep/er/b.rs", "tests/c.rs"]),
        ("**/er/*", &["src/deep/er/b.rs"]),
        // A folder that matches is searched as a whole.
        ("src/d*", &["src/deep/er/b.rs"]),
        ("t*", &["tests/c.rs", "top.rs"]),
    ] {
        assert_eq!(found(dir.path(), &[glob]), expected, "{glob}");
    }
    let absolute = dir.path().join("src/*.rs");
    let expected = dir.path().join("src/a.rs");
    assert_eq!(found(dir.path(), &[absolute.to_str().unwrap()]), [expected.to_str().unwrap()]);
}

#[test]
fn what_each_glob_and_path_finds_is_put_together() {
    let dir = sources();
    let expected = ["src/a.txt", "tests/c.rs", "top.rs"];
    assert_eq!(found(dir.path(), &["*.rs", "tests", "src/*.txt"]), expected);
}

#[test]
fn a_file_that_a_glob_and_a_path_reach_is_counted_once() {
    let dir = sources();
    let args = ["--search", "foo", "src/**/*.rs", "src/a.rs", "src", "**/a.*"];
    let report = report(dir.path(), &args);
    assert_eq!((&report["files_scanned"], &report["total_matches"]), (&json!(3), &json!(3)));
}

#[test]
fn a_glob_that_finds_no_file_is_an_error_that_names_it() {
    let dir = sources();
    fs::create_dir(dir.path().join("empty")).unwrap();
    for args in [
        &["foo", "bar", "src/**/*.py"][..],
        &["--at-least", "0", "foo", "bar", "src/**/*.py"],
        // The paths that do lead somewhere do not hide the one that does not.
        &["--apply", "foo", "bar", "src/**/*.rs", "src/**/*.py", "."],
        &["--rename", "foo=bar", "src/**/*.py"],
        &["--search", "foo", "src/**/*.py"],
    ] {
        let error = refused(dir.path(), args);
        assert_eq!(error["error"], "no_file_matches", "{args:?}: {error}");
        assert_eq!(error["message"], "no file to search matches the path `src/**/*.py`");
        assert_eq!(error["remedies"], json!([]), "{args:?}");
    }
    assert_eq!(fs::read_to_string(dir.path().join("src/a.rs")).unwrap(), "foo\n");
    for glob in ["e*", "sr/*.rs", "src/**/*.rs/*", "srcs/**"] {
        assert_eq!(refused(dir.path(), &["foo", "bar", glob])["error"], "no_file_matches");
    }
    // Without a glob it stays what it was.
    assert_eq!(refused(dir.path(), &["foo", "bar", "missing.rs"])["error"], "walk");
}

#[test]
fn a_glob_reaches_hidden_and_ignored_files_only_when_told_to() {
    let dir = fixture(&[
        ("a.txt", "foo\n"),
        (".hidden.txt", "foo\n"),
        ("out/b.txt", "foo\n"),
        ("out/.both.log", "foo\n"),
        (".gitignore", "out\n"),
        (".git/c.txt", "foo\n"),
    ]);
    assert_eq!(found(dir.path(), &["**/*.txt"]), ["a.txt"]);
    assert_eq!(found(dir.path(), &["**/*.txt", "--hidden"]), [".hidden.txt", "a.txt"]);
    assert_eq!(found(dir.path(), &["**/*.txt", "--no-ignore"]), ["a.txt", "out/b.txt"]);
    // A folder that is named is entered, as it is without a glob.
    assert_eq!(found(dir.path(), &["out/*.txt"]), ["out/b.txt"]);
    assert_eq!(found(dir.path(), &[".git/*.txt"]), [".git/c.txt"]);

    for (glob, note, remedies) in [
        (".h*", "; the ones that do are hidden", json!(["hidden"])),
        ("o*/b.txt", "; the ones that do are ignored", json!(["no_ignore"])),
        ("**/.both.*", "; the ones that do are hidden or ignored", json!(["hidden", "no_ignore"])),
        (".g*/c.txt", "", json!([])),
    ] {
        let error = refused(dir.path(), &["foo", "bar", glob]);
        let expected = format!("no file to search matches the path `{glob}`{note}");
        assert_eq!(error["message"], expected);
        assert_eq!(error["remedies"], remedies, "{glob}");
    }
    recast()
        .current_dir(dir.path())
        .args(["foo", "bar", ".h*"])
        .assert()
        .code(3)
        .stderr(contains("; see --hidden\n"));
}

#[test]
fn a_real_name_wins_over_the_glob_it_looks_like() {
    let dir = fixture(&[
        ("a[1].txt", "foo\n"),
        ("a1.txt", "foo\n"),
        ("*.md", "foo\n"),
        ("b.md", "foo\n"),
        ("app/[id]/page.tsx", "foo\n"),
        ("app/i/page.tsx", "foo\n"),
        ("{x,y}/c.txt", "foo\n"),
        ("x/c.txt", "foo\n"),
    ]);
    for (path, expected) in [
        ("a[1].txt", "a[1].txt"),
        ("*.md", "*.md"),
        ("app/[id]", "app/[id]/page.tsx"),
        ("app/[id]/page.tsx", "app/[id]/page.tsx"),
        ("app/[id]/*.tsx", "app/[id]/page.tsx"),
        ("{x,y}/**/*.txt", "{x,y}/c.txt"),
        // An escaped sign stands for itself.
        (r"a\[1\].*", "a[1].txt"),
    ] {
        assert_eq!(found(dir.path(), &[path]), [expected], "{path}");
    }
}

#[test]
fn a_glob_opens_only_folders_that_can_lead_to_a_match() {
    let dir = fixture(&[
        ("a.txt", "foo\n"),
        ("src/b.txt", "foo\n"),
        ("src/closed/c.txt", "foo\n"),
        ("closed/d.txt", "foo\n"),
    ]);
    let _closed = set_mode(&dir.path().join("closed"), 0o000);
    let _below = set_mode(&dir.path().join("src/closed"), 0o000);
    let unreadable = |path: &str| {
        let report = report(dir.path(), &["--search", "foo", path]);
        report["skipped"]["unreadable"].as_u64().unwrap()
    };
    assert_eq!(unreadable("*.txt"), 0);
    assert_eq!(unreadable("s*/*.txt"), 0);
    assert_eq!(unreadable("s*/**/*.txt"), 1);
    assert_eq!(unreadable("**/*.txt"), 2);
}

#[test]
fn a_new_file_that_the_glob_matches_ends_an_approval() {
    let dir = sources();
    let args = ["foo", "bar", "src/**/*.rs"];
    let digest = |args: &[&str]| report(dir.path(), args)["digest"].as_str().unwrap().to_owned();
    let approved = digest(&args);
    // The scope is approved as it was typed.
    assert_ne!(digest(&["foo", "bar", "src/a.rs", "src/deep/er/b.rs"]), approved);

    fs::write(dir.path().join("src/other.txt"), "foo\n").unwrap();
    assert_eq!(digest(&args), approved);
    fs::write(dir.path().join("src/new.rs"), "").unwrap();
    let apply = [&["--apply", "--expect", &approved][..], &args].concat();
    assert_eq!(refused(dir.path(), &apply)["error"], "plan_digest_mismatch");
}

#[test]
fn near_misses_are_looked_for_within_the_glob() {
    let dir = fixture(&[
        ("a.txt", "FOO\n"),
        ("a.rs", "FOO\n"),
        (".b.txt", "foo\n"),
        (".b.rs", "foo\n"),
        ("sub/.c.txt", "foo\n"),
    ]);
    let near_misses = |paths: &[&str]| {
        let args = [&["--json", "foo", "bar"], paths].concat();
        let run = recast().current_dir(dir.path()).args(args).assert().code(2);
        one_line(&run.get_output().stdout)["near_misses"].clone()
    };
    assert_eq!(near_misses(&["*.txt"]), json!({"ignoring_case": 1, "in_hidden_files": 1}));
    assert_eq!(near_misses(&["**/*.txt"]), json!({"ignoring_case": 1, "in_hidden_files": 2}));
    // What two paths reach is counted once.
    let both = near_misses(&["*.txt", ".", "a.*"]);
    assert_eq!(both, json!({"ignoring_case": 2, "in_hidden_files": 3}));
}

#[test]
fn a_glob_works_together_with_the_filters() {
    let dir = sources();
    assert_eq!(found(dir.path(), &["src/*", "--type", "rust"]), ["src/a.rs", "src/deep/er/b.rs"]);
    // `--glob` counts from the folder in front of the first special character.
    let args = ["src/**/*.rs", "--glob", "!/deep"];
    assert_eq!(found(dir.path(), &args), ["src/a.rs"]);
}

#[test]
fn a_broken_glob_is_refused_by_name() {
    let dir = sources();
    let error = refused(dir.path(), &["foo", "bar", "src/[a"]);
    assert_eq!(error["error"], "invalid_glob");
    assert!(error["message"].as_str().unwrap().contains("'[a'"), "{error}");
}

#[test]
fn a_recovery_takes_no_glob() {
    let dir = sources();
    recast()
        .current_dir(dir.path())
        .args(["--recover", "src/*.rs"])
        .assert()
        .code(3)
        .stderr(contains("src/*.rs").and(contains("No such file")));
}
