//! File-system enumeration honoring `.gitignore`, `--type`, and `-g`.
//!
//! Thin wrapper around the `ignore` crate's `WalkBuilder` with the
//! ripgrep-equivalent defaults (`.gitignore` respected, hidden files
//! excluded, symlinks not followed). Globs use the override engine so
//! `!pattern` works as a per-invocation exclude. No walk enters `.git`,
//! `.hg`, `.jj` or `.svn`, whatever the filters, unless a root names it.
//!
//! ## Symlinks
//!
//! By default a symlink below a root is passed over: neither the link nor
//! its target is visited, so that it cannot lead a rewrite out of the root.
//!
//! With `follow_symlinks` the walk goes on to the target, also outside the
//! root, and still honors `.gitignore` along the way. A link without a target
//! and a cycle of links are reported like a folder that cannot be opened.
//!
//! A link that is itself a root is always resolved. Whichever way a link was
//! found, a rewrite goes to its target, and the link stays a link.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ignore::overrides::{Override, OverrideBuilder};
use ignore::types::{Types, TypesBuilder};
use ignore::{DirEntry, Match, WalkBuilder, WalkState};
use rayon::prelude::*;

use crate::allowed_roots::AllowedRoots;
use crate::error::{Error, IoCtx, Result};
use crate::left_out::{no_file_matches, with_folders_above};
use crate::lockfile::is_version_control;
use crate::roots::Roots;
use crate::sibling::{SiblingType, leftover_at};
use crate::skipped::SkippedFile;

/// Filters applied while walking `roots`.
///
/// `types` and `types_not` use the same shorthand vocabulary as ripgrep
/// (`rust`, `js`, `py`, `markdown`, ...). `globs` accept ripgrep-style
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
    /// Only the files of this language, and those that one of `globs` includes.
    pub language: Option<LanguageFiles>,
    /// A path or a followed link that leads out of these ends the walk.
    pub allowed_roots: AllowedRoots,
}

/// A language and the extensions of its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageFiles {
    pub name: &'static str,
    pub extensions: &'static [&'static str],
}

impl LanguageFiles {
    fn holds(&self, path: &Path) -> bool {
        path.extension().is_some_and(|given| self.extensions.iter().any(|known| given == *known))
    }
}

/// Enumerate every regular file under `roots` honoring `opts`, sorted. A root
/// is a file, a folder or a glob such as `src/**/*.rs`.
/// Directories, symlinks (unless `follow_symlinks` is set), and anything
/// filtered out by ignore / globs / types are skipped.
///
/// A file that several roots reach is listed once: as a real path rather
/// than a link, then by its shortest spelling. Two hard links are two files.
pub fn walk_paths<P: AsRef<Path>>(roots: &[P], opts: &WalkOptions) -> Result<Vec<PathBuf>> {
    let files = find_files(roots, opts)?.all_readable()?;
    Ok(files.into_iter().map(|file| file.path).collect())
}

/// A file as the caller spelled it, and what tells it from other files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FoundFile {
    pub path: PathBuf,
    /// The path with every link and `..` resolved. Two hard links differ.
    pub identity: PathBuf,
    /// The caller gave the path of this file, not only a folder above it.
    pub is_named: bool,
    is_link: bool,
}

impl FoundFile {
    pub(crate) fn below_root(path: PathBuf, identity: PathBuf) -> Self {
        Self { path, identity, is_named: false, is_link: false }
    }

    /// The file that `path` leads to if it is a symlink.
    pub(crate) fn link_target(&self) -> Option<PathBuf> {
        self.is_link.then(|| self.identity.clone())
    }

    /// Take the path of `other`, the same file, if it is the better one to
    /// show and write: a real path before a link, then the shorter one, then
    /// the first in sort order. The order of the roots plays no part.
    pub(crate) fn prefer(&mut self, other: Self) {
        let is_named = self.is_named || other.is_named;
        let rank = |file: &Self| (file.is_link, file.path.as_os_str().len());
        if (rank(&other), &other.path) < (rank(self), &self.path) {
            *self = other;
        }
        self.is_named = is_named;
    }
}

