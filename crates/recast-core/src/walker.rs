//! File-system enumeration honoring `.gitignore`, `--type`, and `-g`.
//!
//! Thin wrapper around the `ignore` crate's `WalkBuilder` with the
//! ripgrep-equivalent defaults (`.gitignore` respected, hidden files
//! excluded, symlinks not followed). Globs use the override engine so
//! `!pattern` works as a per-invocation exclude.
//!
//! ## Symlink semantics
//!
//! `follow_symlinks=false` (default): symlinks are skipped entirely —
//! neither the link entry nor its target are visited. Safe by default
//! for `--apply`: a malicious or accidental link can't redirect a
//! rewrite onto a file outside the user's chosen root.
//!
//! `follow_symlinks=true`: the walker resolves links and visits their
//! targets (including targets outside the walker root), but still
//! honors `.gitignore` along the way and breaks cycles via the
//! `ignore` crate's built-in loop detection. Dangling links surface
//! as walk errors rather than panicking; cycles abort the walk with a
//! typed error instead of looping forever.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ignore::overrides::OverrideBuilder;
use ignore::types::TypesBuilder;
use ignore::{DirEntry, WalkBuilder, WalkState};

use crate::error::{Error, IoCtx, Result};

/// Filters applied while walking `roots`.
///
/// `types` and `types_not` use the same shorthand vocabulary as ripgrep
/// (`rust`, `js`, `py`, `markdown`, …). `globs` accept ripgrep-style
/// include/exclude patterns: `"!vendor/**"` excludes, anything else
/// includes. By default `.gitignore` is honored, hidden files are
/// excluded, and symlinks are not followed.
#[derive(Debug, Clone, Default)]
pub struct WalkOptions {
    pub hidden: bool,
    pub no_ignore: bool,
    pub follow_symlinks: bool,
    pub types: Vec<String>,
    pub types_not: Vec<String>,
    pub globs: Vec<String>,
}

/// Enumerate every regular file under `roots` honoring `opts`, sorted.
/// Directories, symlinks (unless `follow_symlinks` is set), and anything
/// filtered out by ignore / globs / types are skipped.
///
/// A file that several roots reach is listed once: as a real path rather
/// than a link, then by its shortest spelling. Two hard links are two files.
pub fn walk_paths<P: AsRef<Path>>(roots: &[P], opts: &WalkOptions) -> Result<Vec<PathBuf>> {
    Ok(find_files(roots, opts)?.into_iter().map(|file| file.path).collect())
}

/// A file as the caller spelled it, and what tells it from other files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FoundFile {
    pub path: PathBuf,
    /// The path with every link and `..` resolved. Two hard links differ.
    pub identity: PathBuf,
    is_link: bool,
}

impl FoundFile {
    /// Take the path of `other`, the same file, if it is the better one to
    /// show and write: a real path before a link, then the shorter one, then
    /// the first in sort order. The order of the roots plays no part.
    pub(crate) fn prefer(&mut self, other: Self) {
        let rank = |file: &Self| (file.is_link, file.path.as_os_str().len());
        if (rank(&other), &other.path) < (rank(self), &self.path) {
            *self = other;
        }
    }
}

/// [`walk_paths`], keeping the identity of each file.
pub(crate) fn find_files<P: AsRef<Path>>(
    roots: &[P],
    opts: &WalkOptions,
) -> Result<Vec<FoundFile>> {
    distinct_files(&build_walker(roots, opts)?, opts.follow_symlinks, |path| {
        std::fs::canonicalize(path)
    })
}

