#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::cell::Cell;
use std::path::PathBuf;

use insta::assert_snapshot;

use super::*;
use crate::commit::ApplyOutcome;
use crate::error::Error;
use crate::leftovers::IncompleteRollback;
use crate::plan::{FileChange, Plan, PlanOutcome};

fn change(path: &str, matches: usize, before: &str, after: &str) -> FileChange {
    FileChange {
        path: PathBuf::from(path),
        link_target: None,
        matches,
        before: before.to_owned(),
        after: after.to_owned(),
    }
}

fn sample_changes() -> Vec<FileChange> {
    vec![
        change("src/a.rs", 2, "old old\n", "new new\n"),
        change("src/b.rs", 1, "keep\nold\n", "keep\nnew\n"),
    ]
}

/// List `count` files whose diff is `diff`, and count how many diffs are built.
fn list(count: usize, limit: usize, diff: &str) -> (Vec<Option<String>>, bool, usize) {
    let changes: Vec<FileChange> = (0..count).map(|_| change("a.txt", 1, "", "")).collect();
    let built = Cell::new(0);
    let (files, truncated) = list_changes(&changes, Some(limit), |_| {
        built.set(built.get() + 1);
        diff.to_owned()
    });
    for file in &files {
        let cut = file.diff.as_ref().is_some_and(|shown| shown != diff);
        assert_eq!(file.diff_truncated, cut, "{file:?}");
    }
    (files.into_iter().map(|file| file.diff).collect(), truncated, built.get())
}

#[test]
fn diffs_are_built_only_until_the_limit_is_reached() {
    let line = "123456789\n";
    let whole = Some(line.to_owned());
    // Room for all, and for exactly all.
    assert_eq!(list(3, 31, line), (vec![whole.clone(); 3], false, 3));
    assert_eq!(list(3, 30, line), (vec![whole.clone(); 3], false, 3));
    // The diff that does not fit is built, the ones after it are not.
    let two = vec![whole.clone(), whole.clone(), None, None, None];
    assert_eq!(list(5, 29, line), (two.clone(), true, 3));
    assert_eq!(list(5, 21, line), (two.clone(), true, 3));
    // Nothing fits after an exact fill, so no more is built.
    assert_eq!(list(5, 20, line), (two, true, 2));
    assert_eq!(list(1000, 0, line), (vec![None; 1000], true, 0));
    assert_eq!(list(0, 0, line), (vec![], false, 0));
}

/// `None` is for an apply whose diffs the caller has had.
#[test]
fn without_a_limit_to_cut_at_no_diff_is_built_and_none_counts_as_cut() {
    let changes = changes_plan().changes;
    let (files, truncated) = list_changes(&changes, None, |_| panic!("a diff was built"));
    assert_eq!((files.len(), truncated), (changes.len(), false));
    assert!(files.iter().all(|file| file.diff.is_none() && !file.diff_truncated));
}

#[test]
fn a_diff_is_cut_after_its_last_whole_line() {
    // Three bytes a line: two for the letter and one for its end.
    let diff = "\u{e9}\n\u{e8}\n";
    let first = Some("\u{e9}\n".to_owned());
    for (limit, shown) in [
        (1, None),
        (2, None),
        (3, first.clone()),
        (4, first.clone()),
        (5, first),
        (6, Some(diff.to_owned())),
    ] {
        assert_eq!(list(1, limit, diff), (vec![shown], limit < 6, 1), "limit {limit}");
    }
    assert_eq!(list(1, 3, "a line past the limit\n"), (vec![None], true, 1));
}

fn sample_skipped() -> SkippedFiles {
    let large = Error::FileTooLarge { path: PathBuf::new(), size: 20, limit: 10 };
    SkippedFiles::new(vec![
        SkippedFile::from_error("src/log.txt".as_ref(), large).unwrap(),
        SkippedFile::binary("src/logo.png".as_ref(), false),
    ])
}

fn changes_plan() -> Plan {
    Plan {
        changes: sample_changes(),
        total_matches: 3,
        files_scanned: 5,
        outcome: PlanOutcome::Changes,
        unmatched_names: vec![],
        skipped: sample_skipped(),
        digest: crate::digest::DigestBuilder::new().finish(),
    }
}

fn already_applied_plan() -> Plan {
    Plan {
        changes: vec![],
        total_matches: 0,
        files_scanned: 5,
        outcome: PlanOutcome::AlreadyApplied,
        unmatched_names: vec![],
        skipped: SkippedFiles::default(),
        digest: crate::digest::DigestBuilder::new().finish(),
    }
}

#[test]
fn plan_json_with_changes() {
    assert_snapshot!(from_plan(&changes_plan(), DEFAULT_MAX_DIFF_BYTES).to_line().unwrap());
}

