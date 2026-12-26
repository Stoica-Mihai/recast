#![expect(clippy::unwrap_used, reason = "a failed unwrap fails the test")]

use super::*;

fn compile(source: &str) -> Result<Matcher> {
    Matcher::compile(source, &PatternOptions::default())
}

#[test]
fn only_a_pattern_with_lookaround_leaves_the_regex_crate() {
    for source in ["foo", r"(?i)(?<name>\w+)\b{end-half}", r"\(\?=x\)", "[(?=x)]", ""] {
        assert!(matches!(compile(source), Ok(Matcher::Plain(_))), "{source}");
    }
    for source in ["a(?=b)", "a(?!b)", "(?<=a)b", "(?<!a)b"] {
        assert!(matches!(compile(source), Ok(Matcher::LookAround(_))), "{source}");
    }
}

/// With `\K` a match can start inside the one before it.
#[test]
fn a_pattern_that_moves_the_start_of_its_match_is_refused_also_with_lookaround() {
    for source in [r"(?<=\Ka)b|a", r"(?=c)\\\K"] {
        let error = compile(source).unwrap_err().to_string();
        assert_eq!(error, r"invalid regex: `\K` is not supported", "{source}");
    }
    assert_eq!(compile(r"\\K(?=c)").unwrap().count(r"a\Kc").unwrap(), 1);
}

#[test]
fn what_else_the_regex_crate_refuses_stays_refused() {
    for source in [r"(a)\1", "a(?#x)", "a(", "(?=a", "a{1000}{1000}{1000}"] {
        assert!(matches!(compile(source), Err(Error::InvalidRegex(_))), "{source}");
    }
}

/// Three letters fit in the limit and thirty do not.
#[test]
fn a_search_that_passes_the_step_limit_is_an_error_and_never_no_match() {
    let opts = PatternOptions::default();
    let matcher = Matcher::compile_with_limit("(?<!q)a+(?=b)", &opts, 100).unwrap();
    assert_eq!(matcher.count("aaa").unwrap(), 0);
    assert!(!matcher.is_match("aaa").unwrap());

    let text = "a".repeat(30);
    let limit = |result: Result<()>| matches!(result, Err(Error::PatternTooComplex { path: None }));
    assert!(limit(matcher.count(&text).map(drop)));
    assert!(limit(matcher.is_match(&text).map(drop)));
    assert!(limit(matcher.replace_all(&text, |_, _| Ok(())).map(drop)));
}
