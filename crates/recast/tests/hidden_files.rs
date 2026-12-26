//! Which runs take hidden files.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;

use serde_json::json;

use report::{one_line, report};
use support::{fixture, recast};

/// `--type rust` took `.h.rs` too, without `--hidden`.
#[test]
fn a_file_type_leaves_hidden_files_out_unless_they_are_asked_for() {
    let files = [".h.rs", "a.rs", ".h.txt", "b.txt", ".sub/c.rs"];
    for (args, taken) in [
        (&["--type", "rust", "."][..], &["a.rs"][..]),
        (&["--type-not", "txt", "."], &["a.rs"]),
        (&["--type", "rust", "--hidden", "."], &[".h.rs", "a.rs", ".sub/c.rs"]),
        (&["--type", "rust", ".h.rs", "."], &[".h.rs", "a.rs"]),
        (&["--type", "rust", "--glob", ".h.*", "."], &[".h.rs", ".h.txt"]),
    ] {
        let dir = fixture(&files.map(|file| (file, "foo\n")));
        let search = report(dir.path(), &[&["--search", "foo"], args].concat());
        assert_eq!(search["total_matches"], taken.len(), "{args:?}: {search}");

        report(dir.path(), &[&["--apply", "foo", "bar"], args].concat());
        for file in files {
            let expected = if taken.contains(&file) { "bar\n" } else { "foo\n" };
            assert_eq!(fs::read_to_string(dir.path().join(file)).unwrap(), expected, "{args:?}");
        }
    }
}

#[test]
fn a_file_type_that_finds_nothing_counts_the_matches_in_hidden_files() {
    let dir = fixture(&[(".h.rs", "foo foo\n"), ("a.rs", "\n"), (".h.txt", "foo\n")]);
    let args = ["--json", "--type", "rust", "--search", "foo", "."];
    let run = recast().current_dir(dir.path()).args(args).assert().code(2);
    let error = one_line(&run.get_output().stdout);
    assert_eq!(error["near_misses"], json!({"in_hidden_files": 2}), "{error}");
    assert_eq!(error["remedies"], json!(["hidden"]), "{error}");
}
