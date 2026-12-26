#![allow(clippy::unwrap_used)]

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn fixture(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for (name, body) in files {
        let path = dir.path().join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, body).unwrap();
    }
    dir
}

fn recast() -> Command {
    Command::cargo_bin("recast").unwrap()
}

#[test]
fn diff_mode_exits_zero_and_shows_changes() {
    let dir = fixture(&[("a.txt", "Old name\n")]);
    recast()
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("-Old name").and(predicate::str::contains("+New name")));
}

#[test]
fn apply_mode_writes_files_and_reports_to_stderr() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--apply")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("applying 1 file"));
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "New\n");
}

#[test]
fn check_mode_exit_one_when_changes_pending() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast().arg("--check").arg("Old").arg("New").arg(dir.path()).assert().code(1);
}

#[test]
fn check_mode_exit_zero_when_already_applied() {
    let dir = fixture(&[("a.txt", "New\n")]);
    recast()
        .arg("--check")
        .arg("--at-least")
        .arg("0")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(0);
}

#[test]
fn check_mode_zero_matches_exits_two_by_default() {
    let dir = fixture(&[("a.txt", "New\n")]);
    recast()
        .arg("--check")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn zero_match_typo_pattern_exits_two() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("ZZZ_TYPO_NEVER_PRESENT")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn zero_match_typo_pattern_honors_explicit_at_least() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--at-least")
        .arg("2")
        .arg("ZZZ_TYPO_NEVER_PRESENT")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("found 0, required at least 2"));
}

#[test]
fn zero_match_json_reports_too_few_matches() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--json")
        .arg("ZZZ_TYPO_NEVER_PRESENT")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stdout(
            predicate::str::contains(r#""kind":"error""#)
                .and(predicate::str::contains(r#""error":"too_few_matches""#)),
        );
}

#[test]
fn zero_match_apply_exits_two_and_leaves_tree_untouched() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--apply")
        .arg("ZZZ_TYPO_NEVER_PRESENT")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2);
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Old\n");
}

#[test]
fn structural_zero_match_exits_two() {
    let dir = fixture(&[("lib.rs", "struct Foo {}\n")]);
    recast()
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn never_present() {}")
        .arg("ignored")
        .arg("fn replaced() {}")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn match_guard_violation_exits_two() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--at-least")
        .arg("5")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn json_plan_emits_kind_plan() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--json")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(r#""kind":"plan""#));
}

#[test]
fn json_error_exits_two_with_machine_readable_kind() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--json")
        .arg("--at-least")
        .arg("5")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stdout(
            predicate::str::contains(r#""kind":"error""#)
                .and(predicate::str::contains(r#""error":"too_few_matches""#))
                .and(predicate::str::contains(r#""exit_code":2"#)),
        );
}

#[test]
fn already_applied_message_on_rerun_with_at_least_zero() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast().arg("--apply").arg("Old").arg("New").arg(dir.path()).assert().success();
    recast()
        .arg("--at-least")
        .arg("0")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("already applied"));
}

#[test]
fn rerun_without_at_least_zero_exits_two() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast().arg("--apply").arg("Old").arg("New").arg(dir.path()).assert().success();
    recast()
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn stdin_mode_rewrites_buffer_to_stdout() {
    recast()
        .arg("--stdin")
        .arg("Old")
        .arg("New")
        .write_stdin("fn OldName() { Old(); }\n")
        .assert()
        .success()
        .stdout("fn NewName() { New(); }\n");
}

#[test]
fn stdin_mode_guard_violation_exits_two() {
    recast()
        .arg("--stdin")
        .arg("--at-least")
        .arg("5")
        .arg("Old")
        .arg("New")
        .write_stdin("Old once\n")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn stdin_mode_zero_matches_with_at_least_zero() {
    recast()
        .arg("--stdin")
        .arg("--at-least")
        .arg("0")
        .arg("Zzz")
        .arg("Q")
        .write_stdin("unrelated\n")
        .assert()
        .success()
        .stdout("unrelated\n");
}

#[test]
fn script_mode_apply_uppercases_via_rhai() {
    let dir = fixture(&[("a.txt", "foo bar baz\n")]);
    let script = dir.path().join("uc.rhai");
    fs::write(&script, "captures[1].to_upper()").unwrap();
    recast()
        .arg("--script")
        .arg(&script)
        .arg("--apply")
        .arg(r"\b(\w+)\b")
        .arg("")
        .arg(dir.path().join("a.txt"))
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "FOO BAR BAZ\n");
}

#[test]
fn script_mode_stdin_increments_number() {
    let dir = fixture(&[("bump.rhai", "(parse_int(whole) + 1).to_string()")]);
    recast()
        .arg("--stdin")
        .arg("--script")
        .arg(dir.path().join("bump.rhai"))
        .arg(r"\d+")
        .arg("")
        .write_stdin("version 3\n")
        .assert()
        .success()
        .stdout("version 4\n");
}

#[test]
fn structural_mode_renames_function_via_tree_sitter() {
    let dir = fixture(&[("lib.rs", "fn old_fn() {}\nfn other() { old_fn(); }\n")]);
    recast()
        .arg("--lang")
        .arg("rust")
        .arg("--query")
        .arg(r#"((identifier) @id (#eq? @id "old_fn"))"#)
        .arg("--apply")
        .arg("ignored")
        .arg("new_fn")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("lib.rs")).unwrap(),
        "fn new_fn() {}\nfn other() { new_fn(); }\n"
    );
}

#[test]
fn structural_mode_stdin_uses_capture_template() {
    recast()
        .arg("--lang")
        .arg("rust")
        .arg("--query")
        .arg(r#"(function_item name: (identifier) @name) @root"#)
        .arg("--stdin")
        .arg("ignored")
        .arg("fn ${name}_v2() {}")
        .write_stdin("fn foo() {}\n")
        .assert()
        .success()
        .stdout("fn foo_v2() {}\n");
}

/// Pull the full digest out of a preview's summary.
fn digest_of(dir: &std::path::Path, args: &[&str]) -> String {
    let out = recast().args(args).arg(dir).assert().success().get_output().stdout.clone();
    let text = String::from_utf8(out).unwrap();
    text.lines()
        .find_map(|l| l.strip_prefix("recast: plan "))
        .unwrap_or_else(|| panic!("no digest in preview output:\n{text}"))
        .to_owned()
}

#[test]
fn a_preview_digest_applies_when_the_tree_is_untouched() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a: ReadOutcome = x;\n");
}

/// The case the digest exists for: `b.rs` matched nothing at preview
/// time, so it never appeared in the reviewed diff, then gained a match
/// before apply. Hashing only the files that *would* change would wave
/// this through.
#[test]
fn a_candidate_that_gains_a_match_after_preview_invalidates_it() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n"), ("b.rs", "no match here\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    fs::write(dir.path().join("b.rs"), "let b: Outcome = y;\n").unwrap();

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3)
        .stderr(predicate::str::contains("plan digest mismatch"));

    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a: Outcome = x;\n");
    assert_eq!(fs::read_to_string(dir.path().join("b.rs")).unwrap(), "let b: Outcome = y;\n");
}

