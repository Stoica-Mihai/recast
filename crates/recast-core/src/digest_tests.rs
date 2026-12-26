#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use super::*;

#[test]
fn a_digest_round_trips_through_hex() {
    let d = DigestBuilder::new().finish();
    assert_eq!(PlanDigest::parse_hex(&d.to_hex()), Some(d));
}

#[test]
fn hex_is_64_characters_and_short_is_8() {
    let d = DigestBuilder::new().finish();
    assert_eq!(d.to_hex().len(), 64);
    assert_eq!(d.short().len(), 8);
    assert!(d.to_hex().starts_with(&d.short()));
}

/// An abbreviation is for reading. Accepting one as the approval token
/// would make it cheap to find a second plan that "matches".
#[test]
fn a_prefix_is_not_accepted_as_a_digest() {
    let d = DigestBuilder::new().finish();
    assert_eq!(PlanDigest::parse_hex(&d.short()), None);
    assert_eq!(PlanDigest::parse_hex(&d.to_hex()[..63]), None);
    assert_eq!(PlanDigest::parse_hex(""), None);
    assert_eq!(PlanDigest::parse_hex(&"z".repeat(64)), None);
}

#[test]
fn whitespace_around_a_digest_is_tolerated() {
    let d = DigestBuilder::new().finish();
    assert_eq!(PlanDigest::parse_hex(&format!("  {}\n", d.to_hex())), Some(d));
}

/// Without length prefixes, ("ab","c") and ("a","bc") would hash alike,
/// so a pattern/replacement pair could be shifted without changing the
/// approval.
#[test]
fn field_boundaries_cannot_be_shifted() {
    let mut a = DigestBuilder::new();
    a.str_field("x", "ab");
    a.str_field("y", "c");

    let mut b = DigestBuilder::new();
    b.str_field("x", "a");
    b.str_field("y", "bc");

    assert_ne!(a.finish(), b.finish());
}

#[test]
fn the_tag_is_part_of_the_digest() {
    let mut a = DigestBuilder::new();
    a.str_field("pattern", "foo");
    let mut b = DigestBuilder::new();
    b.str_field("replacement", "foo");
    assert_ne!(a.finish(), b.finish());
}

#[test]
fn the_same_inputs_give_the_same_digest() {
    let build = || {
        let mut d = DigestBuilder::new();
        d.str_field("pattern", "Outcome");
        d.bool_field("word", true);
        d.opt_usize_field("at_least", Some(1));
        d.field("content", &content_hash(b"let a = Outcome;"));
        d.finish()
    };
    assert_eq!(build(), build());
}

/// Scope is part of the approval, not just the file list it happens to
/// enumerate today. Naming a directory and naming its contents give the
/// same candidates but are different invocations.
#[test]
fn naming_a_directory_and_naming_its_files_are_different_approvals() {
    use crate::{PlanOptions, plan_rewrite};
    use std::fs;

    let dir = tempfile::TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    let a = dir.path().join("a.txt");
    let b = dir.path().join("b.txt");
    fs::write(&a, "Widget\n").unwrap();
    fs::write(&b, "Widget\n").unwrap();

    let opts = PlanOptions::default();
    let by_dir = plan_rewrite("Widget", "Gadget", &[dir.path()], &opts).unwrap();
    let by_files = plan_rewrite("Widget", "Gadget", &[a, b], &opts).unwrap();

    assert_eq!(by_dir.total_matches, by_files.total_matches, "same candidates expected");
    assert_ne!(by_dir.digest, by_files.digest, "different roots must not share an approval");
}

/// A non-UTF-8 candidate is never rewritten, but it is scanned, so it
/// belongs to the approval. Hashing the decoded string instead of the
/// bytes used to leave it out entirely.
#[test]
fn a_skipped_candidate_contributes_its_real_content() {
    use crate::{PlanOptions, plan_rewrite};
    use std::fs;

    let dir = tempfile::TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::write(dir.path().join("a.txt"), "Widget\n").unwrap();
    let blob = dir.path().join("blob.bin");

    // The first is binary, the second is Latin-1.
    for start in [&b"\xff\0"[..], b"\xe9"] {
        let plan_with = |end: &[u8]| {
            fs::write(&blob, [start, end].concat()).unwrap();
            plan_rewrite("Widget", "Gadget", &[dir.path()], &PlanOptions::default()).unwrap()
        };
        let (before, after) = (plan_with(b"one"), plan_with(b"two"));
        assert_eq!(before.total_matches, after.total_matches, "the text file is unchanged");
        assert_ne!(before.digest, after.digest, "editing {start:x?} must invalidate");
    }
}

#[test]
fn differing_content_gives_a_different_digest() {
    let of = |body: &[u8]| {
        let mut d = DigestBuilder::new();
        d.field("content", &content_hash(body));
        d.finish()
    };
    assert_ne!(of(b"let a = Outcome;"), of(b"let a = Outcome; "));
}
