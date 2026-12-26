//! Single-pass rename maps.
//!
//! A rename map applies N name changes in **one** traversal, so a set of
//! dependent renames can't collapse into each other. Run as separate
//! invocations, `Foo -> Bar` followed by `Bar -> Baz` turns the original
//! `Foo` and the original `Bar` into the same `Baz`, and every guard
//! passes on both runs because each is convergent on its own.
//!
//! Keys are matched as whole words, literally - this is a map over
//! identifiers, not a regex pipeline. That is also what makes the
//! stability analysis below meaningful: "does this replacement contain
//! one of my keys" is a decidable question for literal words and not for
//! arbitrary patterns.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use regex::{Regex, RegexBuilder};

use crate::error::{Error, Result};
use crate::rewrite::RewriteOutcome;

/// Ceiling on a replacement's length while probing for stability.
const STABILITY_LEN_CAP: usize = 4096;

/// One replacement at a byte range of the file as it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

impl Edit {
    /// False when `text` already reads as the replacement does.
    pub(crate) fn changes(&self, text: &str) -> bool {
        text[self.start..self.end] != self.replacement
    }
}

/// Apply `edits` to `text`. Callers pass them in ascending,
/// non-overlapping order - batch mode checks that before it gets here.
pub fn splice(text: &str, edits: &[Edit]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    for edit in edits {
        out.push_str(&text[cursor..edit.start]);
        out.push_str(&edit.replacement);
        cursor = edit.end;
    }
    out.push_str(&text[cursor..]);
    out
}

/// One alternation of every old name.
fn names_regex(
    pairs: &[(String, String)],
    whole_words: bool,
    ignore_case: bool,
) -> std::result::Result<Regex, regex::Error> {
    // The regex crate's alternation is leftmost-first, so a shorter
    // key listed before a longer one that shares its prefix would
    // shadow it. Ordering by descending length removes the
    // dependence on the caller's ordering.
    let mut keys: Vec<&str> = pairs.iter().map(|(old, _)| old.as_str()).collect();
    keys.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    let names = keys.iter().map(|key| regex::escape(key)).collect::<Vec<_>>().join("|");
    let source =
        if whole_words { format!(r"\b{{start-half}}(?:{names})\b{{end-half}}") } else { names };
    RegexBuilder::new(&source).case_insensitive(ignore_case).build()
}

/// The names of a map that some file holds, gathered over a whole run.
#[derive(Debug, Default)]
pub struct NamesFound(Mutex<HashSet<String>>);

impl NamesFound {
    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        // A thread that panicked left whole names behind.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A validated set of whole-word renames applied in a single pass.
#[derive(Debug, Clone)]
pub struct RenameMap {
    pairs: Vec<(String, String)>,
    lookup: HashMap<String, String>,
    regex: Regex,
    rerunnable: bool,
}

impl RenameMap {
    /// Validate `pairs` and compile them into one alternation.
    ///
    /// Rejects an empty map, an empty key, a duplicate key, and a map
    /// that does not settle - see [`RenameMap::rerunnable`] for what
    /// "settle" means and which shapes are deliberately allowed.
    pub fn new(pairs: Vec<(String, String)>) -> Result<Self> {
        if pairs.is_empty() {
            return Err(Error::InvalidRenameMap { reason: "no renames given".to_owned() });
        }
        let mut lookup: HashMap<String, String> = HashMap::with_capacity(pairs.len());
        for (key, value) in &pairs {
            if key.is_empty() {
                return Err(Error::InvalidRenameMap {
                    reason: "empty name on the left".to_owned(),
                });
            }
            if lookup.insert(key.clone(), value.clone()).is_some() {
                return Err(Error::InvalidRenameMap { reason: format!("`{key}` renamed twice") });
            }
        }

        let regex = names_regex(&pairs, true, false)?;
        let mut map = Self { pairs, lookup, regex, rerunnable: false };
        map.rerunnable = map.probe_stability()?;
        Ok(map)
    }

