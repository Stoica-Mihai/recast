//! What a structural run refuses, and which files it takes.
#![cfg(feature = "lang-rust")]
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use report::{one_line, report};
use support::{fixture, recast};

const FIND: [&str; 4] = ["--lang", "rust", "--ast", "fn a() {}"];

/// The error of a run that has to fail with `code`, and its message.
fn refusal(dir: &Path, args: &[&str], code: i32) -> (Value, String) {
    let run = recast().current_dir(dir).arg("--json").args(args).assert().code(code);
    let error = one_line(&run.get_output().stdout);
    let message = error["message"].as_str().unwrap().to_owned();
    (error, message)
}

/// The safety page promised this check for every way of rewriting.
#[test]
fn a_structural_rewrite_that_grows_is_refused_unless_it_is_allowed() {
    let dir = fixture(&[("a.rs", "fn a() {}\n")]);
    let text = || fs::read_to_string(dir.path().join("a.rs")).unwrap();
    let rename = ["--apply", "--lang", "rust", "--ast", "fn $NAME() {}", "unused"];

    let grows = [&rename[..], &["fn ${NAME}_v2() {}", "."]].concat();
    let (error, message) = refusal(dir.path(), &grows, 3);
    assert_eq!(error["error"], "non_convergent_replacement", "{message}");
    assert_eq!(error["remedies"], json!(["allow_non_convergent"]));
    assert!(message.contains("a.rs would produce 1 more match(es)"), "{message}");
    assert!(!message.contains("whole words"), "{message}");
    assert_eq!(text(), "fn a() {}\n");

    report(dir.path(), &[&grows[..], &["--allow-non-convergent"]].concat());
    assert_eq!(text(), "fn a_v2() {}\n");

    // The result matches again, and a second run leaves it as it is.
    report(dir.path(), &[&rename[..], &["fn $NAME() { }", "."]].concat());
    assert_eq!(text(), "fn a_v2() { }\n");
}

/// `--lang rust` rewrote every file that the Rust grammar found a match in.
#[test]
fn a_structural_run_takes_only_the_files_of_its_language() {
    let dir = fixture(&["a.rs", "b.txt", "c.go"].map(|name| (name, "fn a() {}\n")));
    for (rest, list) in [(["unused", "fn b() {}"], "changes"), (["--search", "unused"], "files")] {
        for (filter, taken) in [
            (&["."][..], &["./a.rs"][..]),
            (&[".", "--type", "txt"], &["./b.txt"]),
            (&[".", "--type", "txt", "--type", "rust"], &["./a.rs", "./b.txt"]),
            (&[".", "--glob", "*.txt"], &["./b.txt"]),
            (&["b.txt"], &["b.txt"]),
            (&["*"], &["a.rs"]),
        ] {
            let report = report(dir.path(), &[&FIND[..], &rest, filter].concat());
            let files = report[list].as_array().unwrap();
            let paths: Vec<&str> =
                files.iter().map(|file| file["path"].as_str().unwrap()).collect();
            assert_eq!(paths, taken, "{list} {filter:?}");
        }
    }
}

#[test]
fn a_structural_run_without_a_file_of_its_language_says_that_others_were_left_out() {
    let dir = fixture(&[
        ("a.txt", "fn a() {}\n"),
        ("sub/b.go", ""),
        ("target/c.txt", ""),
        (".gitignore", "target/\n"),
    ]);
    for rest in [["unused", "fn b() {}"], ["--search", "unused"]] {
        let (error, message) = refusal(dir.path(), &[&FIND[..], &rest, &["."]].concat(), 2);
        assert_eq!(error["near_misses"], json!({"files_of_other_types": 2}), "{message}");
        let expected = "; 2 file(s) were left out because they are not rust files";
        assert!(message.ends_with(expected), "{message}");

        let (error, message) = refusal(dir.path(), &[&FIND[..], &rest, &["*.txt"]].concat(), 3);
        assert_eq!(error["error"], "no_file_matches", "{message}");
        assert!(message.ends_with("; the ones that do are not rust files"), "{message}");
    }
}
