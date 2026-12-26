//! Which files a run looks at, and what it says about the others.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/mode.rs"]
mod mode;
#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use predicates::prelude::*;
use predicates::str::contains;
use serde_json::{Value, json};
use tempfile::TempDir;

use mode::set_mode;
use report::{one_line, report};
use support::{fixture, recast};

const DENIED: &str = "Permission denied (os error 13)";

fn utf16_le(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// One file to read, and one of each sort that a run has to skip.
fn mixed_folder() -> TempDir {
    let dir = fixture(&[("a.txt", "Foo\n"), ("denied.txt", "Foo\n"), ("folder/b.txt", "Foo\n")]);
    let write = |name: &str, body: &[u8]| fs::write(dir.path().join(name), body).unwrap();
    write("latin.txt", b"Foo caf\xe9\n");
    write("utf16.txt", &[b"\xff\xfe".to_vec(), utf16_le("Foo\n")].concat());
    // Without its byte order mark this is valid UTF-8, with a NUL in it.
    write("utf16_plain.txt", &utf16_le("a line with Foo\n"));
    write("large.txt", format!("Foo{}", "x".repeat(998)).as_bytes());
    write("at_limit.txt", "x".repeat(1000).as_bytes());
    write("image.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR Foo");
    dir
}

fn mixed_folder_skips() -> Value {
    json!({
        "other_encoding": 3,
        "unreadable": 2,
        "too_large": 1,
        "binary": 1,
        "files_truncated": false,
        "files": [
            {"path": "./latin.txt", "reason": "other_encoding", "detail": "not UTF-8"},
            {"path": "./utf16.txt", "reason": "other_encoding", "detail": "UTF-16 LE"},
            {"path": "./utf16_plain.txt", "reason": "other_encoding", "detail": "UTF-16 LE"},
            {"path": "./denied.txt", "reason": "unreadable", "detail": DENIED},
            {"path": "./folder", "reason": "unreadable", "detail": DENIED},
            {
                "path": "./large.txt",
                "reason": "too_large",
                "detail": "1001 bytes, over the limit of 1000",
            },
        ],
    })
}

#[test]
fn a_skipped_file_is_listed_with_its_reason_and_the_run_goes_on() {
    let dir = mixed_folder();
    let file = set_mode(&dir.path().join("denied.txt"), 0o000);
    let folder = set_mode(&dir.path().join("folder"), 0o000);

    for (args, exit_code) in [
        (&["Foo", "Bar", "."][..], 0),
        (&["--check", "Foo", "Bar", "."], 1),
        (&["--search", "Foo", "."], 0),
        (&["--rename", "Foo=Bar", "."], 0),
        (&["--apply", "Foo", "Bar", "."], 0),
    ] {
        let run = recast()
            .current_dir(dir.path())
            .args(["--json", "--max-bytes", "1000"])
            .args(args)
            .assert()
            .code(exit_code)
            .stderr("");
        let report = one_line(&run.get_output().stdout);
        assert_eq!(report["skipped"], mixed_folder_skips(), "{args:?}: {report}");
        assert_eq!(report["total_matches"], 1, "{args:?}: {report}");
    }
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Bar\n");
    drop((file, folder));
    assert_eq!(fs::read(dir.path().join("latin.txt")).unwrap(), b"Foo caf\xe9\n");
}

#[test]
fn a_text_run_names_the_skipped_files_on_stderr() {
    let dir = mixed_folder();
    let expected = "\
recast: skipped 4 file(s) that may hold matches, and 1 binary file(s)
  ./latin.txt: not UTF-8
  ./utf16.txt: UTF-16 LE
  ./utf16_plain.txt: UTF-16 LE
  ./large.txt: 1001 bytes, over the limit of 1000
";
    let paths = ["--max-bytes", "1000", "Foo", "Bar", "."];
    recast()
        .current_dir(dir.path())
        .args(paths)
        .assert()
        .success()
        .stderr(expected)
        .stdout(contains("recast: 3 file(s) would change").and(contains("skipped").not()));
    // Without the list, the counts stay.
    recast()
        .current_dir(dir.path())
        .arg("--quiet")
        .args(paths)
        .assert()
        .success()
        .stderr("recast: skipped 4 file(s) that may hold matches, and 1 binary file(s)\n");
}

const NAMED_BINARY: &str = "\
recast: 1 file(s) named as a path are binary and were not searched
  notes.txt: not text, or text with a NUL byte in it
";

/// `Foo Bar notes.txt` said `found 0`, and `already applied` with
/// `--at-least 0`, although the file was never searched.
#[test]
fn a_binary_file_that_is_itself_a_path_is_named_in_the_text() {
    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "x\n"), ("notes.txt", "Foo\0\n")]);
    let none = ["--at-least", "0"];
    for mode in [&["Foo", "Bar"][..], &["--apply", "Foo", "Bar"], &["--search", "Foo"]] {
        for (options, paths, exit_code) in [
            (&[][..], &["a.txt", "notes.txt"][..], 0),
            (&[], &["notes.txt"], 2),
            (&none, &["notes.txt"], 0),
            (&none, &["b.txt", "notes.txt"], 0),
        ] {
            fs::write(dir.path().join("a.txt"), "Foo\n").unwrap();
            let args = [options, mode, paths].concat();
            let run = recast().current_dir(dir.path()).args(&args).assert().code(exit_code);
            let run = run.stderr(contains(NAMED_BINARY));
            let output = run.get_output();
            let text = [&output.stdout[..], &output.stderr].concat();
            let text = String::from_utf8(text).unwrap();
            let is_rewrite = !args.contains(&"--search");
            let ends_well = is_rewrite && options == none;
            let is_searched = paths.contains(&"b.txt");
            let applied = text.contains("already applied; no changes needed.");
            assert_eq!(applied, ends_well && is_searched, "{args:?}: {text}");
            let unsearched = text.contains("recast: no file was searched, so nothing changes.");
            assert_eq!(unsearched, ends_well && !is_searched, "{args:?}: {text}");
        }
    }
    // Below a folder it is no news.
    recast().current_dir(dir.path()).args(["Foo", "Bar", "."]).assert().success().stderr("");
}

