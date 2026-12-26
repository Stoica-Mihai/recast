#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use super::*;

#[test]
fn literal_mode_escapes_metacharacters() {
    let p = CompiledPattern::compile(
        "a.b",
        "X",
        &PatternOptions { literal: true, ..Default::default() },
    )
    .unwrap();
    assert!(p.matcher().is_match("a.b").unwrap());
    assert!(!p.matcher().is_match("aXb").unwrap());
}

#[test]
fn convergent_rewrite_is_detected() {
    let p = CompiledPattern::compile("Old", "New", &PatternOptions::default()).unwrap();
    assert!(p.is_convergent());
}

#[test]
fn non_convergent_rewrite_is_detected() {
    let p = CompiledPattern::compile("a", "aa", &PatternOptions::default()).unwrap();
    assert!(!p.is_convergent());
}

#[test]
fn replacement_containing_the_pattern_is_statically_non_convergent() {
    let p = CompiledPattern::compile(
        "Outcome",
        "ReadOutcome",
        &PatternOptions { literal: true, ..Default::default() },
    )
    .unwrap();
    assert!(!p.is_convergent());
}

#[test]
fn context_driven_regrowth_is_invisible_to_the_static_probe() {
    let p = CompiledPattern::compile("ab", "a", &PatternOptions::default()).unwrap();
    assert!(p.is_convergent());
}

#[test]
fn capture_group_in_replacement_does_not_break_convergence_probe() {
    let p = CompiledPattern::compile(r"foo(\d+)", "bar$1", &PatternOptions::default()).unwrap();
    assert!(p.is_convergent());
}

fn unknown_group(pattern: &str, replacement: &str) -> (String, Option<String>) {
    match CompiledPattern::compile(pattern, replacement, &PatternOptions::default()) {
        Err(crate::Error::UnknownGroup { reference, suggestion }) => (reference, suggestion),
        other => panic!("`{replacement}` was not refused as an unknown group: {other:?}"),
    }
}

#[test]
fn a_reference_to_a_group_the_pattern_does_not_have_is_refused() {
    for (replacement, reference) in [
        ("$1_new", "$1_new"),
        ("$1mod", "$1mod"),
        ("$name", "$name"),
        ("$9", "$9"),
        ("$2", "$2"),
        ("a ${2} b", "${2}"),
        ("${panel.id}-icon", "${panel.id}"),
        ("${}", "${}"),
        ("$1 then $x and $y", "$x"),
        ("$$$2", "$2"),
        ("$99999999999999999999999", "$99999999999999999999999"),
    ] {
        assert_eq!(unknown_group(r"(\w+)_old", replacement).0, reference);
    }
}

#[test]
fn the_refusal_suggests_braces_where_a_group_runs_into_text() {
    for (pattern, replacement, suggestion) in [
        (r"(\w+)_old", "$1_new", Some("${1}_new")),
        (r"(\w+)_old", "$1mod", Some("${1}mod")),
        (r"(\w+)_old", "$0x", Some("${0}x")),
        (r"(?P<name>\w+)_old", "$name_new", Some("${name}_new")),
        (r"(?P<a>\w)(?P<ab>\w)", "$abc", Some("${ab}c")),
        (r"(\w+)_old", "$9_new", None),
        (r"(\w+)_old", "$10", None),
        (r"(\w+)_old", "$name", None),
        (r"(\w+)_old", "${\u{e9}}", None),
    ] {
        assert_eq!(unknown_group(pattern, replacement).1.as_deref(), suggestion, "{replacement}");
    }
}

#[test]
fn a_group_the_pattern_has_is_accepted() {
    for (pattern, replacement) in [
        (r"(\w+)_old", "$0 $1 ${1}_new"),
        (r"(\w)(\w)", "$2"),
        (r"(?P<name>\w+)_old", "$name ${name}_new $1"),
        (r"(a)|(b)", "$2"),
        (r"\w+", "$$1 $$$$ $ $- ${1 $\u{e9} $"),
    ] {
        let compiled = CompiledPattern::compile(pattern, replacement, &PatternOptions::default());
        assert!(compiled.is_ok(), "`{replacement}`: {compiled:?}");
    }
}

#[test]
fn a_literal_replacement_is_never_checked_for_groups() {
    let literal = PatternOptions { literal: true, ..Default::default() };
    assert!(CompiledPattern::compile("cost", "$1_new ${name}", &literal).is_ok());
}