    /// Every whole-word key occurrence in `text`, as a byte range and
    /// what replaces it.
    ///
    /// Batch mode merges these across path scopes, so it needs the
    /// positions rather than a finished string; `rewrite` is this plus
    /// splicing, which keeps one matcher behind both.
    pub fn edits(&self, text: &str) -> Vec<Edit> {
        self.regex
            .find_iter(text)
            .map(|m| Edit {
                start: m.start(),
                end: m.end(),
                // The alternation only matches keys, so the lookup
                // cannot miss; leaving the text alone is the harmless
                // direction if it ever did.
                replacement: self
                    .lookup
                    .get(m.as_str())
                    .cloned()
                    .unwrap_or_else(|| m.as_str().to_owned()),
            })
            .collect()
    }

    /// Rewrite every whole-word occurrence of a key in `text`, once.
    pub fn rewrite(&self, text: &str) -> RewriteOutcome {
        let edits = self.edits(text);
        RewriteOutcome { matches: edits.len(), after: splice(text, &edits) }
    }

    /// Like [`RenameMap::rewrite`], and add the names in `text` to `found`.
    pub fn rewrite_noting(&self, text: &str, found: &NamesFound) -> RewriteOutcome {
        let edits = self.edits(text);
        let names: HashSet<&str> = edits.iter().map(|edit| &text[edit.start..edit.end]).collect();
        if !names.is_empty() {
            found.lock().extend(names.into_iter().map(str::to_owned));
        }
        RewriteOutcome { matches: edits.len(), after: splice(text, &edits) }
    }

    /// The names of the map that are not in `found`, in the order given.
    pub fn names_not_in(&self, found: &NamesFound) -> Vec<String> {
        let found = found.lock();
        self.pairs.iter().map(|(old, _)| old).filter(|old| !found.contains(*old)).cloned().collect()
    }

    /// True when re-running the map is a no-op, i.e. no replacement
    /// contains one of the keys. A swap (`Foo -> Bar, Bar -> Foo`) and a
    /// chain (`Foo -> Bar, Bar -> Baz`) are both correct exactly once
    /// and report `false`: they are accepted, but running them twice
    /// keeps rewriting.
    pub fn rerunnable(&self) -> bool {
        self.rerunnable
    }

    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }

    pub(crate) fn regex(&self) -> &Regex {
        &self.regex
    }

    /// The names as they match in any case, or inside longer words.
    pub(crate) fn near_regex(&self, whole_words: bool, ignore_case: bool) -> Option<Regex> {
        // Without this pattern a failed run gives one hint less.
        names_regex(&self.pairs, whole_words, ignore_case).ok()
    }

    /// Re-apply the map to each of its own replacements until the text
    /// stops changing or repeats.
    ///
    /// - Settles immediately -> no replacement contains a key -> the map
    ///   is re-runnable.
    /// - Settles after a few rounds, or returns to a string already
    ///   seen -> a chain or a cycle. Bounded, so correct exactly once.
    /// - Never settles -> the map feeds itself and grows. Refused.
    fn probe_stability(&self) -> Result<bool> {
        let rounds = (self.pairs.len() * 2 + 2).max(64);
        let mut rerunnable = true;
        for (key, value) in &self.pairs {
            let mut seen: HashSet<String> = HashSet::new();
            seen.insert(value.clone());
            let mut current = value.clone();
            let mut settled = false;
            for _ in 0..rounds {
                let next = self.rewrite(&current).after;
                if next == current {
                    settled = true;
                    break;
                }
                rerunnable = false;
                if next.len() > STABILITY_LEN_CAP {
                    break;
                }
                if !seen.insert(next.clone()) {
                    settled = true;
                    break;
                }
                current = next;
            }
            if !settled {
                return Err(Error::RenameMapDiverges {
                    key: key.clone(),
                    value: value.clone(),
                    rounds,
                });
            }
        }
        Ok(rerunnable)
    }
}

#[cfg(test)]
#[path = "rename_tests.rs"]
mod tests;
