//! Two-phase commit with rollback for an approved [`Plan`].
//!
//! The first phase writes the new text of every file to a temp file beside
//! it. The second moves each original aside and the temp file into its
//! place. Any failure goes through [`roll_back`], which moves the originals
//! back and deletes the temp files.

use std::collections::HashSet;
use std::fs::{self, File, Metadata};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use tracing::{debug, trace};

use crate::error::{Error, IoCtx, Result};
use crate::leftovers::{IncompleteRollback, Leftover, NotRestored};
use crate::plan::{FileChange, Plan};
use crate::sibling::{NonceGen, SiblingKind, sibling_temp_name};
use crate::stand_in::create_stand_in;

/// Returned by [`apply_changes`] on success: how many files were
/// written and how many matches they covered.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ApplyOutcome {
    pub files_written: usize,
    pub total_matches: usize,
    /// Backups that are still there.
    pub not_removed: Vec<Leftover>,
}

/// A change, its original as it was found, and the temp file for its new text.
struct Staged<'a> {
    change: &'a FileChange,
    original: Metadata,
    temp: PathBuf,
}

/// A change whose original is now `backup`.
struct Moved<'a> {
    change: &'a FileChange,
    backup: PathBuf,
}

/// Write the changes of `plan`, or none of them.
///
/// A file that is not as the plan read it, a write that fails and a folder
/// that cannot be synced all end the apply, and every file gets its original
/// back. What cannot be restored or deleted is named in
/// [`Error::IncompleteRollback`].
///
/// Other programs can see some files changed and others not yet.
pub fn apply_changes(plan: &Plan) -> Result<ApplyOutcome> {
    apply_with(plan, |_| Ok(()))
}

/// [`apply_changes`], calling `after_each` with the index of each file that
/// is in place, so that a test can disturb the rest.
fn apply_with(plan: &Plan, after_each: impl Fn(usize) -> Result<()>) -> Result<ApplyOutcome> {
    debug!(files = plan.changes.len(), "apply: begin");
    let nonces = NonceGen::new();
    // Before the first write, so that a failure here leaves nothing to undo.
    let staged = plan
        .changes
        .iter()
        .map(|change| {
            let original = original_metadata(change)?;
            Ok(Staged { change, original, temp: sibling(change, SiblingKind::Temp, &nonces) })
        })
        .collect::<Result<Vec<Staged>>>()?;
    let mut moved = Vec::with_capacity(staged.len());
    let result = write_temps(&staged).and_then(|()| {
        for (index, staged) in staged.iter().enumerate() {
            staged.replace(&nonces, &mut moved)?;
            after_each(index)?;
        }
        // Without this a crash could undo a rename whose backup is gone.
        sync_folders(plan)
    });
    match result {
        Ok(()) => Ok(ApplyOutcome {
            files_written: plan.changes.len(),
            total_matches: plan.total_matches,
            not_removed: remove_all(moved.iter().map(|moved| moved.backup.as_path())),
        }),
        Err(cause) => Err(roll_back(cause, &moved, &staged)),
    }
}

fn sibling(change: &FileChange, kind: SiblingKind, nonces: &NonceGen) -> PathBuf {
    change.file().with_file_name(sibling_temp_name(change.file(), kind, nonces))
}

/// Write every temp file. Syncing takes most of the time, and the kernel can
/// do that for several at once.
fn write_temps(staged: &[Staged]) -> Result<()> {
    // All have to end before a failure of one deletes them.
    let results: Vec<Result<()>> = staged.par_iter().map(Staged::write_temp).collect();
    results.into_iter().collect()
}

impl<'a> Staged<'a> {
    fn write_temp(&self) -> Result<()> {
        let write = |file: &mut File| file.write_all(self.change.after.as_bytes());
        create_stand_in(&self.temp, self.change.file(), &self.original, write).io_ctx(&self.temp)
    }

    /// Move the original aside and the temp file into its place.
    fn replace(&self, nonces: &NonceGen, moved: &mut Vec<Moved<'a>>) -> Result<()> {
        let file = self.change.file();
        trace!(path = %file.display(), "apply: replace");
        if access(&original_metadata(self.change)?) != access(&self.original) {
            return Err(file_changed(self.change, "given another mode or owner"));
        }
        let backup = sibling(self.change, SiblingKind::Backup, nonces);
        rename_with_exdev_fallback(file, &backup).io_ctx(file)?;
        moved.push(Moved { change: self.change, backup: backup.clone() });
        // Compared only now, because no program can open it by its path any more.
        if fs::read(&backup).io_ctx(&backup)? != self.change.before.as_bytes() {
            return Err(file_changed(self.change, "changed"));
        }
        rename_with_exdev_fallback(&self.temp, file).io_ctx(file)
    }
}

