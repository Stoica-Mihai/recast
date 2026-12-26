//! Scoped rename batches: the same identifier renamed differently in
//! different parts of the tree, in one preview and one apply.
//!
//! `--rename` already covers chains and swaps that share a scope. What
//! it cannot express is `Outcome` becoming `GlobOutcome` under
//! `src/glob/` and `ReadOutcome` under `src/editor/` — those are two
//! maps, and running them as two invocations means two previews, two
//! approvals, and a window between them.
//!
//! Every rule is evaluated against the *same* original snapshot of each
//! file, never against another rule's output. Rules are independent
//! views of one tree, not a pipeline: a batch is order-independent by
//! construction, so there is no rule ordering for a caller to get
//! wrong. Edits are merged per file; anything overlapping is a conflict
//! and the whole batch refuses before a single write.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::error::{BatchConflict, Error, Result};
use crate::near_miss::{NearPatterns, Scope};
use crate::plan::PlanOptions;
use crate::rename::{Edit, RenameMap, splice};
use crate::rewrite::RewriteOutcome;
use crate::scan::PartCount;
use crate::walker::{self, Found, FoundFile, WalkOptions};

/// One scope and the renames that apply inside it.
#[derive(Debug, Clone)]
pub struct BatchRule {
    pub paths: Vec<PathBuf>,
    pub map: RenameMap,
}

/// A whole batch, validated at construction.
#[derive(Debug, Clone)]
pub struct Batch {
    rules: Vec<BatchRule>,
}

impl Batch {
    /// Each rule's map is validated exactly as a single `--rename`
    /// would be, so a batch cannot smuggle in a map that a lone rule
    /// would refuse.
    pub fn new(rules: Vec<BatchRule>) -> Result<Self> {
        if rules.is_empty() {
            return Err(Error::InvalidBatch { reason: "no rewrite rules given".to_owned() });
        }
        for (i, rule) in rules.iter().enumerate() {
            if rule.paths.is_empty() {
                return Err(Error::InvalidBatch {
                    reason: format!("rule {} lists no paths", i + 1),
                });
            }
        }
        Ok(Self { rules })
    }

    pub fn rules(&self) -> &[BatchRule] {
        &self.rules
    }

    /// Walk every rule's scope and list each file once, with the rules
    /// that cover it. A rule covers the files its own walk turns up, as a
    /// lone rename over the same paths would.
    pub(crate) fn find_files(&self, opts: &WalkOptions) -> Result<Found<CoveredFile>> {
        let mut covered: BTreeMap<PathBuf, (FoundFile, Vec<usize>)> = BTreeMap::new();
        let mut unreadable = BTreeMap::new();
        for (index, rule) in self.rules.iter().enumerate() {
            let found = walker::find_files(&rule.paths, opts)?;
            unreadable.extend(found.unreadable);
            for file in found.files {
                match covered.entry(file.identity.clone()) {
                    Entry::Occupied(mut known) => {
                        let (shown, rules) = known.get_mut();
                        shown.prefer(file);
                        rules.push(index);
                    }
                    Entry::Vacant(slot) => {
                        slot.insert((file, vec![index]));
                    }
                }
            }
        }
        let mut files: Vec<CoveredFile> =
            covered.into_values().map(|(file, rules)| CoveredFile { file, rules }).collect();
        files.sort_by(|a, b| a.file.path.cmp(&b.file.path));
        Ok(Found { files, unreadable })
    }