#[test]
fn plan_json_already_applied() {
    assert_snapshot!(from_plan(&already_applied_plan(), DEFAULT_MAX_DIFF_BYTES).to_line().unwrap());
}

#[test]
fn apply_json_with_changes() {
    let plan = changes_plan();
    let outcome = ApplyOutcome { files_written: 2, total_matches: 3, not_removed: vec![] };
    assert_snapshot!(from_apply(&plan, &outcome, Some(DEFAULT_MAX_DIFF_BYTES)).to_line().unwrap());
}

#[test]
fn apply_json_already_applied() {
    let plan = already_applied_plan();
    let outcome = ApplyOutcome { files_written: 0, total_matches: 0, not_removed: vec![] };
    assert_snapshot!(from_apply(&plan, &outcome, Some(DEFAULT_MAX_DIFF_BYTES)).to_line().unwrap());
}

#[test]
fn check_json_would_change() {
    assert_snapshot!(from_check(&changes_plan()).to_line().unwrap());
}

#[test]
fn check_json_already_applied() {
    assert_snapshot!(from_check(&already_applied_plan()).to_line().unwrap());
}

#[test]
fn error_json_too_few_matches() {
    let err = crate::check_match_counts(0, Some(1), None).unwrap_err();
    assert_snapshot!(from_error(&err, 2).to_line().unwrap());
}

#[test]
fn an_error_without_matches_holds_the_near_misses_that_are_not_zero() {
    let err = crate::check_match_counts(0, Some(1), None).unwrap_err().with_near_misses(|| {
        NearMisses { ignoring_case: 2, in_ignored_files: 1, incomplete: true, ..Default::default() }
    });
    let report: serde_json::Value =
        serde_json::from_str(&from_error(&err, 2).to_line().unwrap()).unwrap();
    assert_eq!(
        report["near_misses"],
        serde_json::json!({"ignoring_case": 2, "in_ignored_files": 1, "incomplete": true})
    );
    assert_eq!(report["remedies"], serde_json::json!(["ignore_case", "no_ignore"]));
}

#[test]
fn an_error_for_too_few_matches_lists_what_was_skipped() {
    let err =
        crate::check_match_counts(0, Some(1), None).unwrap_err().with_skipped(&sample_skipped());
    let line = from_error(&err, 2).to_line().unwrap();
    let report: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(report["skipped"]["too_large"], 1, "{line}");
    assert_eq!(report["skipped"]["files"][0]["path"], "src/log.txt", "{line}");
}

fn leftover(path: &str) -> Leftover {
    Leftover { path: PathBuf::from(path), detail: "Is a directory (os error 21)".to_owned() }
}

#[test]
fn a_failed_rollback_lists_every_file_that_is_not_as_it_was() {
    let changed = Error::FileChanged { path: PathBuf::from("src/c.rs"), change: "deleted" };
    let backup = PathBuf::from("src/.a.rs.recast.bak.1");
    let not_restored = |path: &str| NotRestored {
        path: PathBuf::from(path),
        backup: backup.clone(),
        detail: "Is a directory (os error 21)".to_owned(),
    };
    let err = Error::IncompleteRollback(Box::new(IncompleteRollback {
        cause: changed,
        not_restored: vec![not_restored("src/a.rs"), not_restored("src/b.rs")],
        not_removed: vec![leftover("src/.c.rs.recast.tmp.2")],
    }));
    let report: serde_json::Value =
        serde_json::from_str(&from_error(&err, 3).to_line().unwrap()).unwrap();
    let not_restored = |path: &str| {
        serde_json::json!({
            "path": path,
            "backup": "src/.a.rs.recast.bak.1",
            "detail": "Is a directory (os error 21)",
        })
    };
    let expected = serde_json::json!({
        "kind": "error",
        "error": "incomplete_rollback",
        "message": "the apply failed: file src/c.rs was deleted after it was read, so the \
            rewrite no longer fits it; 2 file(s) could not be restored: src/a.rs (Is a directory \
            (os error 21); the original is src/.a.rs.recast.bak.1), src/b.rs (Is a directory (os \
            error 21); the original is src/.a.rs.recast.bak.1); 1 temporary file(s) could not be \
            deleted: src/.c.rs.recast.tmp.2 (Is a directory (os error 21))",
        "exit_code": 3,
        "remedies": [],
        "not_restored": [not_restored("src/a.rs"), not_restored("src/b.rs")],
        "not_removed": [{
            "path": "src/.c.rs.recast.tmp.2",
            "detail": "Is a directory (os error 21)",
        }],
    });
    assert_eq!(report, expected);
}

