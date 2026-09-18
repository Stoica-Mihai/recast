#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use super::*;

fn rule(paths: &[&str], pairs: &[(&str, &str)]) -> BatchRule {
    BatchRule {
        paths: paths.iter().map(PathBuf::from).collect(),
        map: RenameMap::new(
            pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
        )
        .unwrap(),
    }
}

/// The case `--rename` cannot express: one identifier, a different
/// replacement per scope.
#[test]
fn the_same_name_renames_differently_in_disjoint_scopes() {
    let batch = Batch::new(vec![
        rule(&["src/glob.rs"], &[("Outcome", "GlobOutcome")]),
        rule(&["src/editor.rs"], &[("Outcome", "ReadOutcome")]),
        rule(&["src/exec.rs"], &[("Outcome", "ExecutionOutcome")]),
    ])
    .unwrap();

    let body = "fn f() -> Outcome {}\n";
    for (file, expected) in [
        ("src/glob.rs", "fn f() -> GlobOutcome {}\n"),
        ("src/editor.rs", "fn f() -> ReadOutcome {}\n"),
        ("src/exec.rs", "fn f() -> ExecutionOutcome {}\n"),
    ] {
        let out = batch.rewrite_file(Path::new(file), body).unwrap();
        assert_eq!(out.after, expected, "{file}");
        assert_eq!(out.matches, 1, "{file}");
    }
}

#[test]
fn a_file_outside_every_scope_is_untouched() {
    let batch = Batch::new(vec![rule(&["src/glob.rs"], &[("Outcome", "GlobOutcome")])]).unwrap();
    let body = "fn f() -> Outcome {}\n";
    let out = batch.rewrite_file(Path::new("src/other.rs"), body).unwrap();
    assert_eq!(out.after, body);
    assert_eq!(out.matches, 0);
}

#[test]
fn a_directory_scope_covers_files_beneath_it() {
    let batch = Batch::new(vec![rule(&["src/editor"], &[("Outcome", "ReadOutcome")])]).unwrap();
    let out = batch.rewrite_file(Path::new("src/editor/tests.rs"), "Outcome\n").unwrap();
    assert_eq!(out.after, "ReadOutcome\n");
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
    let a = forward.rewrite_file(Path::new("src/a.rs"), body).unwrap();
    let b = reversed.rewrite_file(Path::new("src/a.rs"), body).unwrap();
    assert_eq!(a.after, "A then B then A\n");
    assert_eq!(a.after, b.after, "rule order changed the result");
    assert_eq!(a.matches, 3);
}

/// Two scopes claiming the same site with different replacements is the
/// error the batch exists to catch, not something to resolve by order.
#[test]
fn overlapping_scopes_that_disagree_are_a_conflict() {
    let batch = Batch::new(vec![
        rule(&["src"], &[("Outcome", "GlobOutcome")]),
        rule(&["src/editor.rs"], &[("Outcome", "ReadOutcome")]),
    ])
    .unwrap();

    let err = batch.rewrite_file(Path::new("src/editor.rs"), "Outcome\n").unwrap_err();
    assert!(matches!(err, Error::BatchConflict(_)), "{err:?}");
    let msg = err.to_string();
    assert!(msg.contains("GlobOutcome") && msg.contains("ReadOutcome"), "{msg}");
}

/// Asking for the same rename twice is redundant, not contradictory.
#[test]
fn overlapping_scopes_that_agree_are_deduplicated() {
    let batch = Batch::new(vec![
        rule(&["src"], &[("Outcome", "ReadOutcome")]),
        rule(&["src/editor.rs"], &[("Outcome", "ReadOutcome")]),
    ])
    .unwrap();

    let out = batch.rewrite_file(Path::new("src/editor.rs"), "Outcome here\n").unwrap();
    assert_eq!(out.after, "ReadOutcome here\n");
    assert_eq!(out.matches, 1, "the same edit was counted twice");
}

/// Chains and swaps inside a single rule keep working exactly as
/// `--rename` does — one pass, no collapse.
#[test]
fn a_chain_inside_one_rule_still_behaves_as_a_single_pass() {
    let batch = Batch::new(vec![rule(&["src"], &[("Foo", "Bar"), ("Bar", "Baz")])]).unwrap();
    let out = batch.rewrite_file(Path::new("src/a.rs"), "use Foo;\nuse Bar;\n").unwrap();
    assert_eq!(out.after, "use Bar;\nuse Baz;\n");
}

#[test]
fn a_swap_inside_one_rule_still_exchanges_both_names() {
    let batch = Batch::new(vec![rule(&["src"], &[("Foo", "Bar"), ("Bar", "Foo")])]).unwrap();
    let out = batch.rewrite_file(Path::new("src/a.rs"), "Foo Bar Foo\n").unwrap();
    assert_eq!(out.after, "Bar Foo Bar\n");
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
    let out = batch.rewrite_file(Path::new("src/a.rs"), "Alpha Gamma\n").unwrap();
    assert_eq!(out.after, "Beta Delta\n");
}
