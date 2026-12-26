//! Say why nothing matched: count the matches that a slightly different run
//! would have found.
//!
//! This reads the files again, and others that were left out, so it runs
//! only after a run that found nothing.

use std::collections::HashSet;
use std::fmt;
use std::ops::AddAssign;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use regex::Regex;

use crate::candidate::{Candidate, ReadLimits};
use crate::error::Remedy;
use crate::left_out::{Budget, LeftOutFile, find_left_out};
use crate::pattern::{CompiledPattern, PatternOptions};
use crate::rename::RenameMap;
use crate::walker::{FoundFile, WalkOptions, find_among};

/// How many matches there would be if one thing were different. Two things
/// that have to change together are not looked for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NearMisses {
    /// Matches whose text already is what the replacement makes of it.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub unchanged: usize,
    /// If the lines ended in LF instead of CR LF.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub with_lf_line_ends: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub ignoring_case: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub without_word: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub in_hidden_files: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub in_ignored_files: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "is_zero"))]
    pub in_hidden_and_ignored_files: usize,
    /// The search of hidden and ignored files stopped at its limit, so there
    /// may be more.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "std::ops::Not::not"))]
    pub incomplete: bool,
    /// A rename matches whole words with their case, and has no option for it.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub(crate) is_rename: bool,
}

#[cfg(feature = "serde")]
#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes a reference")]
fn is_zero(count: &usize) -> bool {
    *count == 0
}

impl NearMisses {
    pub fn is_empty(&self) -> bool {
        *self == Self { is_rename: self.is_rename, ..Self::default() }
    }

    /// The options that would bring in some of these matches.
    pub(crate) fn remedies(&self) -> Vec<Remedy> {
        let both = self.in_hidden_and_ignored_files;
        [
            (self.ignoring_case > 0 && !self.is_rename, Remedy::IgnoreCase),
            (self.without_word > 0 && !self.is_rename, Remedy::WithoutWord),
            (self.in_hidden_files + both > 0, Remedy::Hidden),
            (self.in_ignored_files + both > 0, Remedy::NoIgnore),
        ]
        .into_iter()
        .filter_map(|(helps, remedy)| helps.then_some(remedy))
        .collect()
    }

    /// The end of the message of an error, in words that name no option.
    pub(crate) fn note(&self) -> String {
        let mut note = String::new();
        if self.unchanged > 0 {
            note += &format!("; {} match(es) already read as the replacement does", self.unchanged);
        }
        if self.with_lf_line_ends > 0 {
            note += &format!(
                "; {} match(es) fail only because the lines end in CR LF, which `\\r?$` and \
                 `\\r?\\n` allow for",
                self.with_lf_line_ends
            );
        }
        let mut separator = "; there would be ";
        let mut unit = " match(es)";
        for (count, place) in [
            (self.ignoring_case, "ignoring case"),
            (self.without_word, "inside longer words"),
            (self.in_hidden_files, "in hidden files"),
            (self.in_ignored_files, "in ignored files"),
            (self.in_hidden_and_ignored_files, "in files that are both hidden and ignored"),
        ] {
            if count > 0 {
                note += &format!("{separator}{count}{unit} {place}");
                (separator, unit) = (", ", "");
            }
        }
        if self.incomplete {
            note += "; the search of hidden and ignored files stopped at its limit";
        }
        note
    }
}

impl AddAssign for NearMisses {
    fn add_assign(&mut self, other: Self) {
        self.unchanged += other.unchanged;
        self.with_lf_line_ends += other.with_lf_line_ends;
        self.ignoring_case += other.ignoring_case;
        self.without_word += other.without_word;
        self.in_hidden_files += other.in_hidden_files;
        self.in_ignored_files += other.in_ignored_files;
        self.in_hidden_and_ignored_files += other.in_hidden_and_ignored_files;
        self.incomplete |= other.incomplete;
        self.is_rename |= other.is_rename;
    }
}

/// Counts the matches in a text.
type Counter = Box<dyn Fn(&str) -> usize + Send + Sync>;

/// The pattern of a run that found nothing, and the ones close to it.
pub struct NearPatterns {
    exact: Counter,
    /// `None` for a structural query, which has none of the options.
    variants: Option<Variants>,
}

// A closure has no `Debug` to derive from.
impl fmt::Debug for NearPatterns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NearPatterns").field("variants", &self.variants).finish_non_exhaustive()
    }
}

#[derive(Debug)]
struct Variants {
    ignoring_case: Option<Regex>,
    without_word: Option<Regex>,
    is_rename: bool,
}

impl NearPatterns {
    pub fn of_pattern(pattern: &str, opts: &PatternOptions) -> Self {
        let compile = |opts: &PatternOptions| {
            // Without this pattern there is one hint less.
            CompiledPattern::compile(pattern, "", opts).ok().map(|found| found.regex().clone())
        };
        let exact = compile(opts);
        let ignoring_case = PatternOptions { ignore_case: true, ..opts.clone() };
        let without_word = PatternOptions { word: false, ..opts.clone() };
        Self {
            exact: Box::new(move |text| exact.as_ref().map_or(0, |exact| count(exact, text))),
            variants: Some(Variants {
                ignoring_case: if opts.ignore_case { None } else { compile(&ignoring_case) },
                without_word: if opts.word { compile(&without_word) } else { None },
                is_rename: false,
            }),
        }
    }