/// A folder or a link below a root that the walk could not open.
#[derive(Debug)]
pub(crate) struct Unreadable {
    pub path: PathBuf,
    pub error: ignore::Error,
}

/// The result of a walk.
#[derive(Debug)]
pub(crate) struct Found<F = FoundFile> {
    pub files: Vec<F>,
    /// By identity, so that each is listed once.
    pub unreadable: BTreeMap<PathBuf, Unreadable>,
}

impl<F> Found<F> {
    /// The files, or an error if the walk could not open everything.
    pub(crate) fn all_readable(self) -> Result<Vec<F>> {
        match self.unreadable.into_values().next() {
            Some(entry) => Err(Error::Walk(entry.error)),
            None => Ok(self.files),
        }
    }

    /// Take out what the walk could not open, as entries of the report.
    pub(crate) fn take_skipped(&mut self) -> Result<Vec<SkippedFile>> {
        let entries = std::mem::take(&mut self.unreadable).into_values();
        entries.map(|entry| SkippedFile::from_error(&entry.path, entry.error.into())).collect()
    }
}

impl Found {
    /// The results of several walks as one, with each file once.
    fn merge(mut all: Vec<Self>) -> Self {
        if all.len() == 1 {
            return all.remove(0);
        }
        let mut files = HashMap::new();
        let mut unreadable = BTreeMap::new();
        for found in all {
            found.files.into_iter().for_each(|file| insert_or_prefer(&mut files, file));
            for (identity, entry) in found.unreadable {
                unreadable.entry(identity).or_insert(entry);
            }
        }
        Self { files: sorted_by_path(files), unreadable }
    }

    fn show_paths(&mut self, shown: impl Fn(PathBuf) -> PathBuf) {
        let files = self.files.iter_mut().map(|file| &mut file.path);
        let unreadable = self.unreadable.values_mut().map(|entry| &mut entry.path);
        for path in files.chain(unreadable) {
            *path = shown(std::mem::take(path));
        }
    }
}

/// [`walk_paths`], keeping the identity of each file and going on past a
/// folder that cannot be opened. A root has to be readable, and a glob has to
/// lead to a file.
pub(crate) fn find_files<P: AsRef<Path>>(typed: &[P], opts: &WalkOptions) -> Result<Found> {
    let walks = Roots::split(typed, opts)?;
    walks
        .iter()
        .flat_map(|roots| &roots.paths)
        .try_for_each(|path| opts.allowed_roots.check(path))?;
    // Starting every thread for each small folder takes longer than the walk.
    let threads = rayon::current_num_threads().div_ceil(walks.len().max(1));
    let all: Vec<Result<Found>> =
        walks.par_iter().map(|roots| find_below(roots, opts, threads)).collect();
    // The first error in the order of the walks, whichever ended first.
    Ok(Found::merge(all.into_iter().collect::<Result<_>>()?))
}

fn find_below(roots: &Roots, opts: &WalkOptions, threads: usize) -> Result<Found> {
    let mut walk = Walk::filtered(roots, opts)?;
    walk.builder.threads(threads);
    let mut found = distinct_files(&walk, |path| std::fs::canonicalize(path))?;
    if let Some(glob) = &roots.glob {
        // The walk reports a link without a target before it asks the glob.
        found.unreadable.retain(|_, entry| roots.admits(&entry.path, true));
        if found.files.is_empty() && found.unreadable.is_empty() {
            return Err(no_file_matches(&glob.typed, roots, opts));
        }
        found.show_paths(|path| glob.shown(path));
    }
    Ok(found)
}