    /// What each rule looks for, and in which of `files`.
    pub(crate) fn scopes<'a>(&self, files: &'a [CoveredFile]) -> Vec<Scope<'a>> {
        let covered_by = |rule: usize| {
            files.iter().filter(move |file| file.rules.contains(&rule)).map(|file| &file.file)
        };
        self.rules
            .iter()
            .enumerate()
            .map(|(index, rule)| {
                Scope::new(&rule.paths, covered_by(index), NearPatterns::of_rename(&rule.map))
            })
            .collect()
    }

    /// A count of the matches of each rule, to pass to
    /// [`Batch::rewrite_file`] for every file.
    pub(crate) fn counts(&self) -> Vec<AtomicUsize> {
        self.rules.iter().map(|_| AtomicUsize::new(0)).collect()
    }

    /// What each rule found, and has to find: one match, unless the run may
    /// find nothing.
    pub(crate) fn part_counts(&self, counts: &[AtomicUsize], opts: &PlanOptions) -> Vec<PartCount> {
        let required = opts.at_least.unwrap_or(0).min(1);
        let part = |(index, count): (usize, &AtomicUsize)| PartCount {
            place: format!("rule {}", index + 1),
            found: count.load(Ordering::Relaxed),
            required,
        };
        counts.iter().enumerate().map(part).collect()
    }

    /// Merge the edits of the `rules` that cover `path`, against the single
    /// snapshot in `before`, and add the matches of each rule to `counts`.
    pub(crate) fn rewrite_file(
        &self,
        path: &Path,
        rules: &[usize],
        before: &str,
        counts: &[AtomicUsize],
    ) -> Result<RewriteOutcome> {
        // (start, end) keyed so identical edits from overlapping scopes
        // collapse instead of colliding — asking for the same rename
        // twice is not a conflict.
        let mut merged: BTreeMap<(usize, usize), RuleEdit> = BTreeMap::new();
        for &rule in rules {
            let edits = self.rules[rule].map.edits(before);
            // As in a lone run, matches that change nothing do not count.
            if edits.iter().any(|edit| before[edit.start..edit.end] != edit.replacement) {
                counts[rule].fetch_add(edits.len(), Ordering::Relaxed);
            }
            for edit in edits {
                let claim = RuleEdit { rule, edit };
                match merged.get(&(claim.edit.start, claim.edit.end)) {
                    Some(first) if first.edit.replacement != claim.edit.replacement => {
                        return Err(conflict(path, before, first, &claim));
                    }
                    // Identical replacement from another scope: keep one.
                    Some(_) => {}
                    None => {
                        merged.insert((claim.edit.start, claim.edit.end), claim);
                    }
                }
            }
        }

        // BTreeMap gives ascending order; now reject ranges that
        // straddle each other rather than coincide.
        let claims: Vec<RuleEdit> = merged.into_values().collect();
        for pair in claims.windows(2) {
            if pair[1].edit.start < pair[0].edit.end {
                return Err(conflict(path, before, &pair[0], &pair[1]));
            }
        }

        let edits: Vec<Edit> = claims.into_iter().map(|claim| claim.edit).collect();
        Ok(RewriteOutcome { matches: edits.len(), after: splice(before, &edits) })
    }
}

/// A file of the batch and the indices of the rules that cover it.
#[derive(Debug, Clone)]
pub(crate) struct CoveredFile {
    pub file: FoundFile,
    pub rules: Vec<usize>,
}

/// An edit and the index of the rule that asks for it.
struct RuleEdit {
    rule: usize,
    edit: Edit,
}

/// The error for two edits that cannot both be made. It quotes the text
/// they cover together, and what each rule alone would turn that into.
fn conflict(path: &Path, before: &str, first: &RuleEdit, second: &RuleEdit) -> Error {
    let start = first.edit.start.min(second.edit.start);
    let end = first.edit.end.max(second.edit.end);
    let alone = |Edit { start: from, end: to, replacement }: &Edit| {
        format!("{}{replacement}{}", &before[start..*from], &before[*to..end])
    };
    Error::BatchConflict(Box::new(BatchConflict {
        path: path.to_path_buf(),
        text: before[start..end].to_owned(),
        first_rule: first.rule + 1,
        first: alone(&first.edit),
        second_rule: second.rule + 1,
        second: alone(&second.edit),
    }))
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
