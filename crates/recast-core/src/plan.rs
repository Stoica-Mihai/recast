//! End-to-end planning: walk → compile → rewrite → guard → check
//! convergence.
//!
//! [`plan_rewrite`] is the single entry point most callers want. It
//! produces a [`Plan`] describing every file that would change without
//! touching the filesystem; pass the plan to
//! [`crate::apply_changes`] to commit.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use tracing::debug;

use std::os::unix::ffi::OsStrExt;

use crate::batch::{Batch, CoveredFile};
use crate::candidate::ReadLimits;
use crate::digest::{DigestBuilder, PlanDigest};
use crate::error::{Error, Result};
use crate::near_miss::{NearPatterns, Scope};
use crate::pattern::{CompiledPattern, PatternOptions};
use crate::rename::{NamesFound, RenameMap};
#[cfg(feature = "script")]
use crate::rewrite::rewrite_text_scripted;
use crate::rewrite::{label_for_path, rewrite_text, unified_diff};
use crate::scan::Scan;
#[cfg(feature = "script")]
use crate::script::ScriptRewriter;
use crate::skipped::SkippedFiles;
use crate::walker::{WalkOptions, find_files};

/// Knobs controlling a single [`plan_rewrite`] invocation.
///
/// Defaults are tuned for safety-by-default LLM use: `at_least = Some(1)`
/// makes a silent zero-match impossible, `max_bytes = 10 MiB`, and
/// `max_files = 1000` keep runaway pattern matches in check.
#[derive(Debug, Clone)]
pub struct PlanOptions {
    pub pattern_options: PatternOptions,
    pub walk_options: WalkOptions,
    /// Inclusive lower bound on total matches across all files. `None`
    /// disables the guard; `Some(0)` accepts zero-match runs explicitly.
    pub at_least: Option<usize>,
    /// Inclusive upper bound on total matches. `None` = unbounded.
    pub at_most: Option<usize>,
    /// Skip the convergence (idempotency) check. Off by default — a
    /// pattern like `a` → `aa` is rejected so re-runs cannot accidentally
    /// grow the file.
    pub allow_non_convergent: bool,
    /// Skip the post-rewrite syntax-regression guard. Off by default —
    /// a rewrite whose output introduces *new* tree-sitter parse errors
    /// (relative to the pre-image) is rejected. Only files whose
    /// extension maps to a compiled grammar are checked; everything
    /// else passes through unguarded.
    pub allow_syntax_errors: bool,
    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. Off by default, which
    /// refuses the rewrite.
    pub split_hard_links: bool,
    /// Skip any file larger than this many bytes.
    pub max_bytes: u64,
    /// Refuse to plan if more files than this would change.
    pub max_files: usize,
    /// Refuse to read more files than this in one run.
    pub max_scan: usize,
    /// Refuse to plan if a file is skipped that is not binary.
    pub strict: bool,
}

/// The default for `max_files`, for a rewrite and for a search.
pub const DEFAULT_MAX_FILES: usize = 1000;

/// The default for `max_scan`: enough for a large repository, and a stop for
/// a run over a home folder or the whole disk.
pub const DEFAULT_MAX_SCAN: usize = 100_000;

impl Default for PlanOptions {
    fn default() -> Self {
        Self {
            pattern_options: PatternOptions::default(),
            walk_options: WalkOptions::default(),
            at_least: Some(1),
            at_most: None,
            allow_non_convergent: false,
            allow_syntax_errors: false,
            split_hard_links: false,
            max_bytes: 10 * 1024 * 1024,
            max_files: DEFAULT_MAX_FILES,
            max_scan: DEFAULT_MAX_SCAN,
            strict: false,
        }
    }
}

impl PlanOptions {
    pub(crate) fn read_limits(&self) -> ReadLimits {
        ReadLimits { max_bytes: self.max_bytes, max_scan: self.max_scan, strict: self.strict }
    }
}

/// One file's worth of pending rewrite work: the text the planner read,
/// and the text [`crate::apply_changes`] writes.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct FileChange {
    pub path: PathBuf,
    /// The file that is read and written if `path` is a symlink to it.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub link_target: Option<PathBuf>,
    pub matches: usize,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub before: String,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub after: String,
}

