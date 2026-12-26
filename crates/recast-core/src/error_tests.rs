#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::path::PathBuf;

use super::*;
use crate::leftovers::{Leftover, NotRestored};
use crate::skipped::SkippedFile;

fn too_few(found: usize) -> Error {
    crate::check_match_counts(found, Some(found + 1), None).unwrap_err()
}

fn all_near_misses() -> NearMisses {
    NearMisses {
        unchanged: 1,
        with_lf_line_ends: 2,
        ignoring_case: 3,
        without_word: 4,
        in_hidden_files: 5,
        in_ignored_files: 6,
        in_hidden_and_ignored_files: 7,
        files_of_other_types: 8,
        incomplete: true,
        is_rename: false,
        language: "rust",
    }
}

fn latin1_file(path: &str) -> SkippedFile {
    let err = Error::OtherEncoding { path: PathBuf::from(path), encoding: "not UTF-8" };
    SkippedFile::from_error(Path::new(path), err).unwrap()
}

/// One of every variant whose message text this crate authors.
///
/// `InvalidRegex`, `InvalidGlob` and `Walk` forward another crate's
/// `Display`, so their wording is not ours to police; `remedies()` is
/// an exhaustive match, which is what forces a new variant to be
/// considered here at all.
fn authored_messages() -> Vec<Error> {
    let p = || PathBuf::from("src/a.rs");
    vec![
        Error::UnknownGroup {
            reference: "$1_new".to_owned(),
            suggestion: Some("${1}_new".to_owned()),
        },
        Error::UnknownGroup { reference: "$9".to_owned(), suggestion: None },
        Error::PatternTooComplex { path: Some(p()) },
        Error::PatternTooComplex { path: None },
        Error::NoFileMatches {
            path: PathBuf::from("src/*.rs"),
            hidden: true,
            ignored: true,
            not_language: Some("go"),
        },
        Error::ApplyLeftover { path: PathBuf::from("src/.a.rs.recast.bak.1"), original: Some(p()) },
        Error::ApplyLeftover { path: PathBuf::from("src/.a.rs.recast.tmp.1"), original: None },
        Error::Io { path: p(), source: std::io::Error::other("boom") },
        Error::FileChanged { path: p(), change: "deleted" },
        Error::IncompleteRollback(Box::new(IncompleteRollback {
            cause: too_few(0),
            not_restored: vec![NotRestored { path: p(), backup: p(), detail: "boom".to_owned() }],
            not_removed: vec![Leftover { path: p(), detail: "boom".to_owned() }],
        })),
        Error::FileTooLarge { path: p(), size: 20_000_000, limit: 10_485_760 },
        Error::OtherEncoding { path: p(), encoding: "UTF-16 LE" },
        Error::TooManyFiles { count: 1500, limit: 1000 },
        Error::TooManyScanned { count: 200_000, limit: 100_000 },
        Error::NonConvergentReplacement { path: p(), extra: 3, whole_words_help: true },
        Error::NonConvergentReplacement { path: p(), extra: 3, whole_words_help: false },
        Error::NonConvergentContext { path: p(), extra: 1 },
        Error::NonConvergentScript { path: p(), extra: 2 },
        Error::InvalidRenameMap { reason: "no renames given".to_owned() },
        Error::RenameMapDiverges { key: "Foo".to_owned(), value: "Foo Bar".to_owned(), rounds: 64 },
        too_few(0),
        too_few(0).with_skipped(&SkippedFiles::new(vec![latin1_file("src/b.rs")])),
        too_few(0).with_near_misses(all_near_misses),
        Error::TooManyMatches { found: 5, allowed: 3 },
        Error::ScriptParse("bad".to_owned()),
        Error::ScriptRuntime("bad".to_owned()),
        Error::UnknownLanguage("klingon".to_owned()),
        #[cfg(feature = "lang-rust")]
        crate::compile_friendly_query(crate::Language::Rust, "fn (").unwrap_err(),
        Error::StructuralTemplate("bad".to_owned()),
        Error::StructuralParse,
        Error::SyntaxRegression { path: p(), lang: "rust", new_errors: 2 },
        Error::HardLinked { path: p(), links: 2 },
        Error::Locked { path: PathBuf::from("/run/x.lock"), root: p() },
        Error::InvalidThreads,
        Error::ThreadPool("bad".to_owned()),
    ]
}

/// The gate. Core does not know which front end it is serving, so a
/// message naming `--word` is wrong for the MCP server and a message
/// naming `allow_syntax_errors` is wrong for the CLI. Both spellings
/// used to appear; the knob belongs in `remedies()` instead.
#[test]
fn core_messages_never_name_a_front_end_flag() {
    const MCP_ARGS: [&str; 13] = [
        "ignore_case",
        "no_ignore",
        "at_least",
        "at_most",
        "max_bytes",
        "max_files",
        "max_scan",
        "allow_non_convergent",
        "allow_syntax_errors",
        "script_source",
        "script_path",
        "follow_symlinks",
        "split_hard_links",
    ];
    for err in authored_messages() {
        let msg = err.to_string();
        assert!(!msg.contains("--"), "{:?} names a CLI flag: {msg}", err.error_type());
        for arg in MCP_ARGS {
            assert!(!msg.contains(arg), "{:?} names an MCP argument: {msg}", err.error_type());
        }
    }
}

