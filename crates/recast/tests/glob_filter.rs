//! Where a `--glob` starts when a run has several paths.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use serde_json::json;
use tempfile::TempDir;

use report::{one_line, report};
use support::{fixture, recast};

fn two_folders() -> TempDir {
    fixture(&[
        ("top.txt", "foo\n"),
        ("a/f.txt", "foo\n"),
        ("a/sub/f.txt", "foo\n"),
        ("b/f.txt", "foo\n"),
        ("b/sub/f.txt", "foo\n"),
    ])
}

/// The files that `foo` is found in, as they are shown.
fn found(dir: &Path, args: &[&str]) -> Vec<String> {
    let found = report(dir, &[&["--search", "foo", "--at-least", "0"], args].concat());
    let files = found["files"].as_array().unwrap();
    files.iter().map(|file| file["path"].as_str().unwrap().to_owned()).collect()
}

/// It started at the first path only, so an apply changed files that an
/// exclude named, and an include missed files without a word.
#[test]
fn a_glob_starts_at_every_path_in_any_order() {
    let dir = two_folders();
    let dir = dir.path();
    let below = ["a/sub/f.txt", "b/sub/f.txt"];
    let beside = ["a/f.txt", "b/f.txt"];
    for paths in [["a", "b"], ["b", "a"], ["./a", "b/"], ["b", "a/../a"]] {
        let with = |glob: &str| {
            let mut found = found(dir, &[&["-g", glob], &paths[..]].concat());
            for path in &mut found {
                *path = path.replace("a/../", "").replace("./", "");
            }
            found.sort();
            found
        };
        assert_eq!(with("sub/*.txt"), below, "{paths:?}");
        assert_eq!(with("/sub/*.txt"), below, "{paths:?}");
        assert_eq!(with("!sub/*.txt"), beside, "{paths:?}");
        assert_eq!(with("!/sub"), beside, "{paths:?}");
        // A glob without a folder in it matches at any depth, as before.
        assert_eq!(with("!f.txt"), [""; 0], "{paths:?}");
        assert_eq!(with("!a/sub/*.txt"), ["a/f.txt", "a/sub/f.txt", "b/f.txt", "b/sub/f.txt"]);
    }
    let both = ["-g", "**/*.txt", "-g", "!sub/*.txt", "a", "b"];
    assert_eq!(found(dir, &both), beside);
}

#[test]
fn a_file_among_the_paths_does_not_move_the_start_of_a_glob() {
    let dir = two_folders();
    let dir = dir.path();
    for paths in [["top.txt", "a", "b"], ["a", "top.txt", "b"], ["b", "a", "top.txt"]] {
        let with = |glob: &str| found(dir, &[&["-g", glob], &paths[..]].concat());
        // A file that is named is searched whatever the filters, as in ripgrep.
        assert_eq!(with("sub/*.txt"), ["a/sub/f.txt", "b/sub/f.txt", "top.txt"], "{paths:?}");
        assert_eq!(with("!sub/*.txt"), ["a/f.txt", "b/f.txt", "top.txt"], "{paths:?}");
    }
    assert_eq!(found(dir, &["-g", "!*.txt", "a/sub/f.txt", "b"]), ["a/sub/f.txt"]);
}

#[test]
fn a_glob_filter_starts_in_front_of_a_glob_path() {
    let dir = two_folders();
    let dir = dir.path();
    for paths in [["a/**/*.txt", "b"], ["b", "a/**/*.txt"], ["b/**/*.txt", "a/**/*.txt"]] {
        let with = |glob: &str| found(dir, &[&["-g", glob], &paths[..]].concat());
        assert_eq!(with("sub/*.txt"), ["a/sub/f.txt", "b/sub/f.txt"], "{paths:?}");
        assert_eq!(with("!sub/*.txt"), ["a/f.txt", "b/f.txt"], "{paths:?}");
    }
}

/// A run finds what each of its paths finds alone.
#[test]
fn a_file_is_left_out_only_if_every_path_to_it_leaves_it_out() {
    let dir = two_folders();
    let dir = dir.path();
    for paths in [["a", "a/sub"], ["a/sub", "a"]] {
        let with = |glob: &str| found(dir, &[&["-g", glob], &paths[..]].concat());
        assert_eq!(with("!sub/*.txt"), ["a/f.txt", "a/sub/f.txt"], "{paths:?}");
        assert_eq!(with("sub/*.txt"), ["a/sub/f.txt"], "{paths:?}");
        assert_eq!(with("!**/f.txt"), [""; 0], "{paths:?}");
    }
}

#[test]
fn an_excluded_file_is_not_written_below_any_path() {
    let batch = r#"{"rewrites":[{"paths":["b","a"],"rename":{"foo":"bar"}}]}"#;
    let batch_file = fixture(&[("batch.txt", batch)]);
    let batch_file = batch_file.path().join("batch.txt");
    for args in [
        &["--apply", "foo", "bar", "a", "b"][..],
        &["--apply", "--rename", "foo=bar", "b", "a"],
        &["--apply", "--batch", batch_file.to_str().unwrap()],
    ] {
        let dir = two_folders();
        report(dir.path(), &[&["-g", "!sub/*.txt"], args].concat());
        let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
        for (path, expected) in [
            ("a/f.txt", "bar\n"),
            ("b/f.txt", "bar\n"),
            ("a/sub/f.txt", "foo\n"),
            ("b/sub/f.txt", "foo\n"),
        ] {
            assert_eq!(read(path), expected, "{args:?}: {path}");
        }
    }
}

#[test]
fn a_glob_starts_at_every_path_for_near_misses_too() {
    let dir = fixture(&[
        ("a/.f.txt", "foo\n"),
        ("a/sub/.f.txt", "foo\n"),
        ("b/.f.txt", "foo\n"),
        ("b/sub/.f.txt", "foo\n"),
    ]);
    for paths in [["a", "b"], ["b", "a"]] {
        let hidden = |glob: &str| {
            let args = [&["--json", "-g", glob, "--search", "foo"], &paths[..]].concat();
            let run = recast().current_dir(dir.path()).args(args).assert().code(2);
            one_line(&run.get_output().stdout)["near_misses"].clone()
        };
        assert_eq!(hidden("!sub/*.txt"), json!({"in_hidden_files": 2}), "{paths:?}");
        assert_eq!(hidden("!f.rs"), json!({"in_hidden_files": 4}), "{paths:?}");
    }
}
