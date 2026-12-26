//! Several changes in one preview and one apply: renames that differ from
//! folder to folder, and lists of edits.
//!
//! `--rename` already covers chains and swaps that share a scope. What
//! it cannot express is `Outcome` becoming `GlobOutcome` under
//! `src/glob/` and `ReadOutcome` under `src/editor/`: those are two
//! maps, and running them as two invocations means two previews, two
//! approvals, and a window between them.
//!
//! Every rule is evaluated against the *same* original snapshot of each
//! file, never against another rule's output. Rules are independent
//! views of one tree, not a pipeline: a batch is order-independent by
//! construction, so there is no rule ordering for a caller to get
//! wrong. Edits are merged per file; anything overlapping is a conflict
//! and the whole batch refuses before a single write. The edits of one
//! list are held to the same.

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
use crate::text_edit::{CompiledEdit, TextEdit};
use crate::walker::{self, Found, FoundFile, WalkOptions};

/// One scope and what changes inside it.
#[derive(Debug, Clone)]
pub struct BatchRule {
    pub paths: Vec<PathBuf>,
    pub change: RuleChange,
}

/// What one rule of a batch changes.
#[derive(Debug, Clone)]
pub enum RuleChange {
    Rename(RenameMap),
    Edits(Vec<TextEdit>),
}

/// A whole batch, validated at construction.
#[derive(Debug, Clone)]
pub struct Batch {
    rules: Vec<BatchRule>,
    parts: Vec<Part>,
}

/// What is counted and named on its own: the rename of a rule, or one of its
/// edits.
#[derive(Debug, Clone)]
struct Part {
    /// The index of its rule.
    rule: usize,
    /// What an error calls it.
    place: String,
    finder: Finder,
}

#[derive(Debug, Clone)]
enum Finder {
    Rename(RenameMap),
    Edit(CompiledEdit),
}

impl Part {
    fn edits(&self, path: &Path, before: &str) -> Result<Vec<Edit>> {
        match &self.finder {
            Finder::Rename(map) => Ok(map.edits(before)),
            Finder::Edit(edit) => {
                edit.edits(path, before).map_err(|error| error.in_place(&self.place))
            }
        }
    }

    /// How many matches it has to find. A rename may find none in a run that
    /// may.
    fn required(&self, opts: &PlanOptions) -> usize {
        match &self.finder {
            Finder::Rename(_) => opts.at_least.unwrap_or(0).min(1),
            Finder::Edit(edit) => edit.at_least(),
        }
    }

    fn near_patterns(&self) -> NearPatterns {
        match &self.finder {
            Finder::Rename(map) => NearPatterns::of_rename(map),
            Finder::Edit(edit) => edit.near_patterns(),
        }
    }
}

