//! What a run does with the temp files and backups that a killed apply left.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
#[expect(dead_code, reason = "only the part that reads one line is used here")]
mod report;
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use serde_json::{Value, json};

use report::one_line;
use support::{fixture, recast};

const LEFTOVERS: [&str; 2] = [".a.txt.recast.bak.1", ".a.txt.recast.tmp.2"];

/// Run in `dir` with `--json`, and expect this exit code.
fn run(dir: &Path, args: &[&str], code: i32) -> Value {
    let output = recast().current_dir(dir).arg("--json").args(args).assert().code(code);
    one_line(&output.get_output().stdout)
}

/// An apply with `--hidden` after a crash used to rewrite the backups, so the
/// original text was gone.
#[test]
fn no_run_lists_the_leftovers_of_an_apply() {
    let mut files = vec![("a.txt", "Foo\n")];
    files.extend(LEFTOVERS.map(|name| (name, "Foo\n")));
    let dir = fixture(&files);
    let everything = ["--hidden", "--no-ignore"];
    let paths: [&[&str]; 4] =
        [&["."], &["-g", "*", "."], &["-g", "*.recast.*", "-g", "a.txt", "."], &["{a.txt,.*}"]];
    for paths in paths {
        for mode in [&["Foo", "Bar"][..], &["--search", "Foo"]] {
            let found = run(dir.path(), &[mode, &everything, paths].concat(), 0);
            let counts = (&found["files_scanned"], &found["total_matches"]);
            assert_eq!(counts, (&json!(1), &json!(1)), "{mode:?} {paths:?}");
        }
    }
    let none = run(dir.path(), &["Foo", "Bar", "--hidden", ".*recast.*"], 3);
    assert_eq!((&none["error"], &none["remedies"]), (&json!("no_file_matches"), &json!([])));
    // They are no reason to offer a search of the hidden files either.
    fs::write(dir.path().join("a.txt"), "x\n").unwrap();
    let none = run(dir.path(), &["Foo", "Bar", "."], 2);
    assert_eq!(none.get("near_misses"), None, "{none}");
}

#[test]
fn a_leftover_that_is_named_is_refused_and_says_what_to_do_with_it() {
    let notes = [
        "is a backup that an apply left, and is not searched or rewritten; to put the original \
         back, move it to ",
        "is a temp file that an apply left, and is not searched or rewritten; it can be deleted \
         once no apply is running",
    ];
    for (name, note) in LEFTOVERS.into_iter().zip(notes) {
        let batch = json!({"rewrites": [{"paths": [name], "rename": {"Foo": "Bar"}}]});
        let batch = batch.to_string();
        let dir = fixture(&[("a.txt", "Foo\n"), (name, "Foo\n"), ("batch.json", &batch)]);
        symlink(name, dir.path().join("link.txt")).unwrap();
        let runs: [&[&str]; 7] = [
            &["Foo", "Bar", "a.txt", name],
            &["Foo", "Bar", "--apply", name],
            &["Foo", "Bar", "--check", name],
            &["Foo", "Bar", "--apply", "link.txt"],
            &["--search", "Foo", name],
            &["--rename", "Foo=Bar", "--apply", name],
            &["--batch", "batch.json", "--apply"],
        ];
        for args in runs {
            let error = run(dir.path(), args, 3);
            assert_eq!(error["error"], "apply_leftover", "{args:?}: {error}");
            assert_eq!(error["remedies"], json!([]), "{args:?}");
            // A link is no backup: the file that it leads to is named.
            let is_link = args.contains(&"link.txt");
            let folder = if is_link { dir.path().canonicalize().unwrap() } else { "".into() };
            let original = folder.join("a.txt");
            let original = if note.ends_with("to ") { original.to_str().unwrap() } else { "" };
            let expected = format!("{} {note}{original}", folder.join(name).display());
            assert_eq!(error["message"], expected, "{args:?}");
        }
        assert_eq!(fs::read_to_string(dir.path().join(name)).unwrap(), "Foo\n");
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Foo\n");
    }
}

#[test]
fn a_name_that_only_looks_like_a_leftover_is_an_ordinary_file() {
    let names = [
        "a.txt.recast.bak.1",
        ".a.txt.recast.bak",
        ".a.txt.recast.bak.x",
        ".a.txt.recast.bak.+1",
        ".a.txt.recast.old.1",
        ".recast.bak.1",
        ".recast.journal.3",
    ];
    let dir = fixture(&names.map(|name| (name, "Foo\n")));
    let plan = run(dir.path(), &["Foo", "Bar", "--hidden", "."], 0);
    assert_eq!(plan["files_scanned"], names.len(), "{plan}");
    assert_eq!(run(dir.path(), &["Foo", "Bar", names[2]], 0)["files_scanned"], 1);
}