#[test]
fn an_edit_to_a_matched_file_after_preview_invalidates_it() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    fs::write(dir.path().join("a.rs"), "let a: Outcome = CHANGED;\n").unwrap();

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3);
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a: Outcome = CHANGED;\n");
}

#[test]
fn a_new_in_scope_file_after_preview_invalidates_it() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    fs::write(dir.path().join("c.rs"), "unrelated\n").unwrap();

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3);
}

#[test]
fn a_different_recipe_cannot_reuse_an_approval() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    // Same tree, same pattern, different replacement.
    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("OtherOutcome")
        .arg(dir.path())
        .assert()
        .code(3);
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a: Outcome = x;\n");
}

#[test]
fn dropping_an_option_cannot_reuse_an_approval() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3);
}

#[test]
fn a_short_digest_is_refused_as_an_approval() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest[..8])
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3)
        .stderr(predicate::str::contains("64 hex characters"));
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a: Outcome = x;\n");
}

#[test]
fn the_preview_digest_is_a_full_64_hex_string() {
    let dir = fixture(&[("a.rs", "let a: Outcome = x;\n")]);
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);
    assert_eq!(digest.len(), 64, "{digest}");
    assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()), "{digest}");
}

fn write_batch(dir: &std::path::Path, body: &str) -> std::path::PathBuf {
    let file = dir.join("batch.json");
    fs::write(&file, body).unwrap();
    file
}

