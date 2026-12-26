#![expect(clippy::unwrap_used, reason = "a failed unwrap fails the test")]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use tempfile::TempDir;

use super::*;
use crate::plan::{Plan, PlanOptions, plan_batch};

fn rule(paths: &[&str], pairs: &[(&str, &str)]) -> BatchRule {
    BatchRule {
        paths: paths.iter().map(PathBuf::from).collect(),
        map: RenameMap::new(
            pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
        )
        .unwrap(),
    }
}

/// Rewrite `before` as a file that every rule of `batch` covers.
fn rewrite(batch: &Batch, before: &str) -> Result<RewriteOutcome> {
    let rules: Vec<usize> = (0..batch.rules().len()).collect();
    batch.rewrite_file(Path::new("src/a.rs"), &rules, before, &batch.counts())
}

/// A folder with `files`, each holding `Outcome`.
fn tree(files: &[&str]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for name in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "Outcome\n").unwrap();
    }
    dir
}

/// Plan a batch that renames `Outcome` to a different name in each scope.
fn plan_scopes(dir: &TempDir, scopes: &[(&str, &str)], opts: &PlanOptions) -> Result<Plan> {
    let rules = scopes
        .iter()
        .map(|(scope, name)| {
            rule(&[dir.path().join(scope).to_str().unwrap()], &[("Outcome", name)])
        })
        .collect();
    plan_batch(&Batch::new(rules).unwrap(), opts)
}

/// The changed files, relative to `dir`, with their new text.
fn changes(dir: &TempDir, plan: &Plan) -> Vec<(String, String)> {
    plan.changes
        .iter()
        .map(|c| {
            let path = c.path.strip_prefix(dir.path()).unwrap();
            (path.to_str().unwrap().to_owned(), c.after.trim_end().to_owned())
        })
        .collect()
}

fn pair(path: &str, after: &str) -> (String, String) {
    (path.to_owned(), after.to_owned())
}

/// The case `--rename` cannot express: one identifier, a different
/// replacement per scope.
#[test]
fn the_same_name_renames_differently_in_disjoint_scopes() {
    let dir = tree(&["glob.rs", "editor/a.rs", "editor/deep/b.rs", "other.rs"]);
    let scopes = [("glob.rs", "GlobOutcome"), ("editor", "ReadOutcome")];
    let plan = plan_scopes(&dir, &scopes, &PlanOptions::default()).unwrap();
    assert_eq!(
        changes(&dir, &plan),
        [
            pair("editor/a.rs", "ReadOutcome"),
            pair("editor/deep/b.rs", "ReadOutcome"),
            pair("glob.rs", "GlobOutcome"),
        ]
    );
    assert_eq!(plan.files_scanned, 3, "a file outside every scope was scanned");
}

/// A scope is a path, not a string prefix.
#[test]
fn a_scope_does_not_cover_a_sibling_whose_name_starts_the_same() {
    let dir = tree(&["src/a.rs", "src2/a.rs"]);
    let plan = plan_scopes(&dir, &[("src", "New")], &PlanOptions::default()).unwrap();
    assert_eq!(changes(&dir, &plan), [pair("src/a.rs", "New")]);
}

#[test]
fn a_rule_covers_a_file_it_reaches_through_a_link_in_its_scope() {
    let dir = tree(&["elsewhere/a.rs", "src/b.rs"]);
    symlink(dir.path().join("elsewhere"), dir.path().join("src/linked")).unwrap();
    let mut opts = PlanOptions::default();
    opts.walk_options.follow_symlinks = true;

    let plan = plan_scopes(&dir, &[("src", "New")], &opts).unwrap();
    assert_eq!(changes(&dir, &plan), [pair("src/b.rs", "New"), pair("src/linked/a.rs", "New")]);

    let err = plan_scopes(&dir, &[("src", "New"), ("elsewhere", "Other")], &opts).unwrap_err();
    assert!(matches!(err, Error::BatchConflict(_)), "{err:?}");
}

/// A rule does what a lone rename over its paths would, so a file its own
/// walk skips is not its business even when another rule names it.
#[test]
fn a_rule_does_not_cover_an_ignored_file_that_another_rule_names() {
    let dir = tree(&["src/a.rs", "src/generated.rs"]);
    fs::write(dir.path().join(".gitignore"), "generated.rs\n").unwrap();
    let scopes = [("src", "New"), ("src/generated.rs", "Other")];
    let plan = plan_scopes(&dir, &scopes, &PlanOptions::default()).unwrap();
    assert_eq!(changes(&dir, &plan), [pair("src/a.rs", "New"), pair("src/generated.rs", "Other")]);
}

/// Disjoint edits from different rules in one file merge, in position
/// order, regardless of the order the rules were declared in.
#[test]
fn disjoint_edits_in_one_file_merge_deterministically() {
    let forward =
        Batch::new(vec![rule(&["src"], &[("Alpha", "A")]), rule(&["src"], &[("Beta", "B")])])
            .unwrap();
    let reversed =
        Batch::new(vec![rule(&["src"], &[("Beta", "B")]), rule(&["src"], &[("Alpha", "A")])])
            .unwrap();

    let body = "Alpha then Beta then Alpha\n";
    let a = rewrite(&forward, body).unwrap();
    let b = rewrite(&reversed, body).unwrap();
    assert_eq!(a.after, "A then B then A\n");
    assert_eq!(a.after, b.after, "rule order changed the result");
    assert_eq!(a.matches, 3);
}