/// The metadata of the file that `change` was planned for.
fn original_metadata(change: &FileChange) -> Result<Metadata> {
    let file = change.file();
    let metadata = fs::symlink_metadata(file).and_then(|metadata| {
        // A link has to lead to the same file as before.
        let leads_there = change.link_target.is_none() || fs::canonicalize(&change.path)? == file;
        Ok((metadata, leads_there))
    });
    match metadata {
        Ok((metadata, true)) if metadata.is_file() => Ok(metadata),
        Ok(_) => Err(file_changed(change, "replaced by something else")),
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Err(file_changed(change, "deleted"))
        }
        Err(err) => Err(err).io_ctx(file),
    }
}

fn file_changed(change: &FileChange, what: &'static str) -> Error {
    Error::FileChanged { path: change.path.clone(), change: what }
}

/// Who may do what with a file.
fn access(metadata: &Metadata) -> (u32, u32, u32) {
    (metadata.mode(), metadata.uid(), metadata.gid())
}

/// Undo an apply that failed because of `cause`. The error it returns names
/// what is not as it was.
fn roll_back(cause: Error, moved: &[Moved], staged: &[Staged]) -> Error {
    debug!(%cause, files = moved.len(), "apply: failed, rolling back");
    let not_restored: Vec<NotRestored> = moved.iter().rev().filter_map(Moved::restore).collect();
    let not_removed = remove_all(staged.iter().map(|staged| staged.temp.as_path()));
    if not_restored.is_empty() && not_removed.is_empty() {
        return cause;
    }
    Error::IncompleteRollback(Box::new(IncompleteRollback { cause, not_restored, not_removed }))
}

impl Moved<'_> {
    /// Move the original back, or say why it is still the backup.
    fn restore(&self) -> Option<NotRestored> {
        let path = self.change.file();
        // What cannot be read is left to the rename, which says why it fails.
        let is_file = fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file());
        let detail =
            if is_file && fs::read(path).is_ok_and(|text| text != self.change.after.as_bytes()) {
                "it was changed after the apply replaced it".to_owned()
            } else {
                rename_with_exdev_fallback(&self.backup, path).err()?.to_string()
            };
        Some(NotRestored { path: path.to_path_buf(), backup: self.backup.clone(), detail })
    }
}

/// Delete `files` and return those that are still there. A temp file that was
/// never written, or is in place by now, is no longer there.
fn remove_all<'a>(files: impl Iterator<Item = &'a Path>) -> Vec<Leftover> {
    let leftover = |path: &Path, err: io::Error| Leftover {
        path: path.to_path_buf(),
        detail: err.to_string(),
    };
    files.filter_map(|path| Some(leftover(path, remove_if_there(path).err()?))).collect()
}

/// Rename `src` to `dst`, or copy it where the kernel refuses with `EXDEV`,
/// as overlayfs and some FUSE file systems do even within one folder.
pub(crate) fn rename_with_exdev_fallback(src: &Path, dst: &Path) -> io::Result<()> {
    match fs::rename(src, dst) {
        Err(err) if err.kind() == ErrorKind::CrossesDevices => copy_and_remove(src, dst),
        result => result,
    }
}

/// Copy `src` to `dst` and delete it. After a failure there is no `dst`.
fn copy_and_remove(src: &Path, dst: &Path) -> io::Result<()> {
    let mut source = File::open(src)?;
    let metadata = source.metadata()?;
    remove_if_there(dst)?;
    let copied = create_stand_in(dst, src, &metadata, |file| io::copy(&mut source, file).map(drop))
        .and_then(|()| fs::remove_file(src));
    let Err(err) = copied else { return Ok(()) };
    match remove_if_there(dst) {
        Ok(()) => Err(err),
        Err(left) => {
            let text = format!("{err}; {} is an incomplete copy: {left}", dst.display());
            Err(io::Error::new(err.kind(), text))
        }
    }
}

fn remove_if_there(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Make the renames in every folder of `plan` last through a crash.
fn sync_folders(plan: &Plan) -> Result<()> {
    let mut seen = HashSet::new();
    let folders = plan.changes.iter().filter_map(|change| change.file().parent());
    for folder in folders.filter(|folder| seen.insert(*folder)) {
        let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        sync_folder(folder).io_ctx(folder)?;
    }
    Ok(())
}

fn sync_folder(folder: &Path) -> io::Result<()> {
    match File::open(folder).and_then(|folder| folder.sync_all()) {
        // A folder that may not be read, or a file system that cannot sync
        // one. The files themselves are synced and in place.
        Err(err)
            if matches!(
                err.kind(),
                ErrorKind::PermissionDenied | ErrorKind::InvalidInput | ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        result => result,
    }
}

#[cfg(test)]
#[path = "commit_tests.rs"]
mod tests;