/// Run the walk and list each file once, sorted by path.
///
/// `resolve` is called once per root. Below a root no link is followed, so
/// the rest of the path is already resolved. With `follows_links` it is
/// called once per file instead.
pub(crate) fn distinct_files(
    builder: &WalkBuilder,
    follows_links: bool,
    resolve: impl Fn(&Path) -> io::Result<PathBuf>,
) -> Result<Vec<FoundFile>> {
    let mut roots: HashMap<PathBuf, PathBuf> = HashMap::new();
    let mut found: HashMap<PathBuf, FoundFile> = HashMap::new();
    for entry in walk(builder)? {
        let depth = if follows_links { 0 } else { entry.depth() };
        let path = entry.path();
        // `depth` names lie below the root, so neither default is ever taken.
        let root = path.ancestors().nth(depth).unwrap_or(path);
        let below = path.strip_prefix(root).unwrap_or(path);
        if !roots.contains_key(root) {
            roots.insert(root.to_path_buf(), resolve(root).io_ctx(root)?);
        }
        let identity = roots[root].join(below);
        // The walker does not report a link that is itself a root.
        let is_link = entry.path_is_symlink() || (entry.depth() == 0 && path.is_symlink());
        let file = FoundFile { identity, is_link, path: entry.into_path() };
        match found.entry(file.identity.clone()) {
            Entry::Occupied(mut known) => known.get_mut().prefer(file),
            Entry::Vacant(slot) => {
                slot.insert(file);
            }
        }
    }
    let mut files: Vec<FoundFile> = found.into_values().collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// Every regular file the walk turns up, in no order.
///
/// Uses [`ignore::WalkParallel`] so the walk honors the surrounding
/// rayon pool's thread count instead of running single-threaded
/// regardless of `--threads N`.
fn walk(builder: &WalkBuilder) -> Result<Vec<DirEntry>> {
    let collected: Mutex<Vec<DirEntry>> = Mutex::new(Vec::new());
    let first_error: Mutex<Option<ignore::Error>> = Mutex::new(None);

    builder.build_parallel().run(|| {
        Box::new(|result| match result {
            Ok(entry) => {
                if matches!(entry.file_type(), Some(ft) if ft.is_file())
                    && let Ok(mut sink) = collected.lock()
                {
                    sink.push(entry);
                }
                WalkState::Continue
            }
            Err(e) => {
                if let Ok(mut slot) = first_error.lock()
                    && slot.is_none()
                {
                    *slot = Some(e);
                }
                WalkState::Quit
            }
        })
    });

    if let Some(e) = first_error.into_inner().ok().flatten() {
        return Err(Error::Walk(e));
    }
    Ok(collected.into_inner().unwrap_or_default())
}

/// Build the [`WalkBuilder`] for `roots` with `opts` applied.
fn build_walker<P: AsRef<Path>>(roots: &[P], opts: &WalkOptions) -> Result<WalkBuilder> {
    let mut builder = if let Some(first) = roots.first() {
        WalkBuilder::new(first.as_ref())
    } else {
        WalkBuilder::new(".")
    };
    for extra in roots.iter().skip(1) {
        builder.add(extra.as_ref());
    }
    builder
        .hidden(!opts.hidden)
        .ignore(!opts.no_ignore)
        .git_ignore(!opts.no_ignore)
        .git_global(!opts.no_ignore)
        .git_exclude(!opts.no_ignore)
        .require_git(false)
        .parents(!opts.no_ignore)
        .follow_links(opts.follow_symlinks)
        // Honor the surrounding rayon pool's thread count. Falls back
        // to ignore's own default (num_cpus) outside a rayon scope.
        .threads(rayon::current_num_threads().max(1));

    if !opts.types.is_empty() || !opts.types_not.is_empty() {
        let mut tb = TypesBuilder::new();
        tb.add_defaults();
        for t in &opts.types {
            tb.select(t);
        }
        for t in &opts.types_not {
            tb.negate(t);
        }
        builder.types(tb.build()?);
    }

    if !opts.globs.is_empty() {
        let glob_root = roots.first().map(|p| p.as_ref()).unwrap_or_else(|| Path::new("."));
        let mut ob = OverrideBuilder::new(glob_root);
        for g in &opts.globs {
            ob.add(g)?;
        }
        builder.overrides(ob.build()?);
    }

    Ok(builder)
}

#[cfg(test)]
#[path = "walker_tests.rs"]
mod tests;