impl FileChange {
    /// The file that is written: `path`, or what it links to.
    pub(crate) fn file(&self) -> &Path {
        self.link_target.as_deref().unwrap_or(&self.path)
    }

    /// Render the unified diff. This can cost more than the rewrite did, so
    /// call it only for a diff that is shown.
    pub fn diff(&self) -> String {
        unified_diff(&label_for_path(&self.path), &self.before, &self.after)
    }
}

/// Top-level result classification for a [`Plan`].
///
/// `Changes` — at least one file would be rewritten.
/// `AlreadyApplied` — zero matches across the whole scan, on a run whose
/// `at_least` guard permits zero. Reaching this variant means the caller
/// explicitly asked for a no-op to be acceptable; a zero-match run under
/// the default `at_least = Some(1)` is [`Error::TooFewMatches`] instead.
/// `NothingSearched`: the same, when every file was skipped or there was
/// none, so nobody knows what they hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PlanOutcome {
    Changes,
    AlreadyApplied,
    NothingSearched,
}

/// Output of [`plan_rewrite`]. Pass to [`crate::apply_changes`] to commit.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Plan {
    pub changes: Vec<FileChange>,
    pub total_matches: usize,
    pub files_scanned: usize,
    pub outcome: PlanOutcome,
    /// The names of a rename that are in no file, if others are in some.
    pub unmatched_names: Vec<String>,
    /// The files that were found and could not be searched.
    pub skipped: SkippedFiles,
    /// Binds this plan to the exact tree it was built from. Pass it
    /// back on apply to refuse anything the reviewer did not see.
    #[cfg_attr(feature = "serde", serde(serialize_with = "crate::digest::serialize_hex"))]
    pub digest: PlanDigest,
}

impl Plan {
    /// Write the diff of every change to `out`, in order. Rendering is
    /// parallel, a chunk of files at a time, so the diffs of a large plan
    /// are never all in memory.
    pub fn write_diffs(&self, out: &mut impl Write) -> io::Result<()> {
        const CHUNK_FILES: usize = 128;
        for chunk in self.changes.chunks(CHUNK_FILES) {
            let diffs: Vec<String> = chunk.par_iter().map(FileChange::diff).collect();
            for diff in diffs {
                out.write_all(diff.as_bytes())?;
            }
        }
        Ok(())
    }
}

/// Walk `roots`, compile `pattern`, and produce a [`Plan`] of every file
/// that would change when `replacement` is substituted. Honors the
/// match-count guard, the convergence check, and the file/byte limits in
/// `opts`. No filesystem writes happen here.
pub fn plan_rewrite<P: AsRef<Path>>(
    pattern: &str,
    replacement: &str,
    roots: &[P],
    opts: &PlanOptions,
) -> Result<Plan> {
    let compiled = CompiledPattern::compile(pattern, replacement, &opts.pattern_options)?;
    debug!(pattern, "compiled regex");
    let mut digest = base_digest("regex", opts);
    digest_scope(&mut digest, roots);
    digest.str_field("pattern", pattern);
    digest.str_field("replacement", replacement);

    let non_convergence = if compiled.is_convergent() {
        NonConvergence::Context
    } else {
        NonConvergence::Replacement
    };
    let scan = Scan::new(find_files(roots, &opts.walk_options)?, opts)?;
    let results = scan
        .files()
        .par_iter()
        .map(|file| {
            scan.process(file, |text| {
                let outcome = rewrite_text(&compiled, text)?;
                if outcome.after != text && !opts.allow_non_convergent {
                    let extra = compiled.matcher().count(&outcome.after)?;
                    non_convergence.check(&file.path, extra)?;
                }
                Ok(outcome)
            })
        })
        .collect();
    scan.finish(results, digest, |files| {
        vec![Scope::new(roots, files, NearPatterns::of_pattern(pattern, &opts.pattern_options))]
    })
}

/// Which of the two ways a rewrite can fail to converge, so the error
/// can give advice that fits. `Replacement` is decidable from the
/// pattern alone via [`CompiledPattern::is_convergent`]; `Context` is
/// only observable per file; `Script` is neither, because the
/// replacement is computed at match time.
#[derive(Debug, Clone, Copy)]
enum NonConvergence {
    Replacement,
    Context,
    #[cfg(feature = "script")]
    Script,
}

