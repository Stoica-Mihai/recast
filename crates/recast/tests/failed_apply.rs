//! What an apply that fails leaves behind.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/mode.rs"]
mod mode;
#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin;
use predicates::prelude::*;
use predicates::str::contains;

use mode::set_mode;
use report::{one_line, report};
use support::{fixture, recast};

/// The names in `dir`, also the hidden ones, sorted.
fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    let mut names: Vec<String> =
        entries.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// The temp file of a write that failed used to stay.
#[test]
fn a_failed_write_changes_no_file_and_leaves_no_temp_file() {
    let large = "Foo\n".repeat(50_000);
    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", &large), ("c.txt", "Foo\n")]);
    // No file may grow past the limit, and the signal for that is ignored,
    // so the write fails as it does on a full disk.
    let script = r#"trap '' XFSZ; ulimit -f 1; exec "$0" --json --apply Foo Bar ."#;
    let run = Command::new("sh")
        .current_dir(dir.path())
        .args(["-c", script])
        .arg(cargo_bin("recast"))
        .assert()
        .code(3);
    let report = one_line(&run.get_output().stdout);
    assert_eq!(report["error"], "io", "{report}");
    let message = report["message"].as_str().unwrap();
    assert!(message.contains("b.txt"), "{message}");
    assert!(message.contains("File too large"), "{message}");
    assert_eq!(names(dir.path()), ["a.txt", "b.txt", "c.txt"]);
    for (name, text) in [("a.txt", "Foo\n"), ("b.txt", &large), ("c.txt", "Foo\n")] {
        assert!(fs::read_to_string(dir.path().join(name)).unwrap() == text, "{name} changed");
    }
}

#[test]
fn a_folder_that_takes_no_temp_file_ends_the_apply_before_any_change() {
    let dir = fixture(&[("a.txt", "Foo\n"), ("closed/b.txt", "Foo\n"), ("z.txt", "Foo\n")]);
    let closed = dir.path().join("closed");
    let guard = set_mode(&closed, 0o500);
    recast()
        .current_dir(dir.path())
        .args(["--apply", "Foo", "Bar", "."])
        .assert()
        .code(3)
        .stderr(contains("closed/.b.txt.recast.tmp.").and(contains("Permission denied")));
    drop(guard);
    assert_eq!(names(dir.path()), ["a.txt", "closed", "z.txt"]);
    assert_eq!(names(&closed), ["b.txt"]);
    for name in ["a.txt", "closed/b.txt", "z.txt"] {
        assert_eq!(fs::read_to_string(dir.path().join(name)).unwrap(), "Foo\n", "{name}");
    }
    let applied = report(dir.path(), &["--apply", "Foo", "Bar", "."]);
    assert_eq!(applied["files_written"], 3);
    assert_eq!(fs::read_to_string(closed.join("b.txt")).unwrap(), "Bar\n");
}
