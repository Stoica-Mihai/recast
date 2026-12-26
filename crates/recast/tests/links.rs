//! What a rewrite does to symlinks and hard links.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;

use predicates::prelude::*;
use predicates::str::contains;
use serde_json::json;
use tempfile::TempDir;

use report::{one_line, report};
use support::{fixture, recast};

fn read(dir: &TempDir, name: &str) -> String {
    fs::read_to_string(dir.path().join(name)).unwrap()
}

/// `link.txt` leads to `real/a.txt`, and `second.txt` leads to `link.txt`.
fn links() -> TempDir {
    let dir = fixture(&[("real/a.txt", "Foo\n"), ("b.txt", "Foo\n")]);
    symlink("real/a.txt", dir.path().join("link.txt")).unwrap();
    symlink("link.txt", dir.path().join("second.txt")).unwrap();
    dir
}

fn assert_links_are_links(dir: &TempDir) {
    for (link, target) in [("link.txt", "real/a.txt"), ("second.txt", "link.txt")] {
        assert_eq!(fs::read_link(dir.path().join(link)).unwrap(), Path::new(target), "{link}");
    }
    assert_eq!(fs::read_dir(dir.path().join("real")).unwrap().count(), 1, "something was left");
}

/// The link was replaced by a file, and its target kept the old text.
#[test]
fn a_named_link_stays_a_link_and_its_target_is_rewritten() {
    for name in ["link.txt", "second.txt"] {
        for args in [&["Foo", "Bar"][..], &["--rename", "Foo=Bar"]] {
            let dir = links();
            let applied = report(dir.path(), &[&["--apply"], args, &[name]].concat());
            assert_eq!(applied["files_written"], 1);
            // The report shows the path as it was given.
            assert_eq!(applied["changes"][0]["path"], name);
            assert_links_are_links(&dir);
            assert_eq!(read(&dir, "real/a.txt"), "Bar\n", "{name} {args:?}");
            assert_eq!(read(&dir, "b.txt"), "Foo\n");
        }
    }
}

#[test]
fn a_link_and_its_target_in_one_run_are_written_once() {
    for paths in [["link.txt", "real"], ["real", "second.txt"], ["second.txt", "link.txt"]] {
        let dir = links();
        let applied = report(dir.path(), &[&["--apply", "Foo", "Bar"], &paths[..]].concat());
        assert_eq!((&applied["files_written"], &applied["total_matches"]), (&json!(1), &json!(1)));
        assert_links_are_links(&dir);
        assert_eq!(read(&dir, "real/a.txt"), "Bar\n", "{paths:?}");
    }
}

#[test]
fn a_link_below_a_folder_is_passed_over() {
    let dir = links();
    let outside = fixture(&[("c.txt", "Foo\n")]);
    symlink(outside.path().join("c.txt"), dir.path().join("outside.txt")).unwrap();
    let applied = report(dir.path(), &["--apply", "Foo", "Bar", "."]);
    assert_eq!(applied["files_written"], 2);
    assert_links_are_links(&dir);
    assert_eq!(read(&outside, "c.txt"), "Foo\n");

    // Named, it is followed, also out of the folder.
    let applied = report(dir.path(), &["--apply", "Foo", "Bar", "outside.txt"]);
    assert_eq!(applied["files_written"], 1);
    assert!(dir.path().join("outside.txt").is_symlink());
    assert_eq!(read(&outside, "c.txt"), "Bar\n");
}

#[test]
fn a_named_link_without_a_target_is_an_error_that_names_it() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    symlink("gone.txt", dir.path().join("dangling.txt")).unwrap();
    recast()
        .current_dir(dir.path())
        .args(["--apply", "Foo", "Bar", "a.txt", "dangling.txt"])
        .assert()
        .code(3)
        .stderr(contains("dangling.txt").and(contains("No such file or directory")));
    assert_eq!(read(&dir, "a.txt"), "Foo\n");
    assert!(dir.path().join("dangling.txt").is_symlink());
}

