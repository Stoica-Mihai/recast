//! List the files that a run left out because they are hidden or ignored.

use std::collections::{HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::lockfile::is_version_control;
use crate::walker::{FoundFile, NameFilter, WalkOptions};

/// How much one search of left out files may look at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Budget {
    /// Files and folders that the run itself did not enter.
    pub entries: usize,
    /// The size of the files together.
    pub bytes: u64,
    /// The search stopped before its end.
    pub is_exhausted: bool,
}

impl Budget {
    pub(crate) fn new() -> Self {
        Self { entries: 10_000, bytes: 64 * 1024 * 1024, is_exhausted: false }
    }

    /// Whether one more entry of `bytes` bytes is within the budget.
    fn takes(&mut self, bytes: u64) -> bool {
        match (self.entries.checked_sub(1), self.bytes.checked_sub(bytes)) {
            (Some(entries), Some(bytes)) => {
                self.entries = entries;
                self.bytes = bytes;
                true
            }
            _ => {
                self.is_exhausted = true;
                false
            }
        }
    }
}

pub(crate) struct LeftOutFile {
    pub file: FoundFile,
    /// Its own name or that of a folder above it starts with a dot.
    pub is_hidden: bool,
}

struct Folder {
    path: PathBuf,
    identity: PathBuf,
    is_hidden: bool,
}

/// The files below `roots` that match the globs and types of `opts` and are
/// not among `searched`. Folders nearer to a root come first, so that one
/// large folder does not use up the budget for the rest. No link is followed,
/// and files over `max_bytes` are not listed.
///
/// The result is only a hint for the reader, so what cannot be opened is
/// passed over.
pub(crate) fn find_left_out(
    roots: &[PathBuf],
    opts: &WalkOptions,
    searched: &[&FoundFile],
    max_bytes: u64,
    budget: &mut Budget,
) -> Result<Vec<LeftOutFile>> {
    let filter = NameFilter::new(roots, opts)?;
    let searched: HashSet<&Path> =
        with_folders_above(searched.iter().map(|f| f.identity.as_path()));
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut folders: VecDeque<Folder> = VecDeque::new();
    for root in roots.iter().filter(|root| root.is_dir()) {
        if let Ok(identity) = fs::canonicalize(root) {
            folders.push_back(Folder { path: root.clone(), identity, is_hidden: false });
        }
    }

    let mut files = Vec::new();
    while let Some(folder) = folders.pop_front() {
        if !seen.insert(folder.identity.clone()) {
            continue;
        }
        // One more than there can be room for shows that there is no room.
        for entry in sorted_entries(&folder.path, budget.entries + searched.len() + 1) {
            let name = entry.file_name();
            let Ok(entry_type) = entry.file_type() else { continue };
            let path = folder.path.join(&name);
            let identity = folder.identity.join(&name);
            let is_hidden = folder.is_hidden || is_hidden(&name);
            if is_version_control(&name) || filter.excludes(&path, entry_type.is_dir()) {
                continue;
            }
            let is_searched = searched.contains(identity.as_path());
            if entry_type.is_dir() {
                if !is_searched && !budget.takes(0) {
                    return Ok(files);
                }
                folders.push_back(Folder { path, identity, is_hidden });
            } else if entry_type.is_file() && !is_searched {
                let size = entry.metadata().map_or(0, |metadata| metadata.len());
                if size > max_bytes {
                    continue;
                }
                if !budget.takes(size) {
                    return Ok(files);
                }
                files.push(LeftOutFile { file: FoundFile::below_root(path, identity), is_hidden });
            }
        }
    }
    Ok(files)
}

/// At most `limit` entries of a folder, by name.
fn sorted_entries(folder: &Path, limit: usize) -> Vec<DirEntry> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let mut entries: Vec<DirEntry> = entries.filter_map(|entry| entry.ok()).take(limit).collect();
    entries.sort_by_key(DirEntry::file_name);
    entries
}

fn is_hidden(name: &OsStr) -> bool {
    name.as_bytes().starts_with(b".")
}

/// `paths` and every folder above them.
pub(crate) fn with_folders_above<'a>(paths: impl Iterator<Item = &'a Path>) -> HashSet<&'a Path> {
    let mut all = HashSet::new();
    for path in paths {
        // The folders above one that is known are known too.
        for folder in path.ancestors() {
            if !all.insert(folder) {
                break;
            }
        }
    }
    all
}

#[cfg(test)]
#[path = "left_out_tests.rs"]
mod tests;
