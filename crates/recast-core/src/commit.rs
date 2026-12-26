//! Two-phase commit with rollback for an approved [`Plan`].
//!
//! The first phase writes the new text of every file to a temp file beside
//! it. The second moves each original aside and the temp file into its
//! place. Any failure goes through [`roll_back`], which moves the originals
//! back and deletes the temp files.

use std::collections::HashSet;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use tracing::{debug, trace};

use crate::error::{Error, IoCtx, Result};
use crate::leftovers::{IncompleteRollback, Leftover, NotRestored};
use crate::plan::{FileChange, Plan};
use crate::sibling::{NonceGen, SiblingKind, sibling_temp_name};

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

/// A change and the temp file for its new text.
struct Staged<'a> {
    change: &'a FileChange,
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
    let staged: Vec<Staged> = plan
        .changes
        .iter()
        .map(|change| Staged { change, temp: sibling(change, SiblingKind::Temp, &nonces) })
        .collect();
    let mut moved = Vec::with_capacity(staged.len());
    let result = write_temps(&staged).and_then(|originals| {
        for (index, (staged, original)) in staged.iter().zip(&originals).enumerate() {
            staged.replace(original, &nonces, &mut moved)?;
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
    change.path.with_file_name(sibling_temp_name(&change.path, kind, nonces))
}

/// Write every temp file and return the metadata of the originals. Syncing
/// takes most of the time, and the kernel can do that for several at once.
fn write_temps(staged: &[Staged]) -> Result<Vec<Metadata>> {
    // All have to end before a failure of one deletes them.
    let results: Vec<Result<Metadata>> = staged.par_iter().map(Staged::write_temp).collect();
    results.into_iter().collect()
}

impl<'a> Staged<'a> {
    fn write_temp(&self) -> Result<Metadata> {
        let original = file_metadata(&self.change.path)?;
        let mut file = create_temp(&self.temp, &original).io_ctx(&self.temp)?;
        file.write_all(self.change.after.as_bytes())
            .and_then(|()| copy_access(&file, &original))
            .and_then(|()| file.sync_all())
            .io_ctx(&self.temp)?;
        Ok(original)
    }

    /// Move the original aside and the temp file into its place.
    fn replace(
        &self,
        original: &Metadata,
        nonces: &NonceGen,
        moved: &mut Vec<Moved<'a>>,
    ) -> Result<()> {
        let path = &self.change.path;
        trace!(path = %path.display(), "apply: replace");
        if access(&file_metadata(path)?) != access(original) {
            return Err(file_changed(path, "given another mode or owner"));
        }
        let backup = sibling(self.change, SiblingKind::Backup, nonces);
        rename_with_exdev_fallback(path, &backup).io_ctx(path)?;
        moved.push(Moved { change: self.change, backup: backup.clone() });
        // Compared only now, because no program can open it by its path any more.
        if fs::read(&backup).io_ctx(&backup)? != self.change.before.as_bytes() {
            return Err(file_changed(path, "changed"));
        }
        rename_with_exdev_fallback(&self.temp, path).io_ctx(path)
    }
}

/// The metadata of a file that was there when the plan was made.
fn file_metadata(path: &Path) -> Result<Metadata> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(metadata),
        Ok(_) => Err(file_changed(path, "replaced by something that is not a file")),
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Err(file_changed(path, "deleted"))
        }
        Err(err) => Err(err).io_ctx(path),
    }
}

fn file_changed(path: &Path, change: &'static str) -> Error {
    Error::FileChanged { path: path.to_path_buf(), change }
}

/// Who may do what with a file.
fn access(metadata: &Metadata) -> (u32, u32, u32) {
    (metadata.mode(), metadata.uid(), metadata.gid())
}

/// Create the temp file so that nobody but its owner can open it, and the
/// owner only as far as the original allows.
fn create_temp(path: &Path, original: &Metadata) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).mode(original.mode() & 0o600).open(path)
}

/// Give `file` the owner, the group and the mode of `original`. An owner or
/// a group that cannot be kept gets no rights that it did not have.
fn copy_access(file: &File, original: &Metadata) -> io::Result<()> {
    let created = file.metadata()?;
    let mut mode = original.mode() & 0o7777;
    // Only root can give a file away. For others the mode is what is left.
    if created.uid() != original.uid() && fchown(file, Some(original.uid()), None).is_err() {
        mode &= !0o4000;
    }
    if created.gid() != original.gid() && fchown(file, None, Some(original.gid())).is_err() {
        mode = (mode & !0o2070) | ((mode & 0o007) << 3);
    }
    file.set_permissions(fs::Permissions::from_mode(mode))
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
        let path = &self.change.path;
        // What cannot be read is left to the rename, which says why it fails.
        let is_file = fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file());
        let detail =
            if is_file && fs::read(path).is_ok_and(|text| text != self.change.after.as_bytes()) {
                "it was changed after the apply replaced it".to_owned()
            } else {
                rename_with_exdev_fallback(&self.backup, path).err()?.to_string()
            };
        Some(NotRestored { path: path.clone(), backup: self.backup.clone(), detail })
    }
}

/// Delete `files` and return those that are still there.
fn remove_all<'a>(files: impl Iterator<Item = &'a Path>) -> Vec<Leftover> {
    files
        .filter_map(|path| match fs::remove_file(path) {
            Ok(()) => None,
            // A temp file that was never written, or is in place by now.
            Err(err) if err.kind() == ErrorKind::NotFound => None,
            Err(err) => Some(Leftover { path: path.to_path_buf(), detail: err.to_string() }),
        })
        .collect()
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
    let copied = fs::copy(src, dst)
        .and_then(|_| File::open(dst)?.sync_all())
        .and_then(|()| fs::remove_file(src));
    let Err(err) = copied else { return Ok(()) };
    match fs::remove_file(dst) {
        Err(left) if left.kind() != ErrorKind::NotFound => {
            let text = format!("{err}; {} is an incomplete copy: {left}", dst.display());
            Err(io::Error::new(err.kind(), text))
        }
        _ => Err(err),
    }
}

/// Make the renames in every folder of `plan` last through a crash.
fn sync_folders(plan: &Plan) -> Result<()> {
    let mut seen = HashSet::new();
    let folders = plan.changes.iter().filter_map(|change| change.path.parent());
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