#[test]
fn a_named_reference_does_not_count_as_text_in_the_convergence_probe() {
    let opts = PatternOptions::default();
    let p = CompiledPattern::compile(r"(?P<foo>\d)|foo", "$foo", &opts).unwrap();
    assert!(p.is_convergent());

    let p = CompiledPattern::compile(r"(?P<foo>\d)|foo", "${foo}foo", &opts).unwrap();
    assert!(!p.is_convergent());
}

#[test]
fn an_escaped_dollar_counts_as_a_dollar_in_the_convergence_probe() {
    let p = CompiledPattern::compile(r"\$1", "$$1", &PatternOptions::default()).unwrap();
    assert!(!p.is_convergent());
}

fn word_opts() -> PatternOptions {
    PatternOptions { word: true, ..Default::default() }
}

#[test]
fn word_option_does_not_match_inside_a_longer_word() {
    let p = CompiledPattern::compile("foo", "X", &word_opts()).unwrap();
    assert!(!p.matcher().is_match("foobar").unwrap());
    assert!(!p.matcher().is_match("barfoo").unwrap());
    assert!(p.matcher().is_match("foo bar").unwrap());
}

#[test]
fn word_option_uses_half_boundaries_not_plain_word_boundaries() {
    let haystack = "x -foo- y";
    let plain_b =
        CompiledPattern::compile(r"\b(?:-foo-)\b", "X", &PatternOptions::default()).unwrap();
    assert!(!plain_b.matcher().is_match(haystack).unwrap());

    let half = CompiledPattern::compile("-foo-", "X", &word_opts()).unwrap();
    assert!(half.matcher().is_match(haystack).unwrap());
}

#[test]
fn word_option_groups_alternation() {
    let p = CompiledPattern::compile("foo|bar", "X", &word_opts()).unwrap();
    assert!(p.matcher().is_match("a bar b").unwrap());
    assert!(!p.matcher().is_match("xbarx").unwrap());
}

#[test]
fn word_option_applies_after_literal_escaping() {
    let p = CompiledPattern::compile(
        "a.b",
        "X",
        &PatternOptions { literal: true, word: true, ..Default::default() },
    )
    .unwrap();
    assert!(p.matcher().is_match("a.b").unwrap());
    assert!(!p.matcher().is_match("axb").unwrap());
    assert!(!p.matcher().is_match("za.bz").unwrap());
}

#[test]
fn word_option_makes_a_prefix_rename_convergent() {
    let plain = CompiledPattern::compile(
        "Outcome",
        "ReadOutcome",
        &PatternOptions { literal: true, ..Default::default() },
    )
    .unwrap();
    assert!(!plain.is_convergent());

    let worded = CompiledPattern::compile(
        "Outcome",
        "ReadOutcome",
        &PatternOptions { literal: true, word: true, ..Default::default() },
    )
    .unwrap();
    assert!(worded.is_convergent());
}

#[test]
fn word_option_preserves_capture_group_numbering() {
    let p = CompiledPattern::compile(r"(\w+)_old", "${1}_new", &word_opts()).unwrap();
    let outcome = crate::rewrite_text(&p, "call foo_old here").unwrap();
    assert_eq!(outcome.after, "call foo_new here");
}

#[test]
fn dot_matches_newline_by_default() {
    let p = CompiledPattern::compile("a.b", "X", &PatternOptions::default()).unwrap();
    assert!(p.matcher().is_match("a\nb").unwrap());
}

#[test]
fn convergence_probe_preserves_non_ascii_replacement() {
    // Regression: the probe walked bytes and pushed each as
    // `char`, which corrupted multibyte UTF-8. The probe `foo` -> `bar\u{e9}`
    // must yield a `bar\u{e9}` string that the regex `foo` cannot re-match,
    // i.e. the rewrite is convergent.
    let p = CompiledPattern::compile("foo", "bar\u{e9}", &PatternOptions::default()).unwrap();
    assert!(p.is_convergent());
}

#[test]
fn single_line_flag_disables_dotall() {
    let p = CompiledPattern::compile(
        "a.b",
        "X",
        &PatternOptions { single_line: true, ..Default::default() },
    )
    .unwrap();
    assert!(!p.matcher().is_match("a\nb").unwrap());
}
