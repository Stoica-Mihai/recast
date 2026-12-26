#![allow(clippy::unwrap_used)]

use super::*;

/// The work per match is one step per reference, so text without references
/// costs one copy however long it is.
#[test]
fn a_match_costs_one_step_per_reference_and_none_for_plain_text() {
    let regex = Regex::new(r"(\w)_old").unwrap();
    let long = "price $$ - ".repeat(1000);
    for (source, steps) in
        [("", 0), (long.as_str(), 0), ("$1", 1), ("$0 and ${1}_new", 2), ("${1}$1$0", 3)]
    {
        assert_eq!(Replacement::parse(source, &regex).unwrap().references.len(), steps);
    }
    assert_eq!(Replacement::literal("$1 $1 $1").references.len(), 0);
}

#[test]
fn the_text_holds_what_every_match_gets() {
    let regex = Regex::new(r"(?P<name>\w)_old").unwrap();
    let parsed = Replacement::parse("a$name$$1${1}b$", &regex).unwrap();
    assert_eq!(parsed.text(), "a$1b$");
    assert_eq!(parsed.source(), "a$name$$1${1}b$");
    assert_eq!(Replacement::literal("a$name$$").text(), "a$name$$");
}