impl NonConvergence {
    /// Refuse a rewrite of `path` that a second run would match `extra` times.
    fn check(self, path: &Path, extra: usize) -> Result<()> {
        if extra == 0 {
            return Ok(());
        }
        let path = path.to_path_buf();
        Err(match self {
            Self::Replacement => Error::NonConvergentReplacement { path, extra },
            Self::Context => Error::NonConvergentContext { path, extra },
            #[cfg(feature = "script")]
            Self::Script => Error::NonConvergentScript { path, extra },
        })
    }
}

/// Like [`plan_rewrite`] but each match drives a Rhai script callback
/// instead of a static template. The pattern's `replacement` field is
/// ignored.
///
/// Each rayon worker gets its own sandboxed Rhai `Engine` (via
/// [`ScriptRewriter::fresh`]) because `Engine` is `!Sync`; the compiled
/// AST is shared by reference across workers.
#[cfg(feature = "script")]
pub fn plan_rewrite_scripted<P: AsRef<Path>>(
    pattern: &str,
    script: &ScriptRewriter,
    roots: &[P],
    opts: &PlanOptions,
) -> Result<Plan> {
    let compiled = CompiledPattern::compile(pattern, "", &opts.pattern_options)?;
    debug!(pattern, "compiled regex (scripted)");

    // The script body itself decides the output, so a different script
    // must not reuse an approval issued for the old one.
    let mut digest = base_digest("script", opts);
    digest_scope(&mut digest, roots);
    digest.str_field("pattern", pattern);
    digest.field("script", &crate::digest::content_hash(script.source().as_bytes()));

    let scan = Scan::new(find_files(roots, &opts.walk_options)?, opts)?;
    let results = scan
        .files()
        .par_iter()
        .map_init(
            || script.fresh(),
            |worker, file| {
                scan.process(file, |text| {
                    let outcome = rewrite_text_scripted(&compiled, worker, text)?;
                    if outcome.after != text && !opts.allow_non_convergent {
                        let again = rewrite_text_scripted(&compiled, worker, &outcome.after)?;
                        let extra = if again.after == outcome.after { 0 } else { again.matches };
                        NonConvergence::Script.check(&file.path, extra)?;
                    }
                    Ok(outcome)
                })
            },
        )
        .collect();
    scan.finish(results, digest, |files| {
        vec![Scope::new(roots, files, NearPatterns::of_pattern(pattern, &opts.pattern_options))]
    })
}

/// Apply a [`RenameMap`] in a single traversal.
///
/// Every rename lands in one pass, so dependent renames can't feed each
/// other: `Foo -> Bar` and `Bar -> Baz` together leave the original
/// `Foo` as `Bar` and the original `Bar` as `Baz`, where the same two
/// rewrites run as separate invocations would collapse both to `Baz`.
/// The map's stability is checked when it is built, so no per-file
/// convergence probe runs here.
pub fn plan_rename<P: AsRef<Path>>(
    map: &RenameMap,
    roots: &[P],
    opts: &PlanOptions,
) -> Result<Plan> {
    let mut digest = base_digest("rename", opts);
    digest_scope(&mut digest, roots);
    for (old, new) in map.pairs() {
        digest.str_field("rename_old", old);
        digest.str_field("rename_new", new);
    }

    let scan = Scan::new(find_files(roots, &opts.walk_options)?, opts)?;
    let found = NamesFound::default();
    let results = scan
        .files()
        .par_iter()
        .map(|file| scan.process(file, |text| Ok(map.rewrite_noting(text, &found))))
        .collect();
    let mut plan = scan.finish(results, digest, |files| {
        vec![Scope::new(roots, files, NearPatterns::of_rename(map))]
    })?;
    if plan.total_matches > 0 {
        plan.unmatched_names = map.names_not_in(&found);
    }
    Ok(plan)
}