#[test]
fn a_binary_file_that_is_itself_a_path_is_told_apart_in_the_json() {
    let dir = fixture(&[("sub/a.txt", "Foo\n"), ("sub/b.bin", "\0"), ("notes.txt", "Foo\0\n")]);
    let named = json!({
        "path": "notes.txt",
        "reason": "binary",
        "detail": "not text, or text with a NUL byte in it",
    });
    let skipped =
        |paths: &[&str]| report(dir.path(), &[&["Foo", "Bar"], paths].concat())["skipped"].clone();
    assert_eq!(skipped(&["."])["files"], json!([]));
    let found = skipped(&["sub", "notes.txt"]);
    assert_eq!((&found["binary"], &found["files"]), (&json!(2), &json!([named])));
    // Also when the walk finds it a second time.
    assert_eq!(skipped(&[".", "notes.txt"])["files"], json!([named]));

    // A full list of other files leaves no name out.
    for number in 0..51 {
        fs::write(dir.path().join(format!("sub/{number}.txt")), b"caf\xe9").unwrap();
    }
    let found = skipped(&["sub", "notes.txt"]);
    let files = found["files"].as_array().unwrap();
    assert_eq!((files.len(), &files[50], &found["files_truncated"]), (51, &named, &json!(true)));
}

#[test]
fn a_run_that_skips_nothing_says_nothing_about_it() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    recast().current_dir(dir.path()).args(["Foo", "Bar", "."]).assert().success().stderr("");
    let report = report(dir.path(), &["Foo", "Bar", "."]);
    assert_eq!(
        report["skipped"],
        json!({
            "other_encoding": 0, "unreadable": 0, "too_large": 0, "binary": 0,
            "files_truncated": false, "files": [],
        })
    );
}

#[test]
fn many_binaries_do_not_hide_the_one_text_file_that_was_skipped() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    for n in 0..300 {
        fs::write(dir.path().join(format!("{n:03}.png")), b"\x89PNG\x00\xff").unwrap();
    }
    fs::write(dir.path().join("z.c"), b"/* caf\xe9 */ Foo\n").unwrap();
    let report = report(dir.path(), &["Foo", "Bar", "."]);
    assert_eq!(report["skipped"]["binary"], 300);
    assert_eq!(
        report["skipped"]["files"],
        json!([{"path": "./z.c", "reason": "other_encoding", "detail": "not UTF-8"}])
    );
}