#[test]
fn an_apply_lists_the_backups_that_are_still_there() {
    let plan = already_applied_plan();
    let mut outcome = ApplyOutcome { files_written: 0, total_matches: 0, not_removed: vec![] };
    let report = |outcome: &ApplyOutcome| -> serde_json::Value {
        serde_json::from_str(&from_apply(&plan, outcome, Some(0)).to_line().unwrap()).unwrap()
    };
    assert_eq!(report(&outcome).get("not_removed"), None);
    outcome.not_removed.push(leftover("a"));
    assert_eq!(
        report(&outcome)["not_removed"],
        serde_json::json!([{"path": "a", "detail": "Is a directory (os error 21)"}])
    );
}

#[test]
fn error_json_too_many_matches() {
    let err = Error::TooManyMatches { found: 5, allowed: 3 };
    assert_snapshot!(from_error(&err, 2).to_line().unwrap());
}

#[test]
fn error_json_non_convergent_replacement() {
    let path = PathBuf::from("src/a.rs");
    let err = Error::NonConvergentReplacement { path, extra: 3, whole_words_help: true };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

#[test]
fn error_json_non_convergent_context() {
    let err = Error::NonConvergentContext { path: PathBuf::from("src/a.rs"), extra: 3 };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

#[test]
fn error_json_non_convergent_script() {
    let err = Error::NonConvergentScript { path: PathBuf::from("src/a.rs"), extra: 3 };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

#[test]
fn error_json_unknown_group() {
    let err = Error::UnknownGroup {
        reference: "$1_new".to_owned(),
        suggestion: Some("${1}_new".to_owned()),
    };
    assert_eq!(
        from_error(&err, 3).to_line().unwrap(),
        concat!(
            r#"{"kind":"error","error":"unknown_group","#,
            r#""message":"the replacement refers to `$1_new`, but the pattern has no such group; "#,
            r#"write `${1}_new` for a group followed by text, or `$$` for a dollar sign","#,
            r#""exit_code":3,"remedies":[]}"#
        )
    );
}

#[test]
fn error_json_too_many_files() {
    let err = Error::TooManyFiles { count: 1500, limit: 1000 };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

#[test]
fn error_json_file_too_large() {
    let err =
        Error::FileTooLarge { path: PathBuf::from("big.bin"), size: 20_000_000, limit: 10_485_760 };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

#[test]
fn error_json_syntax_regression() {
    let err =
        Error::SyntaxRegression { path: PathBuf::from("src/a.rs"), lang: "rust", new_errors: 2 };
    assert_snapshot!(from_error(&err, 3).to_line().unwrap());
}

/// Checks an error of each variant against its name in `json-schema.md`. The
/// `match` has no arm for the rest, so a variant without a row does not compile.
macro_rules! check_every_variant {
    ($($variant:pat => $name:literal, $example:expr;)*) => {
        fn name_of(err: &Error) -> &'static str {
            match err { $($variant => $name,)* }
        }
        $(
            let err: Error = $example;
            assert!(matches!(err, $variant), "{err:?} is in the wrong row");
            assert_eq!(serde_json::json!(err.error_type()), name_of(&err));
        )*
    };
}

/// The test for this once named every variant and checked a third of them.
#[test]
fn every_error_variant_has_its_published_name() {
    use Error::*;

    let path = || PathBuf::from("x");
    let text = || "x".to_owned();
    check_every_variant! {
        InPlace { .. } => "structural_parse",
            InPlace { place: text(), error: Box::new(StructuralParse) };
        TooFewMatches { .. } => "too_few_matches",
            crate::check_match_counts(0, Some(1), None).unwrap_err();
        TooManyMatches { .. } => "too_many_matches", TooManyMatches { found: 5, allowed: 3 };
        NonConvergentReplacement { .. } => "non_convergent_replacement",
            NonConvergentReplacement { path: path(), extra: 1, whole_words_help: true };
        NonConvergentContext { .. } => "non_convergent_context",
            NonConvergentContext { path: path(), extra: 1 };
        NonConvergentScript { .. } => "non_convergent_script",
            NonConvergentScript { path: path(), extra: 1 };
        PlanDigestMismatch { .. } => "plan_digest_mismatch",
            PlanDigestMismatch { expected: text(), actual: text() };
        MalformedPlanDigest { .. } => "malformed_plan_digest", MalformedPlanDigest { got: text() };
        InvalidBatch { .. } => "invalid_batch", InvalidBatch { reason: text() };
        BatchConflict(_) => "batch_conflict", BatchConflict(Box::new(crate::error::BatchConflict {
            path: path(),
            text: text(),
            first_place: text(),
            first: text(),
            second_place: text(),
            second: text(),
        }));
        InvalidRenameMap { .. } => "invalid_rename_map", InvalidRenameMap { reason: text() };
        RenameMapDiverges { .. } => "rename_map_diverges",
            RenameMapDiverges { key: text(), value: text(), rounds: 1 };
        TooManyFiles { .. } => "too_many_files", TooManyFiles { count: 2, limit: 1 };
        TooManyScanned { .. } => "too_many_scanned", TooManyScanned { count: 2, limit: 1 };
        FileTooLarge { .. } => "file_too_large", FileTooLarge { path: path(), size: 2, limit: 1 };
        OtherEncoding { .. } => "other_encoding",
            OtherEncoding { path: path(), encoding: "UTF-16 LE" };
        InvalidRegex(_) => "invalid_regex", regex::Error::Syntax(text()).into();
        PatternTooComplex { .. } => "pattern_too_complex", PatternTooComplex { path: None };
        UnknownGroup { .. } => "unknown_group",
            UnknownGroup { reference: text(), suggestion: None };
        InvalidGlob(_) => "invalid_glob", globset::Glob::new("[").unwrap_err().into();
        NoFileMatches { .. } => "no_file_matches",
            NoFileMatches { path: path(), hidden: false, ignored: false, not_language: None };
        ApplyLeftover { .. } => "apply_leftover", ApplyLeftover { path: path(), original: None };
        OutsideAllowedRoots { .. } => "outside_allowed_roots",
            OutsideAllowedRoots { path: path(), resolved: path(), allowed: vec![] };
        Walk(_) => "walk", ignore::Error::InvalidDefinition.into();
        Io { .. } => "io", Io { path: path(), source: std::io::Error::other("x") };
        FileChanged { .. } => "file_changed", FileChanged { path: path(), change: "deleted" };
        IncompleteRollback(_) => "incomplete_rollback",
            IncompleteRollback(Box::new(crate::IncompleteRollback {
                cause: StructuralParse,
                not_restored: vec![],
                not_removed: vec![],
            }));
        HardLinked { .. } => "hard_linked", HardLinked { path: path(), links: 2 };
        SyntaxRegression { .. } => "syntax_regression",
            SyntaxRegression { path: path(), lang: "rust", new_errors: 1 };
        ScriptParse(_) => "script_parse", ScriptParse(text());
        ScriptRuntime(_) => "script_runtime", ScriptRuntime(text());
        UnknownLanguage(_) => "unknown_language", UnknownLanguage(text());
        StructuralQuery(_) => "structural_query", StructuralQuery(text());
        StructuralTemplate(_) => "structural_template", StructuralTemplate(text());
        StructuralParse => "structural_parse", StructuralParse;
        Locked { .. } => "locked", Locked { path: path(), root: path() };
        InvalidThreads => "invalid_threads", InvalidThreads;
        ThreadPool(_) => "thread_pool", ThreadPool(text());
    }
}

fn sample_search_plan() -> crate::search::SearchPlan {
    use crate::search::{SearchFile, SearchMatch, SearchPlan};
    use std::path::PathBuf;

    SearchPlan {
        files: vec![SearchFile {
            path: PathBuf::from("src/auth.rs"),
            matches: vec![
                SearchMatch {
                    line: 84,
                    column: 5,
                    snippet: "struct TokenExpiry".to_owned(),
                    capture: None,
                },
                SearchMatch {
                    line: 102,
                    column: 9,
                    snippet: "impl TokenExpiry {".to_owned(),
                    capture: Some("definition".to_owned()),
                },
            ],
        }],
        total_matches: 2,
        files_scanned: 10,
        skipped: SkippedFiles::default(),
    }
}

#[cfg(feature = "serde")]
#[test]
fn search_json_shape() {
    assert_snapshot!(from_search(&sample_search_plan()).to_line().unwrap());
}

#[cfg(feature = "serde")]
#[test]
fn search_json_empty() {
    use crate::search::SearchPlan;

    let skipped = SkippedFiles::default();
    let plan = SearchPlan { files: vec![], total_matches: 0, files_scanned: 5, skipped };
    assert_snapshot!(from_search(&plan).to_line().unwrap());
}

#[cfg(feature = "serde")]
#[test]
fn search_json_no_capture_field_when_none() {
    use crate::search::{SearchFile, SearchMatch, SearchPlan};
    use std::path::PathBuf;

    let plan = SearchPlan {
        files: vec![SearchFile {
            path: PathBuf::from("a.txt"),
            matches: vec![SearchMatch {
                line: 1,
                column: 1,
                snippet: "foo".to_owned(),
                capture: None,
            }],
        }],
        total_matches: 1,
        files_scanned: 1,
        skipped: SkippedFiles::default(),
    };
    let json = from_search(&plan).to_line().unwrap();
    assert!(!json.contains("capture"), "capture field should be absent when None: {json}");
}
