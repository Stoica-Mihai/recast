//! What `--json` prints, checked on the real program.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/mode.rs"]
mod mode;
#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;

use predicates::str::contains;
use serde_json::{Value, json};

use mode::set_mode;
use report::{one_line, report};
use support::{fixture, recast};

/// The default size limit for the diffs of one report, from json-schema.md.
const DEFAULT_LIMIT: usize = 32 * 1024;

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

/// One file that is searched is enough for `already_applied`.
#[test]
fn a_run_that_searched_no_file_says_so_and_not_that_it_is_done() {
    let dir = fixture(&[("binary/a.bin", "a\0b"), ("mixed/a.bin", "a\0b"), ("mixed/b.txt", "b\n")]);
    fs::create_dir(dir.path().join("empty")).unwrap();
    for (folder, outcome) in [
        ("empty", "nothing_searched"),
        ("binary", "nothing_searched"),
        ("mixed", "already_applied"),
    ] {
        for mode in [&[][..], &["--apply"], &["--check"]] {
            let args = [mode, &["--at-least", "0", "Foo", "Bar", folder]].concat();
            assert_eq!(report(dir.path(), &args)["outcome"], outcome, "{args:?}");
        }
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

/// An apply into a read-only folder failed with nothing on stdout, and so did
/// any error that did not come from building the plan.
#[test]
fn every_error_is_one_json_line_with_json_and_plain_text_without() {
    let dir = fixture(&[
        ("a.txt", "Foo\n"),
        ("locked/a.txt", "Foo\n"),
        ("bad.json", "not json"),
        ("ok.json", r#"{"rewrites":[{"paths":["a.txt"],"rename":{"Foo":"B"}}]}"#),
        ("no_rules.json", r#"{"rewrites":[]}"#),
        ("no_name.json", r#"{"rewrites":[{"paths":["a.txt"],"rename":{"":"B"}}]}"#),
        ("grows.json", r#"{"rewrites":[{"paths":["a.txt"],"rename":{"Foo":"Foo B"}}]}"#),
        ("bad.rhai", "let x = ;"),
    ]);
    let locked = dir.path().join("locked");
    let read_only = set_mode(&locked, 0o555);

    let cases: &[(&[&str], &str, i32, &str)] = &[
        // The four of the report: batch file, read-only folder, script, rename.
        (&["--batch", "bad.json"], "invalid_batch", 3, "parse batch file bad.json: expected"),
        (&["--apply", "Foo", "Bar", "locked"], "io", 3, "Permission denied"),
        #[cfg(feature = "script")]
        (&["--script", "none.rhai", "Foo", "x", "a.txt"], "io", 3, "i/o error at none.rhai"),
        (&["--rename", "Foo", "a.txt"], "invalid_rename_map", 3, "OLD=NEW, got `Foo`"),
        // Every other way out of the program.
        (&["--batch", "none.json"], "io", 3, "read batch file none.json: No such file"),
        (&["--batch", "no_rules.json"], "invalid_batch", 3, "no rewrite rules"),
        (&["--batch", "no_name.json"], "invalid_rename_map", 3, "rule 1 of no_name.json: "),
        (&["--batch", "grows.json"], "rename_map_diverges", 3, "rule 1 of grows.json: "),
        (&["--batch", "ok.json", "--threads", "0"], "invalid_threads", 3, "at least 1"),
        #[cfg(feature = "script")]
        (&["--script", "bad.rhai", "Foo", "x", "a.txt"], "script_parse", 3, "Unexpected ';'"),
        (&["--rename", "Foo=B", "--threads", "0"], "invalid_threads", 3, "at least 1"),
        (&["--threads", "0", "Foo", "Bar"], "invalid_threads", 3, "at least 1"),
        (&["--threads", "0", "--search", "Foo"], "invalid_threads", 3, "at least 1"),
        (&["--lang", "nope", "--query", "(x)", "t", "t"], "unknown_language", 3, "`nope`"),
        #[cfg(feature = "lang-rust")]
        (&["--lang", "rust", "--ast", "fn (", "t", "t"], "structural_query", 3, "`fn (`"),
        (&["--lang", "nope", "--query", "(x)", "--search"], "unknown_language", 3, "`nope`"),
        (&["--search"], "invalid_arguments", 3, "PATTERN is required"),
        (&["Foo", "Bar", "missing"], "walk", 3, "walk failed: missing"),
        (&["--at-least", "9", "Foo", "Bar"], "too_few_matches", 2, "required at least 9"),
        // The argument parser stops before the program starts.
        (&["--recover", "a.txt"], "invalid_arguments", 2, "unexpected argument '--recover'"),
        (&["Foo"], "invalid_arguments", 2, "<REPLACEMENT>"),
        (&["--at-leas", "1", "Foo", "Bar"], "invalid_arguments", 2, "'--at-least'"),
        (&["--at-least", "x", "Foo", "Bar"], "invalid_arguments", 2, "invalid value 'x'"),
        (&["--check", "--apply", "Foo", "Bar"], "invalid_arguments", 2, "cannot be used"),
    ];
    for &(args, error, exit_code, message) in cases {
        let json = recast().current_dir(dir.path()).arg("--json").args(args).assert();
        let json = json.code(exit_code).stderr("");
        let report = one_line(&json.get_output().stdout);
        assert_eq!(report["kind"], "error", "{args:?}: {report}");
        assert_eq!(report["error"], error, "{args:?}: {report}");
        assert_eq!(report["exit_code"], exit_code, "{args:?}: {report}");
        assert!(report["remedies"].is_array(), "{args:?}: {report}");
        let shown = report["message"].as_str().unwrap();
        assert!(shown.contains(message), "{args:?}: {shown}");
        assert!(!shown.contains("Usage:"), "{args:?}: {shown}");

        let plain = recast().current_dir(dir.path()).args(args).assert();
        let plain = plain.code(exit_code).stdout("");
        assert!(!plain.get_output().stderr.is_empty(), "{args:?} said nothing");
    }

    drop(read_only);
    assert_eq!(fs::read_to_string(locked.join("a.txt")).unwrap(), "Foo\n");
}

#[test]
fn help_stays_plain_text_with_json() {
    recast().args(["--json", "--help"]).assert().success().stdout(contains("Usage: recast"));
}

#[test]
fn a_json_word_that_is_not_the_flag_leaves_errors_on_stderr() {
    recast().args(["--nope", "--", "--json"]).assert().code(2).stdout("");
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

/// Run a preview of three files and apply it with its digest and `extra`.
fn approved_apply(extra: &[&str]) -> Value {
    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "Foo\n"), ("c.txt", "Foo\n")]);
    let preview = report(dir.path(), &["Foo", "Bar", "."]);
    assert_eq!(diff_bytes(&preview), 3 * ONE_DIFF);
    let digest = preview["digest"].as_str().unwrap();
    let apply = [extra, &["--apply", "--expect", digest, "Foo", "Bar", "."]].concat();
    report(dir.path(), &apply)
}

/// The bytes of the diff of one of those files.
const ONE_DIFF: usize = "--- a/a.txt\n+++ b/a.txt\n@@ -1 +1 @@\n-Foo\n+Bar\n".len();

/// The apply returned the diffs that the preview had returned before.
#[test]
fn an_apply_of_an_approved_plan_lists_each_file_without_its_diff() {
    let apply = approved_apply(&[]);
    assert_eq!(
        apply["changes"],
        json!([
            {"path": "./a.txt", "matches": 1},
            {"path": "./b.txt", "matches": 1},
            {"path": "./c.txt", "matches": 1},
        ])
    );
    assert_eq!(apply["diffs_truncated"], false);
}

#[test]
fn a_diff_limit_of_the_caller_brings_the_diffs_of_an_approved_apply_back() {
    // The default, given by the caller.
    let default = DEFAULT_LIMIT.to_string();
    for (extra, bytes, truncated) in [
        (&["--max-diff-bytes", &default][..], 3 * ONE_DIFF, false),
        (&["--max-diff-bytes", &(3 * ONE_DIFF - 1).to_string()], 3 * ONE_DIFF - 5, true),
        (&["--max-diff-bytes", "0"], 0, true),
        (&["--quiet"], 0, true),
    ] {
        let apply = approved_apply(extra);
        assert_eq!(diff_bytes(&apply), bytes, "{extra:?}: {apply}");
        assert_eq!(apply["diffs_truncated"], truncated, "{extra:?}: {apply}");
    }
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