/// A malformed batch must fail on the config, before any planning, and
/// never leave a partial write behind.
#[test]
fn malformed_batch_configs_are_refused_without_writing() {
    // `DIR` stands in for the fixture path, so no case reaches outside it.
    let cases: [(&str, &str); 5] = [
        ("not json at all", "parse batch file"),
        (r#"{"rewrites":[]}"#, "no rewrite rules"),
        (r#"{"rewrites":[{"paths":[],"rename":{"A":"B"}}]}"#, "lists no paths"),
        // A self-feeding map is refused inside a batch exactly as it is
        // for a lone --rename.
        (r#"{"rewrites":[{"paths":["DIR"],"rename":{"Foo":"Foo Bar"}}]}"#, "does not settle"),
        (r#"{"rewrites":[{"paths":["DIR"],"rename":{"":"B"}}]}"#, "empty name"),
    ];

    for (template, expected) in cases {
        let dir = fixture(&[("a.rs", "let a = Outcome;\n")]);
        let body = &template.replace("DIR", &dir.path().display().to_string());
        let batch = write_batch(dir.path(), body);
        recast()
            .arg("--apply")
            .arg("--batch")
            .arg(&batch)
            .assert()
            .failure()
            .stderr(predicate::str::contains(expected));
        assert_eq!(
            fs::read_to_string(dir.path().join("a.rs")).unwrap(),
            "let a = Outcome;\n",
            "wrote despite a malformed batch: {body}"
        );
    }
}

#[test]
fn a_missing_batch_file_is_refused() {
    recast()
        .arg("--batch")
        .arg("/nonexistent/batch.json")
        .assert()
        .failure()
        .stderr(predicate::str::contains("read batch file"));
}

#[test]
fn batch_preview_then_approved_apply_lands_the_reviewed_change() {
    let dir = fixture(&[
        ("glob/mod.rs", "fn f() -> Outcome {}\n"),
        ("editor/mod.rs", "fn f() -> Outcome {}\n"),
    ]);
    let batch = write_batch(
        dir.path(),
        &format!(
            r#"{{"rewrites":[
                {{"paths":["{0}/glob"],  "rename":{{"Outcome":"GlobOutcome"}}}},
                {{"paths":["{0}/editor"],"rename":{{"Outcome":"ReadOutcome"}}}}]}}"#,
            dir.path().display()
        ),
    );

    let digest = digest_of(&batch, &["--batch"]);
    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--batch")
        .arg(&batch)
        .assert()
        .success();

    assert_eq!(
        fs::read_to_string(dir.path().join("glob/mod.rs")).unwrap(),
        "fn f() -> GlobOutcome {}\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("editor/mod.rs")).unwrap(),
        "fn f() -> ReadOutcome {}\n"
    );
}

#[test]
fn a_stale_batch_approval_writes_nothing() {
    let dir = fixture(&[("glob/mod.rs", "fn f() -> Outcome {}\n")]);
    let batch = write_batch(
        dir.path(),
        &format!(
            r#"{{"rewrites":[{{"paths":["{}/glob"],"rename":{{"Outcome":"GlobOutcome"}}}}]}}"#,
            dir.path().display()
        ),
    );
    let digest = digest_of(&batch, &["--batch"]);

    fs::write(dir.path().join("glob/mod.rs"), "fn f() -> Outcome { moved() }\n").unwrap();

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--batch")
        .arg(&batch)
        .assert()
        .code(3)
        .stderr(predicate::str::contains("plan digest mismatch"));
    assert_eq!(
        fs::read_to_string(dir.path().join("glob/mod.rs")).unwrap(),
        "fn f() -> Outcome { moved() }\n"
    );
}

#[test]
fn conflicting_batch_rules_write_nothing() {
    let dir = fixture(&[("editor/mod.rs", "fn f() -> Outcome {}\n")]);
    let batch = write_batch(
        dir.path(),
        &format!(
            r#"{{"rewrites":[
                {{"paths":["{0}"],       "rename":{{"Outcome":"GlobOutcome"}}}},
                {{"paths":["{0}/editor"],"rename":{{"Outcome":"ReadOutcome"}}}}]}}"#,
            dir.path().display()
        ),
    );

    recast()
        .arg("--apply")
        .arg("--batch")
        .arg(&batch)
        .assert()
        .code(3)
        .stderr(predicate::str::contains("batch rules disagree"));
    assert_eq!(
        fs::read_to_string(dir.path().join("editor/mod.rs")).unwrap(),
        "fn f() -> Outcome {}\n",
        "a conflicting batch must write nothing"
    );
}

