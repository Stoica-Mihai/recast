//! The paths of a run as they were typed: files, folders, and globs such as
//! `src/**/*.rs`.
//!
//! What exists under the typed name is that file or folder, also when the
//! name looks like a glob.

use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobMatcher};

use crate::error::Result;
use crate::walker::WalkOptions;

/// Without one of these a path is no glob.
const SPECIAL: [char; 4] = ['*', '?', '[', '{'];

/// Where one walk starts, and which of the files below it are meant.
#[derive(Debug, Clone)]
pub(crate) struct Roots {
    pub paths: Vec<PathBuf>,
    /// `None` if everything below `paths` is meant.
    pub glob: Option<PathGlob>,
}

impl Roots {
    /// One for all the plain paths, and one for each glob. The globs of
    /// `opts` start at the folder of a walk, so with them each folder gets
    /// its own. No filter applies to a file that is named, so those share one.
    /// Without any path it is the current folder.
    pub(crate) fn split<P: AsRef<Path>>(typed: &[P], opts: &WalkOptions) -> Result<Vec<Self>> {
        let mut shared = Vec::new();
        let mut all = Vec::new();
        for path in typed.iter().map(AsRef::as_ref) {
            match PathGlob::parse(path)? {
                Some(glob) => all.push(Self { paths: vec![glob.folder.clone()], glob: Some(glob) }),
                None if !opts.globs.is_empty() && path.is_dir() => {
                    all.push(Self { paths: vec![path.to_path_buf()], glob: None });
                }
                None => shared.push(path.to_path_buf()),
            }
        }
        if typed.is_empty() {
            shared.push(PathBuf::from("."));
        }
        if !shared.is_empty() {
            all.insert(0, Self { paths: shared, glob: None });
        }
        Ok(all)
    }

    /// Whether a walk has to look at `path`, given that it looked at the
    /// folder above.
    pub(crate) fn admits(&self, path: &Path, is_dir: bool) -> bool {
        self.glob.as_ref().is_none_or(|glob| glob.admits(path, is_dir))
    }
}

/// A path with special characters that no file or folder has as its name.
#[derive(Debug, Clone)]
pub(crate) struct PathGlob {
    pub typed: PathBuf,
    /// The part in front of the glob, or `.` if there is none.
    folder: PathBuf,
    /// `folder` was not typed, so it is not shown either.
    is_folder_implied: bool,
    whole: GlobMatcher,
    /// The first levels of the glob, which rule out folders that cannot lead
    /// to a match.
    levels: Vec<GlobMatcher>,
    /// Any folder below `levels` can lead to a match.
    is_open: bool,
}

impl PathGlob {
    fn parse(path: &Path) -> Result<Option<Self>> {
        let Some((folder, glob)) = split_glob(path) else { return Ok(None) };
        let whole = compile(&glob)?;
        let (levels, is_open) = compile_levels(&glob);
        let is_folder_implied = folder.as_os_str().is_empty();
        let folder = if is_folder_implied { PathBuf::from(".") } else { folder };
        let typed = path.to_path_buf();
        Ok(Some(Self { typed, folder, is_folder_implied, whole, levels, is_open }))
    }

    fn admits(&self, path: &Path, is_dir: bool) -> bool {
        let path = path.strip_prefix(&self.folder).unwrap_or(path);
        // A folder that matches is meant with everything in it.
        let mut names = path.ancestors().take_while(|path| !path.as_os_str().is_empty());
        names.any(|path| self.whole.is_match(path)) || (is_dir && self.may_lead_to_a_match(path))
    }

    fn may_lead_to_a_match(&self, folder: &Path) -> bool {
        let depth = folder.components().count();
        match self.levels.get(depth.saturating_sub(1)) {
            Some(level) => level.is_match(folder),
            None => self.is_open,
        }
    }

    /// `path`, found by a walk, as the caller would have typed it.
    pub(crate) fn shown(&self, path: PathBuf) -> PathBuf {
        match path.strip_prefix(&self.folder) {
            Ok(below) if self.is_folder_implied => below.to_path_buf(),
            _ => path,
        }
    }
}

/// The folder a typed path starts in: the one in front of a glob, or the
/// path itself.
pub(crate) fn start_of(path: &Path) -> PathBuf {
    match split_glob(path) {
        Some((folder, _)) if folder.as_os_str().is_empty() => PathBuf::from("."),
        Some((folder, _)) => folder,
        None => path.to_path_buf(),
    }
}

/// Split a glob after the last folder that exists as typed. `None` if `path`
/// is no glob.
fn split_glob(path: &Path) -> Option<(PathBuf, String)> {
    if path.symlink_metadata().is_ok() {
        return None;
    }
    let mut folder = PathBuf::new();
    let mut rest = path.components();
    while let Some(name) = rest.clone().next() {
        let next = folder.join(name);
        if !next.is_dir() {
            break;
        }
        folder = next;
        rest.next();
    }
    let glob = rest.collect::<PathBuf>().to_str()?.to_owned();
    glob.contains(SPECIAL).then_some((folder, glob))
}

fn compile(glob: &str) -> Result<GlobMatcher> {
    Ok(GlobBuilder::new(glob).literal_separator(true).build()?.compile_matcher())
}

/// Compile the glob up to each `/`, and say whether it goes deeper than that.
fn compile_levels(glob: &str) -> (Vec<GlobMatcher>, bool) {
    let mut levels = Vec::new();
    for (at, _) in glob.match_indices('/') {
        let above = &glob[..at];
        // A `/` in braces or brackets leaves a part that is no glob on its own.
        match compile(above) {
            Ok(level) if !above.contains("**") => levels.push(level),
            _ => return (levels, true),
        }
    }
    (levels, glob.contains("**"))
}

#[cfg(test)]
#[path = "roots_tests.rs"]
mod tests;