/// How many files a walk over `roots`, which found none of the language in
/// `opts`, finds without it.
pub(crate) fn count_other_types(roots: &Roots, opts: &WalkOptions) -> usize {
    if opts.language.is_none() {
        return 0;
    }
    let opts = WalkOptions { language: None, ..opts.clone() };
    let found = Walk::filtered(roots, &opts)
        .and_then(|walk| distinct_files(&walk, |path| std::fs::canonicalize(path)));
    // This is for a hint after a run that has failed.
    found.map_or(0, |found| found.files.len())
}

/// Those of `files` that a walk over `roots` with `opts` finds. It enters no
/// other folder than the ones above them.
pub(crate) fn find_among(roots: &Roots, opts: &WalkOptions, files: &[&FoundFile]) -> Result<Found> {
    let mut walk = Walk::filtered(roots, opts)?;
    let wanted: HashSet<PathBuf> = with_folders_above(files.iter().map(|file| file.path.as_path()))
        .into_iter()
        .map(Path::to_path_buf)
        .collect();
    walk.builder.filter_entry(move |entry| wanted.contains(entry.path()));
    distinct_files(&walk, |path| std::fs::canonicalize(path))
}

/// Run the walk and list each file once, sorted by path.
///
/// `resolve` is called once per root. Below a root no link is followed, so
/// the rest of the path is already resolved. A walk that follows links
/// calls it once per file instead.
pub(crate) fn distinct_files(
    walk: &Walk,
    resolve: impl Fn(&Path) -> io::Result<PathBuf>,
) -> Result<Found> {
    let follows_links = walk.follows_links;
    let mut roots: HashMap<PathBuf, PathBuf> = HashMap::new();
    let mut found: HashMap<PathBuf, FoundFile> = HashMap::new();
    let (entries, errors) = walk.run()?;
    for entry in entries {
        let depth = if follows_links { 0 } else { entry.depth() };
        let is_named = entry.depth() == 0;
        let path = entry.path();
        // `depth` names lie below the root, so neither default is ever taken.
        let root = path.ancestors().nth(depth).unwrap_or(path);
        let below = path.strip_prefix(root).unwrap_or(path);
        if !roots.contains_key(root) {
            let resolved = match resolve(root) {
                // Reading this file is going to fail and report why.
                Err(_) if !is_named && follows_links => root.to_path_buf(),
                resolved => resolved.io_ctx(root)?,
            };
            roots.insert(root.to_path_buf(), resolved);
        }
        // Joining nothing would add a `/`, and no file has such a name.
        let is_root = below.as_os_str().is_empty();
        let identity = if is_root { roots[root].clone() } else { roots[root].join(below) };
        // The walker does not report a link that is itself a root.
        let is_link = entry.path_is_symlink() || (is_named && path.is_symlink());
        let file = FoundFile { identity, is_named, is_link, path: entry.into_path() };
        if leftover_at(&file.identity).is_none() {
            insert_or_prefer(&mut found, file);
        } else if is_named {
            return Err(apply_leftover(file));
        }
    }
    let files = sorted_by_path(found);

    let mut unreadable = BTreeMap::new();
    for error in errors {
        // Only errors with a path are collected.
        let Some(path) = path_of(&error).map(Path::to_path_buf) else { continue };
        // A link without a target has no other path than its own.
        let identity = resolve(&path).unwrap_or_else(|_| path.clone());
        unreadable.entry(identity).or_insert(Unreadable { path, error });
    }
    Ok(Found { files, unreadable })
}

/// The error for a path that names what an apply left.
fn apply_leftover(file: FoundFile) -> Error {
    // Moving a link would not move the backup.
    let path = if file.is_link { file.identity } else { file.path };
    let original = match leftover_at(&path) {
        Some((SiblingType::Backup, original)) => Some(original),
        _ => None,
    };
    Error::ApplyLeftover { path, original }
}

