#![allow(clippy::unwrap_used)]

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

#[test]
fn differing_content_gives_a_different_digest() {
    let of = |body: &[u8]| {
        let mut d = DigestBuilder::new();
        d.field("content", &content_hash(body));
        d.finish()
    };
    assert_ne!(of(b"let a = Outcome;"), of(b"let a = Outcome; "));
}

#[test]
fn a_skipped_candidate_is_distinguishable_from_an_empty_one() {
    let mut skipped = DigestBuilder::new();
    skipped.field("content", &SKIPPED_MARKER);
    let mut empty = DigestBuilder::new();
    empty.field("content", &content_hash(b""));
    assert_ne!(skipped.finish(), empty.finish());
}
