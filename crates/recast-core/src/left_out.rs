//! List the files that a run left out because they are hidden or ignored.

use std::collections::{HashSet, VecDeque};
use std::ffi::OsStr;
use std::fs::{self, DirEntry};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::lockfile::is_version_control;
use crate::roots::Roots;
use crate::sibling::leftover_at;
use crate::walker::{FoundFile, NameFilter, WalkOptions, count_other_types, find_among};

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
    pub reason: LeftOutReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LeftOutReason {
    Hidden,
    Ignored,
    HiddenAndIgnored,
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
    roots: &Roots,
    opts: &WalkOptions,
    searched: &[&FoundFile],
    max_bytes: u64,
    budget: &mut Budget,
) -> Result<Vec<LeftOutFile>> {
    if opts.hidden && opts.no_ignore {
        return Ok(Vec::new());
    }
    let files = list_left_out(roots, opts, searched, max_bytes, budget)?;
    let only_hidden = find_only_hidden(roots, opts, &files);
    let to_left_out = |(file, is_hidden): (FoundFile, bool)| {
        let reason = match (is_hidden && !opts.hidden, only_hidden.contains(&file.identity)) {
            (false, _) => LeftOutReason::Ignored,
            (true, true) => LeftOutReason::Hidden,
            (true, false) => LeftOutReason::HiddenAndIgnored,
        };
        LeftOutFile { file, reason }
    };
    Ok(files.into_iter().map(to_left_out).collect())
}

/// Those of `files` that a run finds once hidden files are included.
fn find_only_hidden(
    roots: &Roots,
    opts: &WalkOptions,
    files: &[(FoundFile, bool)],
) -> HashSet<PathBuf> {
    let hidden: Vec<&FoundFile> =
        files.iter().filter(|(_, is_hidden)| *is_hidden).map(|(file, _)| file).collect();
    if opts.hidden || hidden.is_empty() {
        return HashSet::new();
    }
    let opts = WalkOptions { hidden: true, ..opts.clone() };
    // Without this answer both options are offered, and both together help.
    find_among(roots, &opts, &hidden)
        .map(|found| found.files.into_iter().map(|file| file.identity).collect())
        .unwrap_or_default()
}

/// The error for the glob `typed`, which leads to no file. It says if hidden
/// or ignored files match, or files of another type than the language.
pub(crate) fn no_file_matches(typed: &Path, roots: &Roots, opts: &WalkOptions) -> Error {
    // The filters were accepted by the walk before, so this cannot fail.
    let left_out =
        find_left_out(roots, opts, &[], u64::MAX, &mut Budget::new()).unwrap_or_default();
    let any = |reason| left_out.iter().any(|file| file.reason == reason);
    let both = any(LeftOutReason::HiddenAndIgnored);
    Error::NoFileMatches {
        path: typed.to_path_buf(),
        hidden: both || any(LeftOutReason::Hidden),
        ignored: both || any(LeftOutReason::Ignored),
        not_language: opts
            .language
            .filter(|_| count_other_types(roots, opts) > 0)
            .map(|language| language.name),
    }
}

/// Each file with whether its own name or that of a folder above it starts
/// with a dot.
///
/// This is for a hint after a run that found nothing. What cannot be read
/// here is left out of the hint, and the run itself has ended.
fn list_left_out(
    roots: &Roots,
    opts: &WalkOptions,
    searched: &[&FoundFile],
    max_bytes: u64,
    budget: &mut Budget,
) -> Result<Vec<(FoundFile, bool)>> {
    let filter = NameFilter::new(roots, opts)?;
    let searched: HashSet<&Path> =
        with_folders_above(searched.iter().map(|f| f.identity.as_path()));
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut folders: VecDeque<Folder> = VecDeque::new();
    for root in roots.paths.iter().filter(|root| root.is_dir()) {
        if let Ok(identity) = fs::canonicalize(root) {
            folders.push_back(Folder { path: root.clone(), identity, is_hidden: false });
        }
    }

    let mut files = Vec::new();
    while let Some(folder) = folders.pop_front() {
        if !seen.insert(folder.identity.clone()) {
            continue;
        }
        let (entries, is_whole) =
            sorted_entries(&folder.path, budget.entries.saturating_add(searched.len()));
        budget.is_exhausted |= !is_whole;
        for entry in entries {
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
            } else if entry_type.is_file() && !is_searched && leftover_at(&path).is_none() {
                // Reading the file checks its size again.
                let size = entry.metadata().map_or(0, |metadata| metadata.len());
                if size > max_bytes {
                    continue;
                }
                if !budget.takes(size) {
                    return Ok(files);
                }
                files.push((FoundFile::below_root(path, identity), is_hidden));
            }
        }
    }
    Ok(files)
}

/// At most `limit` entries of a folder, by name, and whether that is all. A
/// folder or an entry that cannot be read gives no hint.
fn sorted_entries(folder: &Path, limit: usize) -> (Vec<DirEntry>, bool) {
    let Ok(entries) = fs::read_dir(folder) else { return (Vec::new(), true) };
    let mut rest = entries.filter_map(|entry| entry.ok());
    let mut entries: Vec<DirEntry> = rest.by_ref().take(limit).collect();
    entries.sort_by_key(DirEntry::file_name);
    (entries, rest.next().is_none())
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