/// A tar of text files is valid UTF-8. An apply changed the length of a text
/// in it, and tar then failed on the archive and lost the files after it.
#[test]
fn an_archive_of_text_files_is_left_as_it_is() {
    let dir = fixture(&[("one.rs", "fn Foo() {}\n"), ("two.rs", "fn Foo() {}\n")]);
    let tar = |args: &[&str]| {
        let run = Command::new("tar").current_dir(dir.path()).args(args).output().unwrap();
        assert!(run.status.success(), "{run:?}");
        String::from_utf8(run.stdout).unwrap()
    };
    tar(&["-cf", "all.tar", "one.rs", "two.rs"]);
    // The type of a file does not matter, only what is in it.
    fs::rename(dir.path().join("all.tar"), dir.path().join("all.rs")).unwrap();
    let archive = fs::read(dir.path().join("all.rs")).unwrap();
    assert!(String::from_utf8(archive.clone()).unwrap().contains("fn Foo() {}\n"));

    let other = fixture(&[
        ("script.rhai", "\"Barbar\""),
        ("batch.txt", r#"{"rewrites":[{"paths":["."],"rename":{"Foo":"Barbar"}}]}"#),
    ]);
    let other = |name: &str| other.path().join(name).to_str().unwrap().to_owned();
    for args in [
        &["Foo", "Barbar"][..],
        &["--rename", "Foo=Barbar"],
        &["--batch", &other("batch.txt")],
        #[cfg(feature = "script")]
        &["--script", &other("script.rhai"), "Foo", ""],
        #[cfg(feature = "lang-rust")]
        &["--lang", "rust", "--ast", "fn Foo() {}", "ignored", "fn Barbar() {}"],
    ] {
        fs::write(dir.path().join("one.rs"), "fn Foo() {}\n").unwrap();
        fs::write(dir.path().join("two.rs"), "fn Foo() {}\n").unwrap();
        let applied = report(dir.path(), &[&["--apply"], args].concat());
        assert_eq!((&applied["files_scanned"], &applied["files_written"]), (&json!(3), &json!(2)));
        assert_eq!(applied["skipped"]["binary"], 1, "{args:?}: {applied}");
        assert_eq!(applied["skipped"]["files"], json!([]), "{args:?}");
        assert_eq!(fs::read(dir.path().join("all.rs")).unwrap(), archive, "{args:?}");
    }
    assert_eq!(tar(&["-tf", "all.rs"]), "one.rs\ntwo.rs\n");
    let found = report(dir.path(), &["--at-least", "0", "--search", "Foo"]);
    assert_eq!((&found["total_matches"], &found["skipped"]["binary"]), (&json!(0), &json!(1)));
}

#[test]
fn a_nul_byte_anywhere_leaves_a_file_out_and_without_it_the_file_is_rewritten() {
    let long = format!("Foo\n{}", "x".repeat(20_000));
    for text in ["\0Foo\n", "Foo\n\0", &format!("{long}\0"), "Foo\0Foo\n"] {
        let dir = fixture(&[("a.txt", text), ("b.txt", &text.replace('\0', ""))]);
        let applied = report(dir.path(), &["--apply", "Foo", "Bar", "."]);
        assert_eq!(
            (&applied["files_written"], &applied["skipped"]["binary"]),
            (&json!(1), &json!(1))
        );
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), text);
        let expected = text.replace('\0', "").replace("Foo", "Bar");
        assert_eq!(fs::read_to_string(dir.path().join("b.txt")).unwrap(), expected);
    }
}

/// The caller chose this text, such as a list from `find -print0`.
#[test]
fn text_from_stdin_may_hold_nul_bytes() {
    let run = recast().args(["--stdin", "Foo", "Bar"]).write_stdin("a/Foo\0b/Foo\0").assert();
    run.success().stdout("a/Bar\0b/Bar\0");
}

/// Fonts and videos are large, and would fill the list.
#[test]
fn a_large_file_is_too_large_only_if_it_could_hold_text() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    let write = |name: &str, body: &[u8]| fs::write(dir.path().join(name), body).unwrap();
    write("font.ttf", &[b"\0\x01\0\0\xff".to_vec(), vec![b'x'; 20_000]].concat());
    write("log.txt", &[b'x'; 20_000]);
    write("wide_marked.txt", &utf16_le(&format!("\u{feff}{}", "\u{1f600}".repeat(5000))));
    let args = ["--max-bytes", "19999", "Foo", "Bar", "."];
    let skipped = report(dir.path(), &args)["skipped"].take();
    assert_eq!((&skipped["too_large"], &skipped["binary"]), (&json!(2), &json!(1)), "{skipped}");
    let paths = [&skipped["files"][0]["path"], &skipped["files"][1]["path"]];
    assert_eq!(paths, ["./log.txt", "./wide_marked.txt"]);

    // Only binaries are left, which are no reason to stop or to write a line.
    fs::remove_file(dir.path().join("log.txt")).unwrap();
    fs::remove_file(dir.path().join("wide_marked.txt")).unwrap();
    let mut strict = recast();
    strict.current_dir(dir.path()).arg("--strict").args(args).assert().success().stderr("");
}