#[test]
fn overlapping_paths_count_each_file_and_match_once() {
    let dir = fixture(&[("src/a.txt", "Foo Foo\n"), ("b.txt", "Foo\n")]);
    let absolute = dir.path().join("src");
    let absolute = absolute.to_str().unwrap();
    for (paths, files, matches, shown) in [
        ([".", "src"], 2, 3, "src/a.txt"),
        (["src", "."], 2, 3, "src/a.txt"),
        (["src", "src"], 1, 2, "src/a.txt"),
        (["src", absolute], 1, 2, "src/a.txt"),
        ([absolute, "src"], 1, 2, "src/a.txt"),
        (["src/../src", "src"], 1, 2, "src/a.txt"),
        (["src/a.txt", "./src"], 1, 2, "src/a.txt"),
    ] {
        recast()
            .current_dir(dir.path())
            .arg("--json")
            .args(["Foo", "Bar"])
            .args(paths)
            .assert()
            .success()
            .stdout(
                predicate::str::contains(format!(
                    r#""files_scanned":{files},"total_matches":{matches}"#
                ))
                .and(predicate::str::contains(format!(r#""files_changed":{files}"#)))
                .and(predicate::str::contains(format!(r#"{{"path":"{shown}","matches":2}}"#))),
            );
    }
}

#[test]
fn overlapping_batch_scopes_that_disagree_write_nothing_however_they_are_spelled() {
    for scopes in [[".", "src"], ["src", "."], ["src", "./src"], ["src", "src/../src"]] {
        let dir = fixture(&[("src/a.txt", "Foo\n"), ("b.txt", "other\n")]);
        let batch = write_batch(
            dir.path(),
            &format!(
                r#"{{"rewrites":[
                    {{"paths":["{}"],"rename":{{"Foo":"One"}}}},
                    {{"paths":["{}"],"rename":{{"Foo":"Two"}}}}]}}"#,
                scopes[0], scopes[1]
            ),
        );
        recast()
            .current_dir(dir.path())
            .args(["--apply", "--json", "--batch"])
            .arg(&batch)
            .assert()
            .code(3)
            .stdout(predicate::str::contains(r#""error":"batch_conflict""#).and(
                predicate::str::contains(
                    "`Foo` would become `One` under rule 1 and `Two` under rule 2",
                ),
            ));
        assert_eq!(fs::read_to_string(dir.path().join("src/a.txt")).unwrap(), "Foo\n");
    }
}

#[test]
fn overlapping_batch_scopes_that_agree_count_a_match_once() {
    let dir = fixture(&[("src/a.txt", "Foo\n")]);
    let batch = write_batch(
        dir.path(),
        r#"{"rewrites":[
            {"paths":["src"],"rename":{"Foo":"One"}},
            {"paths":["./src"],"rename":{"Foo":"One"}}]}"#,
    );
    recast()
        .current_dir(dir.path())
        .args(["--apply", "--batch"])
        .arg(&batch)
        .assert()
        .success()
        .stderr(predicate::str::contains("applying 1 file(s), 1 match(es)"));
    assert_eq!(fs::read_to_string(dir.path().join("src/a.txt")).unwrap(), "One\n");
}

#[test]
fn a_partly_overlapping_claim_names_both_rules_and_what_each_would_write() {
    let dir = fixture(&[("a.txt", "x a-b-c y\n")]);
    let batch = write_batch(
        dir.path(),
        r#"{"rewrites":[
            {"paths":["a.txt"],"rename":{"other":"thing"}},
            {"paths":["a.txt"],"rename":{"b-c":"Y"}},
            {"paths":["a.txt"],"rename":{"a-b":"X"}}]}"#,
    );
    recast().current_dir(dir.path()).arg("--batch").arg(&batch).assert().code(3).stderr(
        predicate::str::contains("`a-b-c` would become `X-c` under rule 3 and `a-Y` under rule 2"),
    );
}

#[test]
fn a_typed_dot_after_other_paths_scans_the_whole_folder() {
    let dir = fixture(&[("a/1.txt", "Foo\n"), ("b/2.txt", "Foo\n"), ("c.txt", "Foo\n")]);
    for (paths, files) in [
        (&["a", "b", "."][..], 3),
        (&["a", "b", "./"][..], 3),
        (&["a", "."][..], 3),
        (&["."][..], 3),
        (&[][..], 3),
        (&["a", "b"][..], 2),
        (&["a"][..], 1),
    ] {
        recast()
            .current_dir(dir.path())
            .args(["--rename", "Foo=Bar"])
            .args(paths)
            .assert()
            .success()
            .stdout(predicate::str::contains(format!("across {files} scanned")));
        recast()
            .current_dir(dir.path())
            .args(["--search", "Foo"])
            .args(paths)
            .assert()
            .success()
            .stdout(predicate::str::contains(format!("{files} files scanned")));
    }
}

#[test]
fn recover_accepts_overlapping_paths() {
    let dir =
        fixture(&[("src/.a.txt.recast.bak.3", "old\n"), ("src/.a.txt.recast.bak.7", "new\n")]);
    recast()
        .current_dir(dir.path())
        .args(["--recover", ".", "src"])
        .assert()
        .success()
        .stderr(predicate::str::contains("recovered 1 backup(s), removed 1 stale backup(s)"));
    assert_eq!(fs::read_to_string(dir.path().join("src/a.txt")).unwrap(), "new\n");
}

#[test]
fn a_batch_renames_one_name_differently_per_scope() {
    let dir = fixture(&[
        ("glob/mod.rs", "Outcome\n"),
        ("editor/mod.rs", "Outcome\n"),
        ("exec/mod.rs", "Outcome\n"),
    ]);
    let batch = write_batch(
        dir.path(),
        &format!(
            r#"{{"rewrites":[
                {{"paths":["{0}/glob"],  "rename":{{"Outcome":"GlobOutcome"}}}},
                {{"paths":["{0}/editor"],"rename":{{"Outcome":"ReadOutcome"}}}},
                {{"paths":["{0}/exec"],  "rename":{{"Outcome":"ExecutionOutcome"}}}}]}}"#,
            dir.path().display()
        ),
    );

    recast().arg("--apply").arg("--batch").arg(&batch).assert().success();
    for (file, expected) in [
        ("glob/mod.rs", "GlobOutcome\n"),
        ("editor/mod.rs", "ReadOutcome\n"),
        ("exec/mod.rs", "ExecutionOutcome\n"),
    ] {
        assert_eq!(fs::read_to_string(dir.path().join(file)).unwrap(), expected, "{file}");
    }
}

