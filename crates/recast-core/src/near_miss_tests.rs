#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use super::*;

fn patterns(pattern: &str, opts: PatternOptions) -> NearPatterns {
    NearPatterns::of_pattern(pattern, &opts)
}

#[test]
fn each_option_is_counted_without_the_other() {
    let word = PatternOptions { word: true, ..PatternOptions::default() };
    // `FOObar` needs both changes, so neither count holds it.
    let found = patterns("foo", word.clone()).count_in("Foo foobar FOObar");
    assert_eq!(found, NearMisses { ignoring_case: 1, without_word: 1, ..NearMisses::default() });

    let both = PatternOptions { ignore_case: true, ..word };
    let found = patterns("foo", both).count_in("Foo foobar FOObar");
    assert_eq!(found, NearMisses { without_word: 2, unchanged: 1, ..NearMisses::default() });
}

#[test]
fn a_literal_pattern_stays_literal_when_it_is_varied() {
    let literal = PatternOptions { literal: true, word: true, ..PatternOptions::default() };
    let found = patterns("a.b", literal).count_in("A.B axb xa.b");
    assert_eq!(found, NearMisses { ignoring_case: 1, without_word: 1, ..NearMisses::default() });
}

#[test]
fn line_ends_are_blamed_only_when_they_are_the_reason() {
    let end = || patterns("end$", PatternOptions::default());
    let count = |text: &str| end().count_in(text).with_lf_line_ends;
    assert_eq!(count("end\r\nend\r\n"), 2);
    assert_eq!(count("end \r\n"), 0);
    // A match that is there anyway is not one more.
    assert_eq!(count("end\nend\r\n"), 1);
    assert_eq!(count("end\r"), 0);
}

#[test]
fn a_rename_is_counted_in_any_case_and_inside_words() {
    let map = RenameMap::new(vec![
        ("foo".to_owned(), "x".to_owned()),
        ("a.b".to_owned(), "y".to_owned()),
    ])
    .unwrap();
    let found = NearPatterns::of_rename(&map).count_in("Foo food A.b axb xa.b");
    let expected =
        NearMisses { ignoring_case: 2, without_word: 2, is_rename: true, ..NearMisses::default() };
    assert_eq!(found, expected);
}

#[test]
fn an_empty_result_stays_empty_for_a_rename() {
    assert!(NearMisses::default().is_empty());
    assert!(NearMisses { is_rename: true, ..NearMisses::default() }.is_empty());
    assert!(!NearMisses { incomplete: true, ..NearMisses::default() }.is_empty());
}

#[test]
fn a_sum_holds_every_count() {
    let one = NearMisses {
        unchanged: 1,
        with_lf_line_ends: 2,
        ignoring_case: 3,
        without_word: 4,
        in_hidden_files: 5,
        in_ignored_files: 6,
        in_hidden_and_ignored_files: 7,
        files_of_other_types: 8,
        incomplete: true,
        is_rename: true,
        language: "rust",
    };
    let mut sum = NearMisses::default();
    sum += one.clone();
    assert_eq!(sum, one);
    sum += one;
    let doubled = NearMisses {
        unchanged: 2,
        with_lf_line_ends: 4,
        ignoring_case: 6,
        without_word: 8,
        in_hidden_files: 10,
        in_ignored_files: 12,
        in_hidden_and_ignored_files: 14,
        files_of_other_types: 16,
        incomplete: true,
        is_rename: true,
        language: "rust",
    };
    assert_eq!(sum, doubled);
}