#[test]
fn the_list_of_skipped_files_has_a_limit_and_the_counts_do_not() {
    for (count, truncated) in [(50, false), (51, true)] {
        let dir = fixture(&[("a.txt", "Foo\n")]);
        for n in 0..count {
            fs::write(dir.path().join(format!("{n:03}.txt")), b"caf\xe9\n").unwrap();
        }
        let report = report(dir.path(), &["Foo", "Bar", "."]);
        assert_eq!(report["skipped"]["other_encoding"], count);
        assert_eq!(report["skipped"]["files"].as_array().unwrap().len(), 50);
        assert_eq!(report["skipped"]["files_truncated"], truncated);

        let more = contains("  and 1 more\n");
        let run = recast().current_dir(dir.path()).args(["Foo", "Bar", "."]).assert().success();
        assert_eq!(more.eval(std::str::from_utf8(&run.get_output().stderr).unwrap()), truncated);
    }
}

#[test]
fn strict_stops_on_each_sort_of_skipped_file_but_not_on_a_binary() {
    type Case = (&'static str, &'static [u8], u32, &'static str, &'static str);
    let cases: [Case; 4] = [
        ("b.txt", b"caf\xe9\n", 0o644, "other_encoding", "b.txt is not UTF-8"),
        ("b.txt", b"\xfe\xff\0F\0o\0o\0\n", 0o644, "other_encoding", "b.txt is UTF-16 BE"),
        ("b.txt", &[b'x'; 101], 0o644, "file_too_large", "b.txt is 101 bytes"),
        ("b.txt", b"Foo\n", 0o000, "io", DENIED),
    ];
    for (name, body, mode, error, message) in cases {
        let dir = fixture(&[("a.txt", "Foo\n")]);
        fs::write(dir.path().join(name), body).unwrap();
        let _mode = set_mode(&dir.path().join(name), mode);
        for args in [&["--apply", "Foo", "Bar", "."][..], &["--search", "Foo", "."]] {
            let run = recast()
                .current_dir(dir.path())
                .args(["--json", "--strict", "--max-bytes", "100"])
                .args(args)
                .assert()
                .code(3);
            let report = one_line(&run.get_output().stdout);
            assert_eq!(report["error"], error, "{report}");
            assert!(report["message"].as_str().unwrap().contains(message), "{report}");
        }
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Foo\n");
    }

    let dir = fixture(&[("a.txt", "Foo\n"), ("folder/b.txt", "Foo\n")]);
    let folder = set_mode(&dir.path().join("folder"), 0o000);
    recast()
        .current_dir(dir.path())
        .args(["--strict", "Foo", "Bar", "."])
        .assert()
        .code(3)
        .stderr(contains("walk failed: ./folder: Permission denied"));
    drop(folder);

    fs::write(dir.path().join("image.png"), b"\x89PNG\x00\xff").unwrap();
    assert_eq!(report(dir.path(), &["--strict", "Foo", "Bar", "."])["skipped"]["binary"], 1);
}

#[test]
fn a_path_that_was_named_must_be_there_and_readable() {
    let dir = fixture(&[("a.txt", "Foo\n"), ("folder/b.txt", "Foo\n")]);
    let _file = set_mode(&dir.path().join("a.txt"), 0o000);
    let _folder = set_mode(&dir.path().join("folder"), 0o000);
    for named in ["a.txt", "folder", "missing"] {
        for args in [&["Foo", "Bar", named][..], &["Foo", "Bar", ".", named]] {
            recast()
                .current_dir(dir.path())
                .args(args)
                .assert()
                .code(3)
                .stderr(contains(named).and(contains("os error")));
        }
    }
}