/// A non-UTF-8 candidate is still part of the approval: editing one must
/// invalidate a digest even though recast would never rewrite it.
#[test]
fn editing_a_binary_candidate_invalidates_the_approval() {
    let dir = fixture(&[("a.rs", "let a = Outcome;\n")]);
    fs::write(dir.path().join("blob.bin"), [0xff, 0xfe, 0x00, 0x01, b'o', b'n', b'e']).unwrap();
    let digest = digest_of(dir.path(), &["--literal", "--word", "Outcome", "ReadOutcome"]);

    fs::write(dir.path().join("blob.bin"), [0xff, 0xfe, 0x00, 0x01, b't', b'w', b'o']).unwrap();

    recast()
        .arg("--apply")
        .arg("--expect")
        .arg(&digest)
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3);
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "let a = Outcome;\n");
}

#[test]
fn rename_keeps_dependent_renames_apart_in_one_pass() {
    let dir = fixture(&[("c.rs", "use Foo;\nuse Bar;\nfn f(a: Foo, b: Bar) {}\n")]);
    recast()
        .arg("--apply")
        .arg("--rename")
        .arg("Foo=Bar")
        .arg("--rename")
        .arg("Bar=Baz")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("c.rs")).unwrap(),
        "use Bar;\nuse Baz;\nfn f(a: Bar, b: Baz) {}\n"
    );
}

#[test]
fn two_sequential_runs_still_collapse_which_is_why_rename_exists() {
    let dir = fixture(&[("c.rs", "use Foo;\nuse Bar;\n")]);
    recast().arg("--apply").arg(r"\bFoo\b").arg("Bar").arg(dir.path()).assert().success();
    recast().arg("--apply").arg(r"\bBar\b").arg("Baz").arg(dir.path()).assert().success();
    assert_eq!(fs::read_to_string(dir.path().join("c.rs")).unwrap(), "use Baz;\nuse Baz;\n");
}

#[test]
fn rename_swaps_two_names() {
    let dir = fixture(&[("a.txt", "Foo Bar Foo\n")]);
    recast()
        .arg("--apply")
        .arg("--rename")
        .arg("Foo=Bar")
        .arg("--rename")
        .arg("Bar=Foo")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Bar Foo Bar\n");
}

#[test]
fn rename_says_when_the_map_is_correct_only_once() {
    let dir = fixture(&[("a.txt", "Foo Bar\n")]);
    recast()
        .arg("--rename")
        .arg("Foo=Bar")
        .arg("--rename")
        .arg("Bar=Baz")
        .arg(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("correct exactly once"));
}

#[test]
fn rename_stays_quiet_when_the_map_is_rerunnable() {
    let dir = fixture(&[("a.txt", "Foo Bar\n")]);
    recast()
        .arg("--rename")
        .arg("Foo=Qux")
        .arg("--rename")
        .arg("Bar=Quux")
        .arg(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("correct exactly once").not());
}

#[test]
fn rename_refuses_a_map_that_feeds_itself() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    recast()
        .arg("--rename")
        .arg("Foo=Foo Bar")
        .arg(dir.path())
        .assert()
        .code(3)
        .stderr(predicate::str::contains("does not settle"));
}

#[test]
fn rename_json_error_kind_for_a_diverging_map() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    recast()
        .arg("--json")
        .arg("--rename")
        .arg("Foo=Foo Bar")
        .arg(dir.path())
        .assert()
        .code(3)
        .stdout(predicate::str::contains(r#""error":"rename_map_diverges""#));
}

#[test]
fn rename_rejects_a_spec_without_an_equals_sign() {
    let dir = fixture(&[("a.txt", "Foo\n")]);
    recast().arg("--rename").arg("Foo").arg(dir.path()).assert().failure();
}

#[test]
fn rename_matches_whole_words_only() {
    let dir = fixture(&[("a.txt", "Foo Foobar barFoo\n")]);
    recast().arg("--apply").arg("--rename").arg("Foo=X").arg(dir.path()).assert().success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "X Foobar barFoo\n");
}

#[test]
fn rename_honors_the_match_guard() {
    let dir = fixture(&[("a.txt", "nothing here\n")]);
    recast()
        .arg("--rename")
        .arg("Foo=Bar")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("match-count guard violated"));
}

#[test]
fn rename_works_on_stdin() {
    recast()
        .arg("--stdin")
        .arg("--rename")
        .arg("Foo=Bar")
        .arg("--rename")
        .arg("Bar=Baz")
        .write_stdin("Foo Bar\n")
        .assert()
        .success()
        .stdout("Bar Baz\n");
}

#[test]
fn rename_conflicts_with_other_pattern_modes() {
    for flag in ["--literal", "--word", "--ignore-case", "--search"] {
        recast()
            .arg("--rename")
            .arg("Foo=Bar")
            .arg(flag)
            .assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }
}

#[test]
fn literal_flag_writes_dollar_signs_unchanged() {
    for replacement in ["$100", "$HOME/bin", "${panel.id}-icon", "$$"] {
        let dir = fixture(&[("a.txt", "a cost b\n"), ("b.txt", "cost\n")]);
        recast()
            .arg("--apply")
            .arg("--literal")
            .arg("cost")
            .arg(replacement)
            .arg(dir.path())
            .assert()
            .success();
        assert_eq!(
            fs::read_to_string(dir.path().join("a.txt")).unwrap(),
            format!("a {replacement} b\n")
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("b.txt")).unwrap(),
            format!("{replacement}\n")
        );
    }
}