impl Batch {
    /// Each rule's map is validated exactly as a single `--rename`
    /// would be, so a batch cannot smuggle in a map that a lone rule
    /// would refuse. The patterns of its edits are compiled here.
    pub fn new(rules: Vec<BatchRule>) -> Result<Self> {
        let invalid = |reason: String| Err(Error::InvalidBatch { reason });
        if rules.is_empty() {
            return invalid("no rewrite rules given".to_owned());
        }
        let mut parts = Vec::new();
        for (rule, BatchRule { paths, change }) in rules.iter().enumerate() {
            let rule_place = format!("rule {}", rule + 1);
            if paths.is_empty() {
                return invalid(format!("{rule_place} lists no paths"));
            }
            match change {
                RuleChange::Rename(map) => {
                    let finder = Finder::Rename(map.clone());
                    parts.push(Part { rule, place: rule_place, finder });
                }
                RuleChange::Edits(edits) if edits.is_empty() => {
                    return invalid(format!("{rule_place} lists no edits"));
                }
                RuleChange::Edits(edits) => {
                    for (index, edit) in edits.iter().enumerate() {
                        let mut place = format!("edit {}", index + 1);
                        if rules.len() > 1 {
                            place += &format!(" of {rule_place}");
                        }
                        let compiled = edit.compile().map_err(|error| error.in_place(&place))?;
                        parts.push(Part { rule, place, finder: Finder::Edit(compiled) });
                    }
                }
            }
        }
        Ok(Self { rules, parts })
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

    /// What each part looks for, and in which of `files`.
    pub(crate) fn scopes<'a>(&self, files: &'a [CoveredFile]) -> Vec<Scope<'a>> {
        let covered_by = |rule: usize| {
            files.iter().filter(move |file| file.rules.contains(&rule)).map(|file| &file.file)
        };
        let scope = |part: &Part| {
            let paths = &self.rules[part.rule].paths;
            Scope::new(paths, covered_by(part.rule), part.near_patterns())
        };
        self.parts.iter().map(scope).collect()
    }

    /// A count of the matches of each part, to pass to
    /// [`Batch::rewrite_file`] for every file.
    pub(crate) fn counts(&self) -> Vec<AtomicUsize> {
        self.parts.iter().map(|_| AtomicUsize::new(0)).collect()
    }

    /// What each part found, and has to find.
    pub(crate) fn part_counts(&self, counts: &[AtomicUsize], opts: &PlanOptions) -> Vec<PartCount> {
        let count = |(part, count): (&Part, &AtomicUsize)| PartCount {
            place: part.place.clone(),
            found: count.load(Ordering::Relaxed),
            required: part.required(opts),
        };
        self.parts.iter().zip(counts).map(count).collect()
    }

    /// Merge the edits of the `rules` that cover `path`, against the single
    /// snapshot in `before`, and add the matches of each part to `counts`.
    pub(crate) fn rewrite_file(
        &self,
        path: &Path,
        rules: &[usize],
        before: &str,
        counts: &[AtomicUsize],
    ) -> Result<RewriteOutcome> {
        // (start, end) keyed so identical renames from overlapping scopes
        // collapse instead of colliding: asking for the same rename
        // twice is not a conflict.
        let mut merged: BTreeMap<(usize, usize), Claim<'_>> = BTreeMap::new();
        for (part, count) in self.parts.iter().zip(counts) {
            if !rules.contains(&part.rule) {
                continue;
            }
            let edits = part.edits(path, before)?;
            // As in a lone run, matches that change nothing do not count.
            if edits.iter().any(|edit| edit.changes(before)) {
                count.fetch_add(edits.len(), Ordering::Relaxed);
            }
            for edit in edits {
                let claim = Claim { part, edit };
                match merged.get(&(claim.edit.start, claim.edit.end)) {
                    Some(first) if first.is_same_rename(&claim) => {}
                    Some(first) => return Err(conflict(path, before, first, &claim)),
                    None => {
                        merged.insert((claim.edit.start, claim.edit.end), claim);
                    }
                }
            }
        }

        // BTreeMap gives ascending order; now reject ranges that
        // straddle each other rather than coincide.
        let claims: Vec<Claim<'_>> = merged.into_values().collect();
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

/// An edit and the part that asks for it.
struct Claim<'a> {
    part: &'a Part,
    edit: Edit,
}

impl Claim<'_> {
    fn is_same_rename(&self, other: &Claim<'_>) -> bool {
        let are_renames = [self, other].iter().all(|claim| {
            let finder = &claim.part.finder;
            matches!(finder, Finder::Rename(_))
        });
        are_renames && self.edit.replacement == other.edit.replacement
    }
}

/// The error for two edits that cannot both be made. It quotes the text
/// they cover together, and what each part alone would turn that into.
fn conflict(path: &Path, before: &str, first: &Claim<'_>, second: &Claim<'_>) -> Error {
    let start = first.edit.start.min(second.edit.start);
    let end = first.edit.end.max(second.edit.end);
    let alone = |Edit { start: from, end: to, replacement }: &Edit| {
        format!("{}{replacement}{}", &before[start..*from], &before[*to..end])
    };
    Error::BatchConflict(Box::new(BatchConflict {
        path: path.to_path_buf(),
        text: before[start..end].to_owned(),
        first_place: first.part.place.clone(),
        first: alone(&first.edit),
        second_place: second.part.place.clone(),
        second: alone(&second.edit),
    }))
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
