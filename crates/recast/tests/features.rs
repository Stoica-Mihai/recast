//! What a build says about a mode that it was made without. Only the feature
//! sets that lack one have a test here; `just features` runs them.
#![cfg(not(all(feature = "script", feature = "structural")))]
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

mod support;

use std::fs;

use predicates::str::contains;
use serde_json::Value;

use support::{fixture, recast};

/// Run `args` with and without `--json`. Both have to end with `message`.
fn assert_refused(args: &[&str], error: &str, message: &str) {
    let dir = fixture(&[("a.rs", "fn foo() {}\n"), ("s.rhai", "\"bar\"")]);
    let run = recast().current_dir(dir.path()).args(args).assert();
    run.code(3).stdout("").stderr(contains(message));

    let run = recast().current_dir(dir.path()).arg("--json").args(args).assert();
    let report: Value = serde_json::from_slice(&run.code(3).get_output().stdout).unwrap();
    assert_eq!((&report["error"], &report["message"]), (&error.into(), &message.into()));
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "fn foo() {}\n");
}

#[cfg(not(feature = "script"))]
#[test]
fn a_build_without_scripts_says_what_it_lacks() {
    assert_refused(
        &["--apply", "--script", "s.rhai", "foo", "", "a.rs"],
        "invalid_arguments",
        "--script needs the cargo feature `script`, which this build of recast does not have",
    );
}

#[cfg(not(feature = "structural"))]
#[test]
fn a_build_without_languages_says_what_it_lacks() {
    for args in [
        &["--apply", "--lang", "rust", "--ast", "fn foo() {}", "x", "fn bar() {}", "a.rs"][..],
        &["--lang", "rust", "--query", "(identifier) @root", "--search", "x", "a.rs"],
    ] {
        assert_refused(
            args,
            "unknown_language",
            "unknown language `rust`: this build of recast has none, because it was made without \
             a cargo feature such as `lang-rust`",
        );
    }
}
