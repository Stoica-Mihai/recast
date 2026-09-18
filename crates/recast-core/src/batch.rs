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
use std::path::{Path, PathBuf};

use crate::error::{BatchConflict, Error, Result};
use crate::rename::{Edit, RenameMap, splice};
use crate::rewrite::RewriteOutcome;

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

    /// Rules whose scope contains `file`.
    pub fn rules_for<'a>(&'a self, file: &Path) -> Vec<&'a BatchRule> {
        self.rules.iter().filter(|r| r.paths.iter().any(|scope| within(file, scope))).collect()
    }

    /// Merge every applicable rule's edits for one file, against the
    /// single snapshot in `before`.
    pub fn rewrite_file(&self, file: &Path, before: &str) -> Result<RewriteOutcome> {
        // (start, end) keyed so identical edits from overlapping scopes
        // collapse instead of colliding — asking for the same rename
        // twice is not a conflict.
        let mut merged: BTreeMap<(usize, usize), (String, usize)> = BTreeMap::new();

        for (index, rule) in self.rules.iter().enumerate() {
            if !rule.paths.iter().any(|scope| within(file, scope)) {
                continue;
            }
            for edit in rule.map.edits(before) {
                let key = (edit.start, edit.end);
                match merged.get(&key) {
                    Some((existing, first)) if *existing != edit.replacement => {
                        return Err(Error::BatchConflict(Box::new(BatchConflict {
                            path: file.to_path_buf(),
                            text: before[edit.start..edit.end].to_owned(),
                            first_rule: first + 1,
                            first: existing.clone(),
                            second_rule: index + 1,
                            second: edit.replacement,
                        })));
                    }
                    // Identical replacement from another scope: keep one.
                    Some(_) => {}
                    None => {
                        merged.insert(key, (edit.replacement, index));
                    }
                }
            }
        }

        // BTreeMap gives ascending order; now reject ranges that
        // straddle each other rather than coincide.
        let mut edits: Vec<Edit> = Vec::with_capacity(merged.len());
        for ((start, end), (replacement, rule)) in merged {
            if let Some(previous) = edits.last()
                && start < previous.end
            {
                return Err(Error::BatchConflict(Box::new(BatchConflict {
                    path: file.to_path_buf(),
                    text: before[previous.start..end].to_owned(),
                    first_rule: 0,
                    first: previous.replacement.clone(),
                    second_rule: rule + 1,
                    second: replacement,
                })));
            }
            edits.push(Edit { start, end, replacement });
        }

        Ok(RewriteOutcome { matches: edits.len(), after: splice(before, &edits) })
    }
}

/// Is `file` inside `scope`? A scope naming a file matches that file.
fn within(file: &Path, scope: &Path) -> bool {
    file == scope || file.starts_with(scope)
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