    pub fn of_rename(map: &RenameMap) -> Self {
        let exact = map.regex().clone();
        Self {
            exact: Box::new(move |text| count(&exact, text)),
            variants: Some(Variants {
                ignoring_case: map.near_regex(true, true),
                without_word: map.near_regex(false, false),
                is_rename: true,
            }),
        }
    }

    #[cfg(any(
        feature = "lang-rust",
        feature = "lang-ts",
        feature = "lang-js",
        feature = "lang-python",
    ))]
    pub(crate) fn of_query(count: impl Fn(&str) -> usize + Send + Sync + 'static) -> Self {
        Self { exact: Box::new(count), variants: None }
    }

    /// The near misses in the text of a run that found nothing.
    pub fn count_in(&self, text: &str) -> NearMisses {
        let unchanged = (self.exact)(text);
        let Some(variants) = &self.variants else {
            return NearMisses { unchanged, ..NearMisses::default() };
        };
        let more = |pattern: &Option<Regex>| {
            pattern.as_ref().map_or(0, |regex| count(regex, text).saturating_sub(unchanged))
        };
        let with_lf_line_ends = if text.contains("\r\n") {
            (self.exact)(&text.replace("\r\n", "\n")).saturating_sub(unchanged)
        } else {
            0
        };
        NearMisses {
            unchanged,
            with_lf_line_ends,
            ignoring_case: more(&variants.ignoring_case),
            without_word: more(&variants.without_word),
            is_rename: variants.is_rename,
            ..NearMisses::default()
        }
    }
}

fn count(regex: &Regex, text: &str) -> usize {
    regex.find_iter(text).count()
}

/// The files a pattern was looked for in, and where they come from. A batch
/// has one for each rule.
pub(crate) struct Scope<'a> {
    pub roots: Vec<PathBuf>,
    pub files: Vec<&'a FoundFile>,
    pub patterns: NearPatterns,
}

impl<'a> Scope<'a> {
    pub(crate) fn new<P: AsRef<Path>>(
        roots: &[P],
        files: impl IntoIterator<Item = &'a FoundFile>,
        patterns: NearPatterns,
    ) -> Self {
        let roots = roots.iter().map(|root| root.as_ref().to_path_buf()).collect();
        Self { roots, files: files.into_iter().collect(), patterns }
    }
}

/// Search every scope again for near misses.
pub(crate) fn find_near_misses(
    scopes: Vec<Scope<'_>>,
    walk: &WalkOptions,
    limits: ReadLimits,
) -> NearMisses {
    let limits = ReadLimits { strict: false, ..limits };
    let mut budget = Budget::new();
    let mut total = NearMisses::default();
    for scope in scopes {
        total += count_in_files(&scope, limits);
        if !(walk.hidden && walk.no_ignore) {
            total += count_in_left_out(&scope, walk, limits, &mut budget);
        }
    }
    total.incomplete = budget.is_exhausted;
    total
}

fn count_in_files(scope: &Scope<'_>, limits: ReadLimits) -> NearMisses {
    scope
        .files
        .par_iter()
        .filter_map(|file| Some(scope.patterns.count_in(&read_text(file, limits)?)))
        .reduce(NearMisses::default, |mut sum, near_misses| {
            sum += near_misses;
            sum
        })
}

/// The text of `file`, or `None` if it cannot be searched. The run reports
/// such a file already if it belongs to it.
fn read_text(file: &FoundFile, limits: ReadLimits) -> Option<String> {
    match limits.read(file) {
        Ok(Candidate::Text { text, .. }) => Some(text),
        Ok(Candidate::Skipped { .. }) | Err(_) => None,
    }
}

fn count_in_left_out(
    scope: &Scope<'_>,
    walk: &WalkOptions,
    limits: ReadLimits,
    budget: &mut Budget,
) -> NearMisses {
    let left_out = find_left_out(&scope.roots, walk, &scope.files, limits.max_bytes, budget);
    // The globs were accepted when the run began, so this cannot fail.
    let Ok(left_out) = left_out else { return NearMisses::default() };
    let matching: Vec<(&LeftOutFile, usize)> = left_out
        .par_iter()
        .filter_map(|file| {
            let count = (scope.patterns.exact)(&read_text(&file.file, limits)?);
            (count > 0).then_some((file, count))
        })
        .collect();

    let only_hidden = find_only_hidden(&scope.roots, walk, &matching);
    let mut near_misses = NearMisses::default();
    for (LeftOutFile { file, is_hidden }, count) in matching {
        *match (*is_hidden && !walk.hidden, only_hidden.contains(&file.identity)) {
            (false, _) => &mut near_misses.in_ignored_files,
            (true, true) => &mut near_misses.in_hidden_files,
            (true, false) => &mut near_misses.in_hidden_and_ignored_files,
        } += count;
    }
    near_misses
}

/// Those of `files` that a run finds once hidden files are included.
fn find_only_hidden(
    roots: &[PathBuf],
    walk: &WalkOptions,
    files: &[(&LeftOutFile, usize)],
) -> HashSet<PathBuf> {
    let hidden: Vec<&FoundFile> =
        files.iter().filter(|(file, _)| file.is_hidden).map(|(file, _)| &file.file).collect();
    if walk.hidden || hidden.is_empty() {
        return HashSet::new();
    }
    let opts = WalkOptions { hidden: true, follow_symlinks: false, ..walk.clone() };
    // Without this answer both options are offered, and both together help.
    find_among(roots, &opts, &hidden)
        .map(|found| found.files.into_iter().map(|file| file.identity).collect())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "near_miss_tests.rs"]
mod tests;