#[test]
fn literal_flag_writes_dollar_signs_unchanged_on_stdin() {
    for replacement in ["$100", "$HOME/bin", "${panel.id}-icon", "$$"] {
        recast()
            .arg("--stdin")
            .arg("--literal")
            .arg("cost")
            .arg(replacement)
            .write_stdin("a cost b\n")
            .assert()
            .success()
            .stdout(format!("a {replacement} b\n"));
    }
}

#[test]
fn a_reference_to_a_missing_group_is_refused_before_any_write() {
    for (replacement, message) in [
        ("$1_new", "refers to `$1_new`, but the pattern has no such group; write `${1}_new`"),
        ("$1mod", "refers to `$1mod`, but the pattern has no such group; write `${1}mod`"),
        ("$name", "refers to `$name`, but the pattern has no such group; write `$$`"),
        ("$9", "refers to `$9`, but the pattern has no such group; write `$$`"),
    ] {
        let dir = fixture(&[("a.txt", "x_old\n"), ("b.txt", "y_old\n"), ("c.txt", "none\n")]);
        recast()
            .arg("--apply")
            .arg(r"(\w)_old")
            .arg(replacement)
            .arg(dir.path())
            .assert()
            .code(3)
            .stderr(predicate::str::contains(message));
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "x_old\n");
        assert_eq!(fs::read_to_string(dir.path().join("b.txt")).unwrap(), "y_old\n");
    }
}

#[test]
fn a_reference_to_a_missing_group_has_its_own_json_error() {
    let dir = fixture(&[("a.txt", "x_old\n")]);
    recast().arg("--json").arg(r"(\w)_old").arg("$1_new").arg(dir.path()).assert().code(3).stdout(
        predicate::str::contains(r#""error":"unknown_group""#)
            .and(predicate::str::contains("`${1}_new`"))
            .and(predicate::str::contains(r#""remedies":[]"#)),
    );
}

#[test]
fn a_reference_to_a_missing_group_is_refused_on_stdin() {
    recast()
        .arg("--stdin")
        .arg(r"(\w)_old")
        .arg("$1_new")
        .write_stdin("x_old\n")
        .assert()
        .code(3)
        .stdout("")
        .stderr(predicate::str::contains("write `${1}_new`"));
}

#[test]
fn a_script_run_ignores_a_reference_to_a_missing_group() {
    let dir = fixture(&[("up.rhai", "whole.to_upper()"), ("a.txt", "abc\n")]);
    let script = dir.path().join("up.rhai");
    recast()
        .arg("--stdin")
        .arg("--script")
        .arg(&script)
        .arg("abc")
        .arg("$9")
        .write_stdin("abc\n")
        .assert()
        .success()
        .stdout("ABC\n");

    recast()
        .arg("--apply")
        .arg("--script")
        .arg(&script)
        .arg("abc")
        .arg("$9")
        .arg(dir.path().join("a.txt"))
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "ABC\n");
}

#[test]
fn word_flag_rewrites_only_whole_words() {
    let dir = fixture(&[("a.txt", "foo foobar barfoo foo\n")]);
    recast().arg("--apply").arg("--word").arg("foo").arg("X").arg(dir.path()).assert().success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "X foobar barfoo X\n");
}

#[test]
fn word_flag_short_form_is_dash_w() {
    let dir = fixture(&[("a.txt", "foo foobar\n")]);
    recast().arg("--apply").arg("-w").arg("foo").arg("X").arg(dir.path()).assert().success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "X foobar\n");
}

#[test]
fn word_flag_turns_a_non_convergent_prefix_rename_into_a_clean_one() {
    let dir = fixture(&[("a.txt", "fn f(x: Outcome) -> ReadOutcome {}\n")]);
    recast().arg("--literal").arg("Outcome").arg("ReadOutcome").arg(dir.path()).assert().code(3);

    recast()
        .arg("--apply")
        .arg("--literal")
        .arg("--word")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("a.txt")).unwrap(),
        "fn f(x: ReadOutcome) -> ReadOutcome {}\n"
    );
}

#[test]
fn word_flag_matches_a_pattern_whose_edges_are_not_word_characters() {
    let dir = fixture(&[("a.txt", "x -foo- y\n")]);
    recast()
        .arg("--apply")
        .arg("--literal")
        .arg("--word")
        .arg("--")
        .arg("-foo-")
        .arg("Z")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "x Z y\n");
}

#[test]
fn word_flag_is_rejected_in_structural_mode() {
    let dir = fixture(&[("lib.rs", "fn old_fn() {}\n")]);
    recast()
        .arg("--word")
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn old_fn() {}")
        .arg("ignored")
        .arg("fn new_fn() {}")
        .arg(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot be used with"));
}

#[test]
fn search_honors_word_flag() {
    let dir = fixture(&[("a.txt", "foo foobar barfoo foo\n")]);
    recast()
        .arg("--search")
        .arg("--word")
        .arg("foo")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("2 matches in 1 file"));
}