/// Two scopes claiming the same site with different replacements is the
/// error the batch exists to catch, not something to resolve by order.
#[test]
fn overlapping_scopes_that_disagree_are_a_conflict() {
    let dir = tree(&["src/editor.rs"]);
    let scopes = [("src", "GlobOutcome"), ("src/editor.rs", "ReadOutcome")];
    let message = plan_scopes(&dir, &scopes, &PlanOptions::default()).unwrap_err().to_string();
    assert!(
        message.contains(
            "`Outcome` would become `GlobOutcome` under rule 1 and `ReadOutcome` under rule 2"
        ),
        "{message}"
    );
}

/// Asking for the same rename twice is redundant, not contradictory.
#[test]
fn overlapping_scopes_that_agree_are_deduplicated() {
    let dir = tree(&["src/editor.rs"]);
    let scopes = [("src", "ReadOutcome"), ("src/editor.rs", "ReadOutcome")];
    let plan = plan_scopes(&dir, &scopes, &PlanOptions::default()).unwrap();
    assert_eq!(changes(&dir, &plan), [pair("src/editor.rs", "ReadOutcome")]);
    assert_eq!(plan.total_matches, 1, "the same edit was counted twice");
}

#[test]
fn claims_that_partly_overlap_name_both_rules_and_what_each_would_write() {
    for (first, second, claim) in [
        (("a-b", "X"), ("b-c", "Y"), "`a-b-c` would become `X-c` under rule 1 and `a-Y` under"),
        (("a-b-c", "X"), ("b", "Y"), "`a-b-c` would become `X` under rule 1 and `a-Y-c` under"),
        (("a", "X"), ("a-b-c", "Y"), "`a-b-c` would become `X-b-c` under rule 1 and `Y` under"),
    ] {
        let batch = Batch::new(vec![rule(&["src"], &[first]), rule(&["src"], &[second])]).unwrap();
        let message = rewrite(&batch, "see a-b-c here\n").unwrap_err().to_string();
        assert!(message.contains(&format!("{claim} rule 2")), "{message}");
    }
}

#[test]
fn claims_that_only_touch_are_both_made() {
    let batch =
        Batch::new(vec![rule(&["src"], &[("a-", "X")]), rule(&["src"], &[("-b", "Y")])]).unwrap();
    assert_eq!(rewrite(&batch, "a--b\n").unwrap().after, "XY\n");
}

/// Chains and swaps inside a single rule keep working exactly as
/// `--rename` does — one pass, no collapse.
#[test]
fn a_chain_inside_one_rule_still_behaves_as_a_single_pass() {
    let batch = Batch::new(vec![rule(&["src"], &[("Foo", "Bar"), ("Bar", "Baz")])]).unwrap();
    assert_eq!(rewrite(&batch, "use Foo;\nuse Bar;\n").unwrap().after, "use Bar;\nuse Baz;\n");
}

#[test]
fn a_swap_inside_one_rule_still_exchanges_both_names() {
    let batch = Batch::new(vec![rule(&["src"], &[("Foo", "Bar"), ("Bar", "Foo")])]).unwrap();
    assert_eq!(rewrite(&batch, "Foo Bar Foo\n").unwrap().after, "Bar Foo Bar\n");
}

/// Every rule's map goes through the same validation a lone `--rename`
/// gets, so a batch cannot smuggle in a self-feeding map.
#[test]
fn a_rule_whose_map_diverges_is_refused_when_the_map_is_built() {
    let err = RenameMap::new(vec![("Foo".to_owned(), "Foo Bar".to_owned())]).unwrap_err();
    assert!(matches!(err, Error::RenameMapDiverges { .. }), "{err:?}");
}

#[test]
fn an_empty_batch_is_refused() {
    let err = Batch::new(vec![]).unwrap_err();
    assert!(matches!(err, Error::InvalidBatch { .. }), "{err:?}");
}

#[test]
fn a_rule_without_paths_is_refused() {
    let err = Batch::new(vec![BatchRule {
        paths: vec![],
        map: RenameMap::new(vec![("A".to_owned(), "B".to_owned())]).unwrap(),
    }])
    .unwrap_err();
    assert!(matches!(err, Error::InvalidBatch { .. }), "{err:?}");
}

/// Rules read the original snapshot, never another rule's output — so
/// `A->B` in one scope and `B->C` in the same scope cannot chain across
/// rules the way two invocations would.
#[test]
fn rules_see_the_original_snapshot_not_each_others_output() {
    let batch = Batch::new(vec![
        rule(&["src"], &[("Alpha", "Beta")]),
        rule(&["src"], &[("Gamma", "Delta")]),
    ])
    .unwrap();
    assert_eq!(rewrite(&batch, "Alpha Gamma\n").unwrap().after, "Beta Delta\n");
}
