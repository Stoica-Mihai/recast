//! What each rule of a batch, and each name of a rename, has to find.

#![expect(clippy::unwrap_used, reason = "a failed unwrap fails the test")]

#[path = "support/report.rs"]
mod report;
mod support;

use std::fs;
use std::path::Path;

use predicates::prelude::*;
use serde_json::{Value, json};

use report::report;
use support::{fixture, recast};

fn write_batch(dir: &Path, rules: Value) {
    fs::write(dir.join("batch.json"), json!({ "rewrites": rules }).to_string()).unwrap();
}

/// The first rule matched, so the second one with a typo passed unseen.
#[test]
fn a_batch_rule_that_matches_nothing_is_named_and_nothing_is_written() {
    let dir = fixture(&[("src/a.txt", "Outcome\n"), ("lib/b.txt", "Outcome\n")]);
    let read = || fs::read_to_string(dir.path().join("src/a.txt")).unwrap();
    write_batch(
        dir.path(),
        json!([
            {"paths": ["src"], "rename": {"Outcome": "GlobOutcome"}},
            {"paths": ["lib"], "rename": {"Outcme": "ReadOutcome"}},
        ]),
    );
    let run = |args: &[&str]| {
        let mut command = recast();
        command.current_dir(dir.path()).args(["--apply", "--batch", "batch.json"]).args(args);
        command.assert()
    };

    run(&[])
        .code(2)
        .stderr("recast: rule 2: match-count guard violated: found 0, required at least 1\n");
    assert_eq!(read(), "Outcome\n");
    run(&["--at-least", "0"]).success();
    assert_eq!(read(), "GlobOutcome\n");
}

#[test]
fn a_key_that_a_batch_rule_does_not_have_is_named_with_its_rule() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    write_batch(
        dir.path(),
        json!([
            {"paths": ["a.txt"], "rename": {"Foo": "Bar"}},
            {"paths": ["a.txt"], "rename": {"Foo": "Bar"}, "pahts": ["src"]},
        ]),
    );
    recast()
        .current_dir(dir.path())
        .args(["--apply", "--batch", "batch.json"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("rule 2 of batch.json: unknown field `pahts`"));
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Foo\n");
}

#[test]
fn a_rename_says_which_of_its_names_matched_nothing() {
    let dir = fixture(&[("a.txt", "Foo Baz\n")]);
    let note = "recast: 1 name(s) matched nothing: `Bra`\n";
    let some = ["--rename", "Foo=One", "--rename", "Bra=Two"];
    let every = ["--rename", "Foo=One", "--rename", "Baz=Two"];

    assert_eq!(report(dir.path(), &some)["unmatched_names"], json!(["Bra"]));
    assert_eq!(report(dir.path(), &every).get("unmatched_names"), None);
    for (names, note) in [(some, note), (every, "")] {
        let run = || {
            let mut command = recast();
            command.current_dir(dir.path()).args(names);
            command
        };
        run().assert().success().stderr(note);
        run().arg("--stdin").write_stdin("Foo Baz\n").assert().success().stderr(note);
    }
    recast()
        .current_dir(dir.path())
        .arg("--apply")
        .args(some)
        .assert()
        .success()
        .stderr(format!("{note}recast: applying 1 file(s), 1 match(es).\n"));
}