/// Plan a scoped rename batch: one traversal of the union of every
/// rule's scope, one snapshot per file, one approval digest.
///
/// Each file is read once and shown to every rule that claims it, so no
/// rule ever sees another's output and the batch is order-independent.
pub fn plan_batch(batch: &Batch, opts: &PlanOptions) -> Result<Plan> {
    let mut digest = base_digest("batch", opts);
    let all_scopes: Vec<PathBuf> =
        batch.rules().iter().flat_map(|r| r.paths.iter().cloned()).collect();
    digest_scope(&mut digest, &all_scopes);
    for (index, rule) in batch.rules().iter().enumerate() {
        digest.field("rule", &(index as u64).to_le_bytes());
        for path in &rule.paths {
            digest.field("scope", path.as_os_str().as_bytes());
        }
        for (old, new) in rule.map.pairs() {
            digest.str_field("rename_old", old);
            digest.str_field("rename_new", new);
        }
    }

    let scan = Scan::new(batch.find_files(&opts.walk_options)?, opts)?;
    let counts = batch.counts();
    let results = scan
        .files()
        .par_iter()
        .map(|CoveredFile { file, rules }| {
            scan.process(file, |text| batch.rewrite_file(&file.path, rules, text, &counts))
        })
        .collect();
    let parts = batch.part_counts(&counts, opts);
    scan.finish_parts(results, digest, &parts, |files| batch.scopes(files))
}

/// Fold the scope into a digest: the root arguments as given, and the
/// workspace they resolve into.
///
/// The candidate inventory alone is not enough. Two different scopes
/// can enumerate the same files today and diverge tomorrow, and an
/// approval is for an invocation, not just for a file list.
pub(crate) fn digest_scope<P: AsRef<Path>>(d: &mut DigestBuilder, roots: &[P]) {
    let owned: Vec<PathBuf> = roots.iter().map(|r| r.as_ref().to_path_buf()).collect();
    d.field("roots", &(owned.len() as u64).to_le_bytes());
    for root in &owned {
        d.field("root", root.as_os_str().as_bytes());
    }
    d.field("workspace", crate::lockfile::workspace_root(&owned).as_os_str().as_bytes());
}

/// Seed a digest with everything about the invocation that decides what
/// gets written — mode, matching options, walk filters, guards. Scope
/// goes in via [`digest_scope`]; the candidate inventory is folded in
/// later, by [`Scan::finish`].
pub(crate) fn base_digest(mode: &str, opts: &PlanOptions) -> DigestBuilder {
    let mut d = DigestBuilder::new();
    d.str_field("mode", mode);

    let p = &opts.pattern_options;
    d.bool_field("literal", p.literal);
    d.bool_field("word", p.word);
    d.bool_field("ignore_case", p.ignore_case);
    d.bool_field("single_line", p.single_line);

    d.bool_field("allow_non_convergent", opts.allow_non_convergent);
    d.bool_field("allow_syntax_errors", opts.allow_syntax_errors);
    d.bool_field("split_hard_links", opts.split_hard_links);
    d.opt_usize_field("at_least", opts.at_least);
    d.opt_usize_field("at_most", opts.at_most);
    d.field("max_bytes", &opts.max_bytes.to_le_bytes());
    d.opt_usize_field("max_files", Some(opts.max_files));
    d.opt_usize_field("max_scan", Some(opts.max_scan));
    d.bool_field("strict", opts.strict);

    let w = &opts.walk_options;
    d.bool_field("hidden", w.hidden);
    d.bool_field("no_ignore", w.no_ignore);
    d.bool_field("follow_symlinks", w.follow_symlinks);
    for t in &w.types {
        d.str_field("type", t);
    }
    for t in &w.types_not {
        d.str_field("type_not", t);
    }
    for g in &w.globs {
        d.str_field("glob", g);
    }
    d
}

/// Enforce the `--at-least` / `--at-most` match-count guard. Returns
/// [`Error::TooFewMatches`] / [`Error::TooManyMatches`] when the
/// guard is violated; both variants map to the
/// `EXIT_GUARD_VIOLATED` (2) exit code at the binary boundary.
pub fn check_match_counts(
    found: usize,
    at_least: Option<usize>,
    at_most: Option<usize>,
) -> Result<()> {
    if let Some(min) = at_least
        && found < min
    {
        return Err(Error::TooFewMatches {
            found,
            required: min,
            near_misses: Box::default(),
            skipped: Box::default(),
        });
    }
    if let Some(max) = at_most
        && found > max
    {
        return Err(Error::TooManyMatches { found, allowed: max });
    }
    Ok(())
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
