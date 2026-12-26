#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::path::Path;

use insta::assert_snapshot;

use super::*;
use crate::pattern::{CompiledPattern, PatternOptions};

#[test]
fn label_strips_leading_curdir() {
    assert_eq!(label_for_path(Path::new("./src/a.rs")), "src/a.rs");
}

#[test]
fn label_keeps_absolute_paths() {
    assert_eq!(label_for_path(Path::new("/tmp/x.rs")), "/tmp/x.rs");
}

#[test]
fn label_keeps_plain_relative_paths() {
    assert_eq!(label_for_path(Path::new("src/a.rs")), "src/a.rs");
}

#[test]
fn label_strips_only_one_leading_curdir() {
    assert_eq!(label_for_path(Path::new("./././x.rs")), "x.rs");
}

#[test]
fn label_for_curdir_alone_is_dot() {
    assert_eq!(label_for_path(Path::new(".")), ".");
}

#[test]
fn rewrite_counts_matches_and_replaces() {
    let p = CompiledPattern::compile("foo", "bar", &PatternOptions::default()).unwrap();
    let r = rewrite_text(&p, "foo and foo").unwrap();
    assert_eq!(r.matches, 2);
    assert_eq!(r.after, "bar and bar");
}

#[test]
fn rewrite_with_no_match_is_unchanged() {
    let p = CompiledPattern::compile("foo", "bar", &PatternOptions::default()).unwrap();
    let input = "nothing here";
    let r = rewrite_text(&p, input).unwrap();
    assert_eq!(r.matches, 0);
    assert_eq!(r.after, input);
}

#[test]
fn a_literal_replacement_keeps_its_dollar_signs() {
    let literal = PatternOptions { literal: true, ..Default::default() };
    for replacement in ["$100", "$HOME/bin", "${panel.id}-icon", "$$", "$0", "$", "${1"] {
        let p = CompiledPattern::compile("cost", replacement, &literal).unwrap();
        assert_eq!(rewrite_text(&p, "a cost b").unwrap().after, format!("a {replacement} b"));
    }
}

#[test]
fn a_replacement_that_is_not_literal_is_still_interpolated() {
    let p = CompiledPattern::compile("(co)st", "$$${1}$0", &PatternOptions::default()).unwrap();
    assert_eq!(rewrite_text(&p, "a cost b").unwrap().after, "a $cocost b");
}

#[test]
fn dollar_signs_in_a_template_are_read_as_the_regex_crate_documents() {
    for (replacement, after) in [
        ("$0", "x_old"),
        ("${1}_new", "x_new"),
        ("$name", "x"),
        ("${name}_new", "x_new"),
        ("$$1", "$1"),
        ("$$$1", "$x"),
        ("$$", "$"),
        ("cost $", "cost $"),
        ("${1", "${1"),
        ("${1 $1", "${1 x"),
        ("$\u{e9}", "$\u{e9}"),
        ("$-$1", "$-x"),
        ("", ""),
    ] {
        let p = CompiledPattern::compile(r"(?P<name>\w)_old", replacement, &Default::default());
        assert_eq!(rewrite_text(&p.unwrap(), "x_old").unwrap().after, after, "{replacement}");
    }
}

#[test]
fn a_group_that_took_no_part_in_the_match_is_empty() {
    let p = CompiledPattern::compile("(a)|(b)", "<$2>", &PatternOptions::default()).unwrap();
    assert_eq!(rewrite_text(&p, "a b").unwrap().after, "<> <b>");
}

#[test]
fn a_literal_replacement_combines_with_word_and_ignore_case() {
    let opts = PatternOptions { literal: true, word: true, ignore_case: true, single_line: false };
    let p = CompiledPattern::compile("cost", "$100", &opts).unwrap();
    assert_eq!(rewrite_text(&p, "Cost costly COST").unwrap().after, "$100 costly $100");
}

#[test]
fn unified_diff_has_file_header_and_hunk() {
    let d = unified_diff("a.txt", "alpha\n", "beta\n");
    assert!(d.contains("--- a/a.txt"));
    assert!(d.contains("+++ b/a.txt"));
    assert!(d.contains("-alpha"));
    assert!(d.contains("+beta"));
}

#[test]
fn diff_snapshot_single_line_change() {
    let before = "fn OldName() {}\n";
    let after = "fn NewName() {}\n";
    assert_snapshot!(unified_diff("src/lib.rs", before, after));
}

#[test]
fn diff_snapshot_multi_hunk() {
    let before = "line 1\nline 2 OldName\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8 OldName\nline 9\nline 10\n";
    let after = "line 1\nline 2 NewName\nline 3\nline 4\nline 5\nline 6\nline 7\nline 8 NewName\nline 9\nline 10\n";
    assert_snapshot!(unified_diff("src/big.rs", before, after));
}

#[test]
fn diff_snapshot_no_trailing_newline() {
    let before = "alpha";
    let after = "beta";
    assert_snapshot!(unified_diff("nonl.txt", before, after));
}

/// The text on the lines of `diff` that start with one of `signs`.
fn side(diff: &str, signs: [char; 2]) -> String {
    let lines = diff.lines().skip(3).filter(|line| line.starts_with(signs));
    lines.map(|line| format!("{}\n", &line[1..])).collect()
}

/// The diff of a file with 40000 changed lines took over 10 seconds.
#[test]
fn a_diff_that_runs_out_of_time_is_less_tidy_and_still_whole() {
    let before = "same\nold 1\n}\nold 2\n}\nold 3\nsame\n";
    let after = before.replace("old", "new");
    let in_time = diff_within(Duration::from_secs(60), "a.txt", before, &after);
    let too_late = diff_within(Duration::ZERO, "a.txt", before, &after);
    assert_ne!(in_time, too_late);
    for diff in [in_time, too_late] {
        assert_eq!(side(&diff, [' ', '-']), before, "{diff}");
        assert_eq!(side(&diff, [' ', '+']), after, "{diff}");
    }
}

#[test]
fn diff_snapshot_added_lines_only() {
    let before = "header\n";
    let after = "header\nbody1\nbody2\n";
    assert_snapshot!(unified_diff("growing.txt", before, after));
}