#[test]
fn stdin_honors_word_flag() {
    recast()
        .arg("--stdin")
        .arg("--word")
        .arg("foo")
        .arg("X")
        .write_stdin("foo foobar\n")
        .assert()
        .success()
        .stdout("X foobar\n");
}

#[test]
fn non_convergent_replacement_blames_the_replacement_and_names_the_override() {
    let dir = fixture(&[("a.txt", "let x = Outcome;\n")]);
    recast()
        .arg("--literal")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3)
        .stderr(
            predicate::str::contains("replacement itself still matches")
                .and(predicate::str::contains("--allow-non-convergent")),
        );
}

#[test]
fn non_convergent_context_gives_different_advice() {
    let dir = fixture(&[("a.txt", "aabb\n")]);
    recast().arg("ab").arg("a").arg(dir.path()).assert().code(3).stderr(
        predicate::str::contains("surrounding text")
            .and(predicate::str::contains("matching whole words will not help"))
            .and(predicate::str::contains("--allow-non-convergent"))
            .and(predicate::str::contains("--word").not()),
    );
}

#[test]
fn cli_renders_remedies_as_its_own_flags() {
    let dir = fixture(&[("a.txt", "Old\n")]);
    recast()
        .arg("--at-least")
        .arg("5")
        .arg("Old")
        .arg("New")
        .arg(dir.path())
        .assert()
        .code(2)
        .stderr(predicate::str::contains("see --at-least"));
}