#[test]
fn max_files_limits_the_files_that_would_change_and_not_the_scan() {
    let dir = fixture(&[("hit.txt", "Foo\n")]);
    for n in 0..1000 {
        fs::write(dir.path().join(format!("{n}.txt")), "other\n").unwrap();
    }
    let report = report(dir.path(), &["Foo", "Bar", "."]);
    assert_eq!(report["files_scanned"], 1001);
    assert_eq!(report["files_changed"], 1);

    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "Foo\n"), ("c.txt", "other\n")]);
    let run = |limit: &str, args: &[&str]| {
        let run = recast()
            .current_dir(dir.path())
            .args(["--json", "--max-files", limit])
            .args(args)
            .assert();
        one_line(&run.get_output().stdout)
    };
    for args in [&["Foo", "Bar", "."][..], &["--rename", "Foo=Bar", "."], &["--search", "Foo"]] {
        assert_eq!(run("2", args)["total_matches"], 2, "{args:?}");
        let refused = run("1", args);
        assert_eq!(refused["error"], "too_many_files", "{args:?}: {refused}");
        assert_eq!(refused["remedies"], json!(["max_files"]));
        assert!(refused["message"].as_str().unwrap().contains("in 2 files"), "{refused}");
    }
}

#[test]
fn max_scan_limits_the_files_that_are_read() {
    let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "other\n"), ("c.txt", "other\n")]);
    for args in [&["Foo", "Bar", "."][..], &["--rename", "Foo=Bar", "."], &["--search", "Foo"]] {
        let run = |limit: &str| {
            let run = recast()
                .current_dir(dir.path())
                .args(["--json", "--max-scan", limit])
                .args(args)
                .assert();
            one_line(&run.get_output().stdout)
        };
        assert_eq!(run("3")["files_scanned"], 3, "{args:?}");
        let refused = run("2");
        assert_eq!(refused["error"], "too_many_scanned", "{args:?}: {refused}");
        assert_eq!(refused["remedies"], json!(["max_scan"]));
    }
}

/// Apply with the approval of a preview made before `change`.
fn approve_then(dir: &Path, change: impl FnOnce()) -> Value {
    let args = ["--max-bytes", "10", "Foo", "Bar", "."];
    let digest = report(dir, &args)["digest"].as_str().unwrap().to_owned();
    change();
    let run = recast()
        .current_dir(dir)
        .args(["--json", "--apply", "--expect", &digest])
        .args(args)
        .assert();
    one_line(&run.get_output().stdout)
}

#[test]
fn an_approval_refuses_a_file_that_was_skipped_and_can_be_read_now() {
    let folder = |mode: u32| {
        let dir = fixture(&[("a.txt", "Foo\n"), ("b.txt", "Foo\n"), ("sub/c.txt", "Foo\n")]);
        let guards = [
            set_mode(&dir.path().join("b.txt"), mode),
            set_mode(&dir.path().join("sub"), if mode == 0 { 0 } else { 0o755 }),
        ];
        (dir, guards)
    };
    let refused = |report: Value| assert_eq!(report["error"], "plan_digest_mismatch", "{report}");

    // Nothing moved, so the approval holds.
    let (dir, _guards) = folder(0o000);
    assert_eq!(approve_then(dir.path(), || {})["files_written"], 1);

    let (dir, [file, _sub]) = folder(0o000);
    refused(approve_then(dir.path(), || drop(file)));
    let (dir, [_file, sub]) = folder(0o000);
    refused(approve_then(dir.path(), || drop(sub)));

    // Over the limit of ten bytes at the preview, and under it afterwards.
    let (dir, _guards) = folder(0o644);
    let large = dir.path().join("large.txt");
    fs::write(&large, "Foo and more\n").unwrap();
    refused(approve_then(dir.path(), || fs::write(&large, "Foo\n").unwrap()));

    let (dir, _guards) = folder(0o644);
    let latin = dir.path().join("latin.txt");
    fs::write(&latin, b"Foo \xe9\n").unwrap();
    refused(approve_then(dir.path(), || fs::write(&latin, "Foo e\n").unwrap()));
}

/// The names of the files that a search for `Foo` finds.
fn found(dir: &Path, args: &[&str]) -> Vec<String> {
    let run = recast()
        .current_dir(dir)
        .args(["--json", "--at-least", "0", "--hidden", "--no-ignore", "--search", "Foo"])
        .args(args)
        .assert()
        .success();
    let report = one_line(&run.get_output().stdout);
    let files = report["files"].as_array().unwrap();
    files.iter().map(|file| file["path"].as_str().unwrap().to_owned()).collect()
}

