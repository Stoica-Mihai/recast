//! Reconcile the temp and backup files that an interrupted apply left.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use tracing::trace;

use crate::commit::rename_with_exdev_fallback;
use crate::error::{Error, IoCtx, Result};
use crate::sibling::{ApplyFile, SiblingType};
use crate::walker::{FoundFile, Walk, distinct_files};

/// Summary of a [`recover_sweep`] call.
#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RecoverySummary {
    pub backups_restored: usize,
    pub backups_removed: usize,
    pub temps_removed: usize,
}

/// Walk every regular file under `roots` and reconcile leftover
/// `.recast.bak.*` / `.recast.tmp.*` siblings from a previous interrupted
/// apply.
///
/// Rules per target `foo`:
/// - target exists, only `.foo.recast.bak.*`/`.tmp.*` leftovers -> delete leftovers
/// - target missing, `.foo.recast.bak.N` present -> rename newest backup -> target,
///   delete older backups and any temps
/// - target missing, only temps present -> leave untouched (can't decide safely)
pub fn recover_sweep<P: AsRef<Path>>(roots: &[P]) -> Result<RecoverySummary> {
    let mut groups: HashMap<PathBuf, RecoveryGroup> = HashMap::new();
    let found = distinct_files(&Walk::unfiltered(roots), |p| fs::canonicalize(p))?;
    let found = found.all_readable()?;
    for FoundFile { path, identity, .. } in found {
        let Some(name) = path.file_name() else { continue };
        if let Some(ApplyFile::Sibling { of, sibling_type, number }) = ApplyFile::parse(name) {
            // A recast sibling file lives next to its target, so its
            // path must have a parent. If the walker handed back a
            // parentless path (root-level entry, weird filesystem),
            // bucketing under PathBuf::new() would silently merge
            // unrelated targets, skip instead.
            let Some(parent) = identity.parent() else {
                trace!(name = %name.display(), "recover: sibling has no parent; skipping");
                continue;
            };
            let g = groups.entry(parent.join(&of)).or_default();
            match sibling_type {
                SiblingType::Backup => g.backups.push((number, path.clone())),
                SiblingType::Temp => g.temps.push((number, path.clone())),
            }
        }
    }

    let mut summary = RecoverySummary::default();
    // Best-effort: keep sweeping past per-group failures (the tree is
    // already partial, that's why --recover was called) and surface the
    // first error at the end so the exit code still reflects failure.
    let mut first_error: Option<Error> = None;
    for (target, mut group) in groups {
        group.backups.sort_by_key(|(n, _)| *n);
        group.temps.sort_by_key(|(n, _)| *n);
        if target.exists() {
            remove_nonced(&group.backups, &mut summary.backups_removed, &mut first_error);
            remove_nonced(&group.temps, &mut summary.temps_removed, &mut first_error);
            continue;
        }
        if let Some((_, newest)) = group.backups.pop() {
            match rename_with_exdev_fallback(&newest, &target).io_ctx(&newest) {
                Ok(()) => summary.backups_restored += 1,
                Err(e) => {
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                    continue;
                }
            }
            remove_nonced(&group.backups, &mut summary.backups_removed, &mut first_error);
            remove_nonced(&group.temps, &mut summary.temps_removed, &mut first_error);
        }
    }
    if let Some(e) = first_error {
        return Err(e);
    }
    Ok(summary)
}

fn remove_nonced(entries: &[(u64, PathBuf)], counter: &mut usize, first_error: &mut Option<Error>) {
    for (_, p) in entries {
        match fs::remove_file(p).io_ctx(p) {
            Ok(()) => *counter += 1,
            Err(e) => {
                if first_error.is_none() {
                    *first_error = Some(e);
                }
            }
        }
    }
}

#[derive(Default)]
struct RecoveryGroup {
    backups: Vec<(u64, PathBuf)>,
    temps: Vec<(u64, PathBuf)>,
}

#[cfg(test)]
#[path = "recover_tests.rs"]
mod tests;