#[test]
fn cli_json_error_carries_typed_remedies() {
    let dir = fixture(&[("a.txt", "let x = Outcome;\n")]);
    recast()
        .arg("--json")
        .arg("--literal")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(dir.path())
        .assert()
        .code(3)
        .stdout(predicate::str::contains(r#""remedies":["word","allow_non_convergent"]"#));
}

#[test]
fn non_convergent_json_kind_distinguishes_the_two_causes() {
    let by_replacement = fixture(&[("a.txt", "let x = Outcome;\n")]);
    recast()
        .arg("--json")
        .arg("--literal")
        .arg("Outcome")
        .arg("ReadOutcome")
        .arg(by_replacement.path())
        .assert()
        .code(3)
        .stdout(predicate::str::contains(r#""error":"non_convergent_replacement""#));

    let by_context = fixture(&[("b.txt", "aabb\n")]);
    recast()
        .arg("--json")
        .arg("ab")
        .arg("a")
        .arg(by_context.path())
        .assert()
        .code(3)
        .stdout(predicate::str::contains(r#""error":"non_convergent_context""#));
}

#[test]
fn allow_non_convergent_overrides_both_causes() {
    let dir = fixture(&[("a.txt", "aabb\n")]);
    recast().arg("--allow-non-convergent").arg("ab").arg("a").arg(dir.path()).assert().success();
}

#[test]
fn syntax_regression_guard_rejects_and_leaves_file_untouched() {
    let body = "fn a() {\n    work();\n}\nfn b() {}\n";
    let dir = fixture(&[("a.rs", body)]);
    recast()
        .arg("--apply")
        .arg(r"fn a\(\) \{\n")
        .arg("")
        .arg(dir.path())
        .assert()
        .code(3)
        .stderr(predicate::str::contains("syntax error"));
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), body);
}

#[test]
fn allow_syntax_errors_flag_overrides_guard() {
    let dir = fixture(&[("a.rs", "fn a() {\n    work();\n}\nfn b() {}\n")]);
    recast()
        .arg("--apply")
        .arg("--allow-syntax-errors")
        .arg(r"fn a\(\) \{\n")
        .arg("")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(fs::read_to_string(dir.path().join("a.rs")).unwrap(), "    work();\n}\nfn b() {}\n");
}

#[test]
fn structural_include_leading_attrs_removes_attrs_and_docs() {
    let dir = fixture(&[("lib.rs", "/// doc\n#[test]\nfn drop_me() {}\nfn keep() {}\n")]);
    recast()
        .arg("--apply")
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn drop_me() {}")
        .arg("--include-leading-attrs")
        .arg("ignored")
        .arg("")
        .arg(dir.path())
        .assert()
        .success();
    let out = fs::read_to_string(dir.path().join("lib.rs")).unwrap();
    assert!(!out.contains("#[test]"), "attr orphaned: {out:?}");
    assert!(!out.contains("/// doc"), "doc orphaned: {out:?}");
    assert!(out.contains("fn keep() {}"), "sibling lost: {out:?}");
}

#[test]
fn structural_without_flag_orphans_attrs() {
    let dir = fixture(&[("lib.rs", "#[test]\nfn drop_me() {}\nfn keep() {}\n")]);
    recast()
        .arg("--apply")
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn drop_me() {}")
        .arg("ignored")
        .arg("")
        .arg(dir.path())
        .assert()
        .success();
    let out = fs::read_to_string(dir.path().join("lib.rs")).unwrap();
    assert!(out.contains("#[test]"), "attr should remain without flag: {out:?}");
}

#[test]
fn structural_mode_unknown_language_errors() {
    recast()
        .arg("--lang")
        .arg("klingon")
        .arg("--query")
        .arg("(identifier) @id")
        .arg("pat")
        .arg("rep")
        .assert()
        .code(3)
        .stderr(predicate::str::contains("unknown language"));
}

#[test]
fn structural_friendly_ast_pattern_renames_function() {
    let dir = fixture(&[("lib.rs", "fn old_thing() {}\nfn keep() {}\n")]);
    recast()
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn old_thing() {}")
        .arg("--apply")
        .arg("ignored")
        .arg("fn new_thing() {}")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("lib.rs")).unwrap(),
        "fn new_thing() {}\nfn keep() {}\n"
    );
}

#[test]
fn structural_friendly_ast_metavar_captures_name() {
    let dir = fixture(&[("lib.rs", "fn foo() {}\nfn bar() {}\n")]);
    recast()
        .arg("--lang")
        .arg("rust")
        .arg("--ast")
        .arg("fn $NAME() {}")
        .arg("--apply")
        .arg("ignored")
        .arg("fn ${NAME}_v2() {}")
        .arg(dir.path())
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(dir.path().join("lib.rs")).unwrap(),
        "fn foo_v2() {}\nfn bar_v2() {}\n"
    );
}

#[test]
fn recover_flag_restores_orphan_backup() {
    let dir = TempDir::new().unwrap();
    let a = dir.path().join("a.txt");
    let bak = dir.path().join(".a.txt.recast.bak.42");
    fs::write(&bak, "Original\n").unwrap();
    recast()
        .arg("--recover")
        .arg(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::contains("recovered 1 backup"));
    assert!(!bak.exists());
    assert_eq!(fs::read_to_string(&a).unwrap(), "Original\n");
}

#[test]
fn completions_flag_outputs_shell_script() {
    recast()
        .arg("--completions")
        .arg("bash")
        .assert()
        .success()
        .stdout(predicate::str::contains("_recast()"));
}

mod search_tests {
    use std::fs;

    use assert_cmd::Command;
    use predicates::prelude::*;
    use tempfile::TempDir;

    fn recast() -> Command {
        Command::cargo_bin("recast").unwrap()
    }

    fn fixture(files: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        for (name, body) in files {
            let path = dir.path().join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&path, body).unwrap();
        }
        dir
    }

    #[test]
    fn search_exits_zero_and_shows_matches() {
        let dir = fixture(&[("a.txt", "foo bar foo\n")]);
        recast()
            .arg("foo")
            .arg("--search")
            .arg(dir.path())
            .assert()
            .success()
            .stdout(predicate::str::contains("a.txt:1:1: foo"))
            .stdout(predicate::str::contains("2 matches in 1 file"));
    }

    #[test]
    fn search_quiet_shows_only_summary() {
        let dir = fixture(&[("a.txt", "foo\n")]);
        recast()
            .arg("foo")
            .arg("--search")
            .arg("--quiet")
            .arg(dir.path())
            .assert()
            .success()
            .stdout(predicate::str::contains("1 match in 1 file"));
    }

    #[test]
    fn search_json_emits_kind_search() {
        let dir = fixture(&[("a.txt", "foo\n")]);
        let out = recast()
            .arg("foo")
            .arg("--search")
            .arg("--json")
            .arg(dir.path())
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let s = String::from_utf8(out).unwrap();
        let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
        assert_eq!(v["kind"], "search");
        assert_eq!(v["total_matches"], 1);
        assert_eq!(v["files"][0]["matches"][0]["line"], 1);
        assert_eq!(v["files"][0]["matches"][0]["column"], 1);
        assert_eq!(v["files"][0]["matches"][0]["snippet"], "foo");
    }

    #[test]
    fn search_no_match_guard_violation_exits_two() {
        let dir = fixture(&[("a.txt", "bar\n")]);
        recast().arg("foo").arg("--search").arg(dir.path()).assert().code(2);
    }

    #[test]
    fn search_at_least_zero_allows_no_matches() {
        let dir = fixture(&[("a.txt", "bar\n")]);
        recast()
            .arg("foo")
            .arg("--search")
            .arg("--at-least")
            .arg("0")
            .arg(dir.path())
            .assert()
            .success();
    }

    #[test]
    fn search_does_not_modify_files() {
        let dir = fixture(&[("a.txt", "foo\n")]);
        recast().arg("foo").arg("--search").arg(dir.path()).assert().success();
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "foo\n");
    }

    #[test]
    fn search_conflicts_with_apply() {
        let dir = fixture(&[("a.txt", "foo\n")]);
        recast().arg("foo").arg("--search").arg("--apply").arg(dir.path()).assert().failure();
    }
}