#[test]
fn an_approval_does_not_hold_for_a_link_that_leads_elsewhere() {
    let dir = fixture(&[("1/a.txt", "Foo\n"), ("2/a.txt", "Foo\n")]);
    // Without a checkout the workspace would follow the link, and differ too.
    fs::create_dir(dir.path().join(".git")).unwrap();
    let link = dir.path().join("link.txt");
    symlink("1/a.txt", &link).unwrap();
    let digest = report(dir.path(), &["Foo", "Bar", "link.txt"])["digest"].clone();
    let apply = ["--apply", "Foo", "Bar", "link.txt", "--expect", digest.as_str().unwrap()];
    fs::remove_file(&link).unwrap();
    symlink("2/a.txt", &link).unwrap();
    recast()
        .current_dir(dir.path())
        .args(apply)
        .assert()
        .code(3)
        .stderr(contains("plan digest mismatch"));
    assert_eq!((read(&dir, "1/a.txt"), read(&dir, "2/a.txt")), ("Foo\n".into(), "Foo\n".into()));

    fs::remove_file(&link).unwrap();
    symlink("1/a.txt", &link).unwrap();
    recast().current_dir(dir.path()).args(apply).assert().success();
    assert_eq!((read(&dir, "1/a.txt"), read(&dir, "2/a.txt")), ("Bar\n".into(), "Foo\n".into()));
}

/// `a.txt` and `other/b.txt` are the same file.
fn hard_links() -> TempDir {
    let dir = fixture(&[("a.txt", "Foo\n"), ("other/c.txt", "Foo\n")]);
    fs::hard_link(dir.path().join("a.txt"), dir.path().join("other/b.txt")).unwrap();
    dir
}

/// The rewrite used to split them in silence, so that two names of one file
/// held different texts.
#[test]
fn a_file_with_other_hard_links_is_refused_before_any_write() {
    // Named alone, and with both links in the run. A preview says so too.
    for args in [&["--apply", "a.txt"][..], &["--apply", "."], &["a.txt"], &["--check", "a.txt"]] {
        let dir = hard_links();
        let run =
            recast().current_dir(dir.path()).args(["--json", "Foo", "Bar"]).args(args).assert();
        let error = one_line(&run.code(3).get_output().stdout);
        assert_eq!(error["error"], "hard_linked", "{args:?}: {error}");
        assert_eq!(error["remedies"], json!(["split_hard_links"]), "{args:?}");
        let message = error["message"].as_str().unwrap();
        assert!(message.contains("a.txt is one of 2 hard links to the same text"), "{message}");
        for name in ["a.txt", "other/b.txt", "other/c.txt"] {
            assert_eq!(read(&dir, name), "Foo\n", "{args:?}: {name}");
        }
        assert_eq!(fs::metadata(dir.path().join("a.txt")).unwrap().nlink(), 2);
    }
    let dir = hard_links();
    recast()
        .current_dir(dir.path())
        .args(["Foo", "Bar", "a.txt"])
        .assert()
        .code(3)
        .stderr(contains("; see --split-hard-links"));
}

#[test]
fn hard_links_are_split_only_when_asked() {
    let dir = hard_links();
    report(dir.path(), &["--apply", "--split-hard-links", "Foo", "Bar", "a.txt"]);
    assert_eq!((read(&dir, "a.txt"), read(&dir, "other/b.txt")), ("Bar\n".into(), "Foo\n".into()));

    // With both in the run each becomes a file of its own.
    let dir = hard_links();
    let applied = report(dir.path(), &["--apply", "--split-hard-links", "Foo", "Bar", "."]);
    assert_eq!(applied["files_written"], 3);
    for name in ["a.txt", "other/b.txt"] {
        assert_eq!(read(&dir, name), "Bar\n");
        assert_eq!(fs::metadata(dir.path().join(name)).unwrap().nlink(), 1);
    }
}

#[test]
fn a_hard_link_that_would_not_change_stops_nothing() {
    let dir = hard_links();
    fs::write(dir.path().join("d.txt"), "Only here\n").unwrap();
    let applied = report(dir.path(), &["--apply", "Only", "Not", "."]);
    assert_eq!((&applied["files_scanned"], &applied["files_written"]), (&json!(4), &json!(1)));
    let found = report(dir.path(), &["--search", "Foo"]);
    assert_eq!(found["total_matches"], 3);
}
