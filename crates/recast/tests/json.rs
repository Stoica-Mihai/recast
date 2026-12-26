//! What `--json` prints, checked on the real program.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

mod support;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use support::{fixture, recast};

/// The default size limit for the diffs of one report, from json-schema.md.
const DEFAULT_LIMIT: usize = 32 * 1024;

/// Run in `dir` and parse the one line of JSON that must be on stdout.
fn report(dir: &Path, args: &[&str]) -> Value {
    let output = recast().current_dir(dir).arg("--json").args(args).assert().success();
    one_line(&output.get_output().stdout)
}

fn one_line(stdout: &[u8]) -> Value {
    let text = std::str::from_utf8(stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "stdout must hold one line: {text}");
    serde_json::from_str(text).unwrap()
}

/// The bytes of every diff in a report.
fn diff_bytes(report: &Value) -> usize {
    let changes = report["changes"].as_array().unwrap();
    changes.iter().filter_map(|change| change["diff"].as_str()).map(str::len).sum()
}

#[test]
fn a_preview_and_an_apply_list_each_file_with_its_matches_and_its_diff() {
    let dir = fixture(&[
        ("a.txt", "one\nFoo\n"),
        ("crlf.txt", "Foo\r\n"),
        ("open.txt", "Foo Foo"),
        ("other.txt", "nothing\n"),
    ]);
    let changes = json!([
        {
            "path": "a.txt",
            "matches": 1,
            "diff": "--- a/a.txt\n+++ b/a.txt\n@@ -1,2 +1,2 @@\n one\n-Foo\n+Bar\n",
        },
        {
            "path": "crlf.txt",
            "matches": 1,
            "diff": "--- a/crlf.txt\n+++ b/crlf.txt\n@@ -1 +1 @@\n-Foo\r\n+Bar\r\n",
        },
        {
            "path": "open.txt",
            "matches": 2,
            "diff": "--- a/open.txt\n+++ b/open.txt\n@@ -1 +1 @@\n-Foo Foo\n\\ No newline at end of file\n+Bar Bar\n\\ No newline at end of file\n",
        },
    ]);
    let paths = ["a.txt", "crlf.txt", "open.txt", "other.txt"];

    let preview = report(dir.path(), &[&["Foo", "Bar"][..], &paths].concat());
    assert_eq!(preview["kind"], "plan");
    assert_eq!(preview["files_changed"], 3);
    assert_eq!(preview["changes"], changes);
    assert_eq!(preview["diffs_truncated"], false);

    let apply = report(dir.path(), &[&["--apply", "Foo", "Bar"][..], &paths].concat());
    assert_eq!(apply["kind"], "apply");
    assert_eq!(apply["files_written"], 3);
    assert_eq!(apply["changes"], changes);
    assert_eq!(apply["diffs_truncated"], false);
    assert_eq!(fs::read_to_string(dir.path().join("open.txt")).unwrap(), "Bar Bar");
}

#[test]
fn a_run_that_changes_nothing_lists_no_files() {
    let dir = fixture(&[("a.txt", "other\n")]);
    for mode in [&[][..], &["--apply"]] {
        let args = [mode, &["--at-least", "0", "Foo", "Bar", "."]].concat();
        let report = report(dir.path(), &args);
        assert_eq!(report["outcome"], "already_applied");
        assert_eq!(report["changes"], json!([]));
        assert_eq!(report["diffs_truncated"], false);
    }
}

#[test]
fn diffs_are_cut_one_byte_past_the_limit_and_every_file_stays_listed() {
    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "Foo\n"), ("c.txt", "Foo\n")]);
    let whole = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-Foo\n+Bar\n".len();
    let run = |limit: usize| {
        report(dir.path(), &["--max-diff-bytes", &limit.to_string(), "Foo", "Bar", "."])
    };

    for limit in [3 * whole + 1, 3 * whole] {
        let fits = run(limit);
        assert_eq!(fits["diffs_truncated"], false, "limit {limit}");
        assert_eq!(diff_bytes(&fits), 3 * whole);
    }

    let cut = run(3 * whole - 1);
    assert_eq!(cut["diffs_truncated"], true);
    assert_eq!(cut["changes"].as_array().unwrap().len(), 3);
    assert_eq!(cut["changes"][1].get("diff_truncated"), None);
    assert_eq!(cut["changes"][2]["diff_truncated"], true);
    assert_eq!(cut["changes"][2]["diff"], "--- a/c.txt\n+++ b/c.txt\n@@ -1 +1 @@\n-Foo\n");

    let none = run(0);
    assert_eq!(none["diffs_truncated"], true);
    assert_eq!(none["changes"].as_array().unwrap().len(), 3);
    assert_eq!(none["changes"][0], json!({"path": "./a.txt", "matches": 1}));
}

#[test]
fn the_default_limit_holds_for_one_large_file_and_for_many_files() {
    // Three bytes a letter, so a cut inside a character would show.
    let line = "Foo \u{20ac}\u{20ac}\u{20ac}\r\n";
    let large = line.repeat(2_000);
    let many: Vec<(String, String)> =
        (0..300).map(|n| (format!("f{n:03}.txt"), line.repeat(20))).collect();
    let many: Vec<(&str, &str)> = many.iter().map(|(n, b)| (n.as_str(), b.as_str())).collect();

    for (files, matches) in [(vec![("large.txt", large.as_str())], 2_000), (many, 20)] {
        let dir = fixture(&files);
        for mode in [&[][..], &["--apply"]] {
            let report = report(dir.path(), &[mode, &["Foo", "Bar", "."]].concat());
            let changes = report["changes"].as_array().unwrap();
            assert_eq!(changes.len(), files.len());
            assert!(changes.iter().all(|change| change["matches"] == matches));
            assert_eq!(report["diffs_truncated"], true);
            let bytes = diff_bytes(&report);
            assert!(bytes <= DEFAULT_LIMIT, "{bytes}");
            assert!(bytes > DEFAULT_LIMIT - 100, "{bytes}");
            for diff in changes.iter().filter_map(|change| change["diff"].as_str()) {
                assert!(diff.ends_with('\n'), "cut inside a line: {diff:?}");
            }
        }
    }
}

#[test]
fn quiet_leaves_the_diffs_out_of_the_report() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    let report = report(dir.path(), &["--quiet", "Foo", "Bar", "a.txt"]);
    assert_eq!(report["changes"], json!([{"path": "a.txt", "matches": 1}]));
    assert_eq!(report["diffs_truncated"], true);
}

#[test]
fn an_approval_holds_whatever_the_diff_limit() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    let preview = report(dir.path(), &["--max-diff-bytes", "0", "Foo", "Bar", "a.txt"]);
    let digest = preview["digest"].as_str().unwrap();
    let apply = report(dir.path(), &["--apply", "--expect", digest, "Foo", "Bar", "a.txt"]);
    assert_eq!(apply["files_written"], 1);
}

// macOS refuses a file name that is not UTF-8.
#[cfg(target_os = "linux")]
#[test]
fn a_file_name_that_is_not_utf8_is_reported_after_the_apply() {
    use std::os::unix::ffi::OsStrExt;

    let dir = fixture(&[]);
    let target = dir.path().join(std::ffi::OsStr::from_bytes(b"a\xff.txt"));
    fs::write(&target, "Foo\n").unwrap();
    let apply = report(dir.path(), &["--apply", "Foo", "Bar", "."]);
    assert_eq!(apply["changes"][0]["path"], "./a\u{fffd}.txt");
    assert_eq!(fs::read_to_string(&target).unwrap(), "Bar\n");
}