/// `--hidden --apply Foo Bar .` on a branch named Foo used to rewrite
/// `.git/HEAD`, and git then showed a repository without commits.
#[test]
fn no_walk_enters_the_data_of_version_control() {
    let data = [".git/HEAD", ".hg/dirstate", ".jj/repo/store", ".svn/entries"];
    // In a worktree and in a submodule `.git` is a file.
    let nested = ["sub/.git/HEAD", "worktree/.git"];
    // Ordinary files, whose names only begin like those.
    let ordinary = [".gitattributes", ".github/ci.yml", ".gitignore", "a.txt", "git/HEAD"];
    let all = [&data[..], &nested, &ordinary].concat();
    let files: Vec<(&str, &str)> = all.iter().map(|name| (*name, "Foo\n")).collect();

    let dir = fixture(&files);
    let expected: Vec<String> = ordinary.iter().map(|name| format!("./{name}")).collect();
    assert_eq!(found(dir.path(), &["."]), expected);
    assert_eq!(found(&dir.path().join("sub"), &["."]), Vec::<String>::new());

    let batch = dir.path().join("a.txt");
    fs::write(&batch, r#"{"rewrites":[{"paths":["."],"rename":{"Foo":"Bar"}}]}"#).unwrap();
    for args in [&["Foo", "Bar", "."][..], &["--rename", "Foo=Bar", "."], &["--batch", "a.txt"]] {
        let dir = fixture(&files);
        fs::copy(&batch, dir.path().join("a.txt")).unwrap();
        let mut run = recast();
        run.current_dir(dir.path()).args(["--hidden", "--no-ignore", "--apply"]).args(args);
        run.assert().success();
        let content = |name: &&str| fs::read_to_string(dir.path().join(name)).unwrap();
        for name in data.iter().chain(&nested) {
            assert_eq!(content(name), "Foo\n", "{name} after {args:?}");
        }
        assert_eq!(content(&".github/ci.yml"), "Bar\n", "{args:?}");
    }
}

#[test]
fn a_path_inside_the_data_of_version_control_can_be_named() {
    let dir = fixture(&[
        (".git/config", "Foo\n"),
        (".git/hooks/pre-commit", "Foo\n"),
        (".git/modules/sub/config", "Foo\n"),
        ("a.txt", "Foo\n"),
    ]);
    let root = dir.path();
    let below_git = [".git/config", ".git/hooks/pre-commit", ".git/modules/sub/config"];
    assert_eq!(found(root, &[".git"]), below_git);
    assert_eq!(found(root, &[".", ".git/hooks"]), ["./a.txt", ".git/hooks/pre-commit"]);
    assert_eq!(found(root, &[".git/config"]), [".git/config"]);
    assert_eq!(
        found(&root.join(".git"), &["."]),
        ["./config", "./hooks/pre-commit", "./modules/sub/config"]
    );
    // This names the folder above, and not `.git`.
    assert_eq!(found(root, &[".git/.."]), [".git/../a.txt"]);
    assert_eq!(found(&root.join(".git"), &[".."]), ["../a.txt"]);
    // A glob selects from what the walk enters.
    for glob in [".git/**", "**/config"] {
        assert_eq!(found(root, &["-g", glob, "."]), Vec::<String>::new(), "{glob}");
    }
}

/// Switching off any one of these four rules used to fail no test.
#[test]
fn hidden_and_ignored_files_are_left_out_until_they_are_asked_for() {
    let dir = fixture(&[
        ("a.txt", "Foo\n"),
        (".hidden.txt", "Foo\n"),
        ("by_ignore.txt", "Foo\n"),
        ("by_exclude.txt", "Foo\n"),
        ("by_global.txt", "Foo\n"),
        ("by_gitignore.txt", "Foo\n"),
        (".ignore", "by_ignore.txt\n"),
        (".gitignore", "by_gitignore.txt\n"),
        (".git/info/exclude", "by_exclude.txt\n"),
    ]);
    let config = fixture(&[("git/ignore", "by_global.txt\n")]);
    let names = |flags: &[&str]| -> Vec<String> {
        let run = recast()
            .current_dir(dir.path())
            .env("XDG_CONFIG_HOME", config.path())
            .env("HOME", config.path())
            .args(["--json", "--search", "Foo"])
            .args(flags)
            .assert()
            .success();
        let report = one_line(&run.get_output().stdout);
        let files = report["files"].as_array().unwrap();
        files.iter().map(|file| file["path"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(names(&[]), ["./a.txt"]);
    assert_eq!(names(&["--hidden"]), ["./.hidden.txt", "./a.txt"]);
    assert_eq!(
        names(&["--no-ignore"]),
        ["./a.txt", "./by_exclude.txt", "./by_gitignore.txt", "./by_global.txt", "./by_ignore.txt",]
    );
}