fn insert_or_prefer(files: &mut HashMap<PathBuf, FoundFile>, file: FoundFile) {
    match files.entry(file.identity.clone()) {
        Entry::Occupied(mut known) => known.get_mut().prefer(file),
        Entry::Vacant(slot) => {
            slot.insert(file);
        }
    }
}

fn sorted_by_path(files: HashMap<PathBuf, FoundFile>) -> Vec<FoundFile> {
    let mut files: Vec<FoundFile> = files.into_values().collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// The path that an error of the walk is about.
fn path_of(error: &ignore::Error) -> Option<&Path> {
    match error {
        ignore::Error::WithPath { path, .. } => Some(path),
        ignore::Error::WithDepth { err, .. } => path_of(err),
        _ => None,
    }
}

/// Whether `entry` is where the walk would enter the data of version
/// control: `.git` and the like, as a folder or as the file that a worktree
/// has, or a link into one. Rewriting them breaks the repository. A root is
/// a path the caller named, and is always entered.
fn enters_version_control(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    if is_version_control(entry.file_name()) {
        return true;
    }
    let is_inside = |path: &Path| {
        // A link without a target is reported when the walk opens it.
        std::fs::canonicalize(path).is_ok_and(|path| path.iter().any(is_version_control))
    };
    is_followed_link(entry)
        && is_inside(entry.path())
        && !entry.path().parent().is_some_and(is_inside)
}

/// Whether the walk goes on to the target of the link `entry`.
fn is_followed_link(entry: &DirEntry) -> bool {
    entry.path_is_symlink() && !entry.file_type().is_some_and(|file| file.is_symlink())
}

/// Lock `mutex`, also after a thread that held it panicked. Each holds a list
/// that is whole after every step.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A walk that is set up and has not run yet.
pub(crate) struct Walk {
    builder: WalkBuilder,
    roots: HashSet<PathBuf>,
    follows_links: bool,
    /// The error for each followed link that leads out of the allowed roots.
    leading_out: Arc<Mutex<BTreeMap<PathBuf, Error>>>,
}

impl Walk {
    /// Whether the walk goes on past `error`: something below a root could
    /// not be opened. A root itself has to be readable.
    fn goes_on_past(&self, error: &ignore::Error) -> bool {
        error.is_io() && path_of(error).is_some_and(|path| !self.roots.contains(path))
    }

    /// Every regular file the walk turns up and every entry below a root
    /// that it could not open, both in no order.
    ///
    /// Uses [`ignore::WalkParallel`] so the walk honors the surrounding
    /// rayon pool's thread count instead of running single-threaded
    /// regardless of `--threads N`.
    fn run(&self) -> Result<(Vec<DirEntry>, Vec<ignore::Error>)> {
        let collected: Mutex<Vec<DirEntry>> = Mutex::new(Vec::new());
        let unreadable: Mutex<Vec<ignore::Error>> = Mutex::new(Vec::new());
        let first_error: Mutex<Option<ignore::Error>> = Mutex::new(None);

        self.builder.build_parallel().run(|| {
            Box::new(|result| match result {
                Ok(entry) => {
                    if entry.file_type().is_some_and(|file| file.is_file()) {
                        locked(&collected).push(entry);
                    }
                    WalkState::Continue
                }
                Err(e) if self.goes_on_past(&e) => {
                    locked(&unreadable).push(e);
                    WalkState::Continue
                }
                Err(e) => {
                    locked(&first_error).get_or_insert(e);
                    WalkState::Quit
                }
            })
        });

        if let Some((_, error)) = locked(&self.leading_out).pop_first() {
            return Err(error);
        }
        if let Some(e) = locked(&first_error).take() {
            return Err(Error::Walk(e));
        }
        Ok((std::mem::take(&mut *locked(&collected)), std::mem::take(&mut *locked(&unreadable))))
    }

    /// Walk everything below `roots`, or below the current folder if there
    /// are none, with `opts` applied. The data of version control is always
    /// left out.
    fn filtered(roots: &Roots, opts: &WalkOptions) -> Result<Self> {
        let first = roots.paths.first().map_or(Path::new("."), PathBuf::as_path);
        let mut builder = WalkBuilder::new(first);
        for extra in roots.paths.iter().skip(1) {
            builder.add(extra);
        }
        let named = roots.paths.iter().cloned().collect();
        builder
            // Honor the surrounding rayon pool's thread count. Falls back
            // to ignore's own default (num_cpus) outside a rayon scope.
            .threads(rayon::current_num_threads().max(1))
            .hidden(!opts.hidden)
            .ignore(!opts.no_ignore)
            .git_ignore(!opts.no_ignore)
            .git_global(!opts.no_ignore)
            .git_exclude(!opts.no_ignore)
            .require_git(false)
            .parents(!opts.no_ignore)
            .follow_links(opts.follow_symlinks);

        let names = NameFilter::new(roots, opts)?;
        builder.overrides(names.globs.clone()).types(names.types.clone());
        let leading_out = Arc::new(Mutex::new(BTreeMap::new()));
        let (allowed_roots, refused) = (opts.allowed_roots.clone(), Arc::clone(&leading_out));
        builder.filter_entry(move |entry| {
            let is_dir = entry.file_type().is_some_and(|file| file.is_dir());
            let is_meant = !enters_version_control(entry)
                && (entry.depth() == 0 || names.admits(entry.path(), is_dir));
            if is_meant
                && is_followed_link(entry)
                && let Err(error) = allowed_roots.check(entry.path())
            {
                locked(&refused).insert(entry.path().to_path_buf(), error);
                return false;
            }
            is_meant
        });
        Ok(Self { builder, roots: named, follows_links: opts.follow_symlinks, leading_out })
    }
}

/// What decides by the name alone: a glob in place of a path, and the globs
/// and file types of [`WalkOptions`].
pub(crate) struct NameFilter {
    roots: Roots,
    globs: Override,
    types: Types,
    language: Option<LanguageFiles>,
}

impl NameFilter {
    pub(crate) fn new(roots: &Roots, opts: &WalkOptions) -> Result<Self> {
        let mut types = TypesBuilder::new();
        // Defining the known types takes most of the time of a small walk.
        if !(opts.types.is_empty() && opts.types_not.is_empty()) {
            types.add_defaults();
        }
        for name in &opts.types {
            types.select(name);
        }
        for name in &opts.types_not {
            types.negate(name);
        }
        let first = roots.paths.first().map_or(Path::new("."), AsRef::as_ref);
        let mut globs = OverrideBuilder::new(first);
        for glob in &opts.globs {
            globs.add(glob)?;
        }
        Ok(Self {
            roots: roots.clone(),
            globs: globs.build()?,
            types: types.build()?,
            language: opts.language,
        })
    }

    /// Whether the glob in place of a path and the language let `path` through.
    /// A type of the `ignore` crate would bring in the hidden files that it
    /// matches, so the language is not one.
    fn admits(&self, path: &Path, is_dir: bool) -> bool {
        self.roots.admits(path, is_dir)
            && (is_dir
                || self.language.is_none_or(|language| language.holds(path))
                || self.globs.matched(path, is_dir).is_whitelist())
    }

    /// Whether a walk leaves out `path` for its name. The order is that of
    /// `Ignore::matched` in the `ignore` crate: a glob decides before a type.
    pub(crate) fn excludes(&self, path: &Path, is_dir: bool) -> bool {
        if !self.admits(path, is_dir) {
            return true;
        }
        let path = path.strip_prefix(".").unwrap_or(path);
        match self.globs.matched(path, is_dir) {
            Match::Ignore(_) => true,
            Match::Whitelist(_) => false,
            Match::None => self.types.matched(path, is_dir).is_ignore(),
        }
    }
}

#[cfg(test)]
#[path = "walker_tests.rs"]
mod tests;