#[test]
fn every_authored_message_is_non_empty() {
    for err in authored_messages() {
        assert!(!err.to_string().trim().is_empty(), "{:?} has no message", err.error_type());
    }
}

#[test]
fn the_convergence_errors_offer_the_knobs_that_actually_help() {
    let by_replacement = |whole_words_help| Error::NonConvergentReplacement {
        path: PathBuf::new(),
        extra: 1,
        whole_words_help,
    };
    assert_eq!(by_replacement(true).remedies(), &[Remedy::Word, Remedy::AllowNonConvergent]);
    assert_eq!(by_replacement(false).remedies(), &[Remedy::AllowNonConvergent]);

    // Word boundaries cannot fix a self-overlapping pattern, so
    // offering them here would be advice that does not work.
    let by_context = Error::NonConvergentContext { path: PathBuf::new(), extra: 1 };
    assert_eq!(by_context.remedies(), &[Remedy::AllowNonConvergent]);
}

#[test]
fn guard_violations_point_at_their_own_bound() {
    assert_eq!(too_few(1).remedies(), &[Remedy::AtLeast]);
    assert_eq!(Error::TooManyMatches { found: 5, allowed: 3 }.remedies(), &[Remedy::AtMost]);
}

#[test]
fn a_run_without_matches_offers_what_would_find_some_and_never_to_accept_zero() {
    assert_eq!(too_few(0).remedies(), &[]);
    assert_eq!(
        too_few(0).with_near_misses(all_near_misses).remedies(),
        &[Remedy::IgnoreCase, Remedy::WithoutWord, Remedy::Hidden, Remedy::NoIgnore]
    );
    // Files that are both hidden and ignored need both options.
    let both = || NearMisses { in_hidden_and_ignored_files: 1, ..NearMisses::default() };
    assert_eq!(too_few(0).with_near_misses(both).remedies(), &[Remedy::Hidden, Remedy::NoIgnore]);
    let rename = || NearMisses { is_rename: true, ..all_near_misses() };
    assert_eq!(too_few(0).with_near_misses(rename).remedies(), &[Remedy::Hidden, Remedy::NoIgnore]);
}

#[test]
fn only_a_run_without_matches_searches_for_near_misses() {
    let refuse = || -> NearMisses { panic!("searched again") };
    assert_eq!(too_few(1).with_near_misses(refuse).near_misses(), None);
    let many = Error::TooManyMatches { found: 5, allowed: 3 };
    assert_eq!(many.with_near_misses(refuse).near_misses(), None);

    let mut searches = 0;
    let err = too_few(0).with_near_misses(|| {
        searches += 1;
        all_near_misses()
    });
    assert_eq!((searches, err.near_misses()), (1, Some(&all_near_misses())));
}

#[test]
fn the_two_file_limits_offer_their_own_knob() {
    assert_eq!(Error::TooManyFiles { count: 2, limit: 1 }.remedies(), &[Remedy::MaxFiles]);
    assert_eq!(Error::TooManyScanned { count: 2, limit: 1 }.remedies(), &[Remedy::MaxScan]);
}

#[test]
fn too_few_matches_says_how_many_files_were_not_searched() {
    let message = |skipped: Vec<SkippedFile>| {
        too_few(0).with_skipped(&SkippedFiles::new(skipped)).to_string()
    };
    let plain = "match-count guard violated: found 0, required at least 1";
    assert_eq!(message(vec![]), plain);
    // A binary file is no reason to doubt the count.
    assert_eq!(message(vec![SkippedFile::binary(Path::new("a.png"), false)]), plain);
    assert_eq!(
        message(vec![latin1_file("a.c"), SkippedFile::binary(Path::new("a.png"), false)]),
        format!("{plain}; 1 file(s) that may hold matches were skipped")
    );
}

#[test]
fn too_few_matches_hands_over_the_skipped_files_of_either_sort() {
    let binary = SkippedFile::binary(Path::new("a.png"), false);
    for files in [vec![latin1_file("a.c")], vec![binary]] {
        let skipped = SkippedFiles::new(files);
        assert_eq!(too_few(0).with_skipped(&skipped).skipped(), Some(&skipped));
    }
    assert_eq!(too_few(0).skipped(), None);
}

#[test]
fn a_hard_linked_file_offers_to_split_the_links() {
    let linked = Error::HardLinked { path: PathBuf::new(), links: 2 };
    assert_eq!(linked.remedies(), &[Remedy::SplitHardLinks]);
}

#[test]
fn a_held_lock_offers_only_the_force_knob() {
    let locked = Error::Locked { path: PathBuf::new(), root: PathBuf::new() };
    assert_eq!(locked.remedies(), &[Remedy::ForceLock]);
}

#[test]
fn errors_the_caller_must_fix_themselves_offer_no_knob() {
    for err in [
        Error::UnknownGroup { reference: "$9".to_owned(), suggestion: None },
        Error::InvalidRenameMap { reason: "x".to_owned() },
        Error::RenameMapDiverges { key: "a".to_owned(), value: "b".to_owned(), rounds: 64 },
        Error::StructuralParse,
        Error::UnknownLanguage("klingon".to_owned()),
    ] {
        assert!(err.remedies().is_empty(), "{:?} offers a knob it has none for", err.error_type());
    }
}
