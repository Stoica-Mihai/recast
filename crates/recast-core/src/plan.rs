//! End-to-end planning: walk → compile → rewrite → guard → check
//! convergence.
//!
//! [`plan_rewrite`] is the single entry point most callers want. It
//! produces a [`Plan`] describing every file that would change without
//! touching the filesystem; pass the plan to
//! [`crate::apply_changes`] to commit.

use std::fs::{self, Permissions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use tracing::{debug, trace};

use std::os::unix::ffi::OsStrExt;

use crate::batch::Batch;
use crate::digest::{DigestBuilder, PlanDigest};
use crate::error::{Error, IoCtx, Result};
use crate::pattern::{CompiledPattern, PatternOptions};
use crate::rename::RenameMap;
#[cfg(feature = "script")]
use crate::rewrite::rewrite_text_scripted;
use crate::rewrite::{RewriteOutcome, label_for_path, rewrite_text, unified_diff};
#[cfg(feature = "script")]
use crate::script::ScriptRewriter;
use crate::walker::{WalkOptions, walk_paths};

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
    /// Refuse to read any file larger than this many bytes.
    pub max_bytes: u64,
    /// Refuse to plan if the walk turns up more files than this.
    pub max_files: usize,
}

impl Default for PlanOptions {
    fn default() -> Self {
        Self {
            pattern_options: PatternOptions::default(),
            walk_options: WalkOptions::default(),
            at_least: Some(1),
            at_most: None,
            allow_non_convergent: false,
            allow_syntax_errors: false,
            max_bytes: 10 * 1024 * 1024,
            max_files: 1000,
        }
    }
}

/// One file's worth of pending rewrite work: the text the planner read,
/// and the text [`crate::apply_changes`] writes. `permissions` comes from
/// the planner's own metadata read, so the commit does not repeat it.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct FileChange {
    pub path: PathBuf,
    pub matches: usize,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub before: String,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub after: String,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub permissions: Option<Permissions>,
}

impl FileChange {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum PlanOutcome {
    Changes,
    AlreadyApplied,
}

/// Output of [`plan_rewrite`]. Pass to [`crate::apply_changes`] to commit.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Plan {
    pub changes: Vec<FileChange>,
    pub total_matches: usize,
    pub files_scanned: usize,
    pub outcome: PlanOutcome,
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
    let files = scan(roots, opts)?;
    let files_scanned = files.len();

    let mut digest = base_digest("regex", opts);
    digest_scope(&mut digest, roots);
    digest.str_field("pattern", pattern);
    digest.str_field("replacement", replacement);

    let non_convergence = if compiled.is_convergent() {
        NonConvergence::Context
    } else {
        NonConvergence::Replacement
    };
    let results: Vec<Result<Scanned>> = files
        .par_iter()
        .map(|path| {
            process_one(
                &compiled,
                path,
                opts,
                |p: &CompiledPattern, s: &str| Ok(rewrite_text(p, s)),
                Some((regex_convergence_check, non_convergence)),
            )
        })
        .collect();
    let scanned = collect_scanned(results)?;
    finalize_plan(scanned, files_scanned, opts, digest)
}

fn regex_convergence_check(pattern: &CompiledPattern, after: &str) -> Result<usize> {
    Ok(pattern.regex().find_iter(after).count())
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
    Script,
}

impl NonConvergence {
    fn error(self, path: &Path, extra: usize) -> Error {
        let path = path.to_path_buf();
        match self {
            Self::Replacement => Error::NonConvergentReplacement { path, extra },
            Self::Context => Error::NonConvergentContext { path, extra },
            Self::Script => Error::NonConvergentScript { path, extra },
        }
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
    let files = scan(roots, opts)?;
    let files_scanned = files.len();

    // The script body itself decides the output, so a different script
    // must not reuse an approval issued for the old one.
    let mut digest = base_digest("script", opts);
    digest_scope(&mut digest, roots);
    digest.str_field("pattern", pattern);
    digest.field("script", &crate::digest::content_hash(script.source().as_bytes()));

    let results: Vec<Result<Scanned>> = files
        .par_iter()
        .map_init(
            || script.fresh(),
            |worker, path| {
                let rewrite = |p: &CompiledPattern, s: &str| rewrite_text_scripted(p, worker, s);
                let converge = |p: &CompiledPattern, s: &str| -> Result<usize> {
                    let outcome = rewrite_text_scripted(p, worker, s)?;
                    Ok(if outcome.after != s { outcome.matches } else { 0 })
                };
                process_one(
                    &compiled,
                    path,
                    opts,
                    rewrite,
                    Some((converge, NonConvergence::Script)),
                )
            },
        )
        .collect();
    let scanned = collect_scanned(results)?;
    finalize_plan(scanned, files_scanned, opts, digest)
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
    let files = scan(roots, opts)?;
    let files_scanned = files.len();

    let mut digest = base_digest("rename", opts);
    digest_scope(&mut digest, roots);
    for (old, new) in map.pairs() {
        digest.str_field("rename_old", old);
        digest.str_field("rename_new", new);
    }

    let results: Vec<Result<Scanned>> = files
        .par_iter()
        .map(|path| {
            process_one(
                map,
                path,
                opts,
                |m: &RenameMap, s: &str| Ok(m.rewrite(s)),
                None::<(fn(&RenameMap, &str) -> Result<usize>, NonConvergence)>,
            )
        })
        .collect();
    finalize_plan(collect_scanned(results)?, files_scanned, opts, digest)
}

/// Plan a scoped rename batch: one traversal of the union of every
/// rule's scope, one snapshot per file, one approval digest.
///
/// Each file is read once and shown to every rule that claims it, so no
/// rule ever sees another's output and the batch is order-independent.
pub fn plan_batch(batch: &Batch, opts: &PlanOptions) -> Result<Plan> {
    let files = batch.find_files(&opts.walk_options)?;
    debug!(files_scanned = files.len(), "walk completed");
    if files.len() > opts.max_files {
        return Err(Error::TooManyFiles { count: files.len(), limit: opts.max_files });
    }
    let files_scanned = files.len();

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

    let results: Vec<Result<Scanned>> = files
        .par_iter()
        .map(|file| {
            process_one(
                batch,
                &file.path,
                opts,
                |b: &Batch, s: &str| b.rewrite_file(file, s),
                None::<(fn(&Batch, &str) -> Result<usize>, NonConvergence)>,
            )
        })
        .collect();
    finalize_plan(collect_scanned(results)?, files_scanned, opts, digest)
}

fn scan<P: AsRef<Path>>(roots: &[P], opts: &PlanOptions) -> Result<Vec<PathBuf>> {
    let files = walk_paths(roots, &opts.walk_options)?;
    debug!(files_scanned = files.len(), "walk completed");
    if files.len() > opts.max_files {
        return Err(Error::TooManyFiles { count: files.len(), limit: opts.max_files });
    }
    Ok(files)
}

pub(crate) fn collect_scanned(results: Vec<Result<Scanned>>) -> Result<Vec<Scanned>> {
    results.into_iter().collect()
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
/// later, by [`finalize_plan`].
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
    d.opt_usize_field("at_least", opts.at_least);
    d.opt_usize_field("at_most", opts.at_most);
    d.field("max_bytes", &opts.max_bytes.to_le_bytes());
    d.opt_usize_field("max_files", Some(opts.max_files));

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

/// Fold per-file results into a [`Plan`]. The match-count guard runs
/// before the zero-match classification, so a pattern that matched
/// nothing is a [`Error::TooFewMatches`] violation unless the caller
/// opted in with `at_least = Some(0)` or disabled the guard with `None`.
/// Shared by the regex, scripted, and structural pipelines.
pub(crate) fn finalize_plan(
    mut scanned: Vec<Scanned>,
    files_scanned: usize,
    opts: &PlanOptions,
    mut digest: DigestBuilder,
) -> Result<Plan> {
    // Every candidate goes in, matched or not, in a stable order. A
    // file that matched nothing at preview time and gains a match later
    // is the case that a changed-files-only digest would wave through,
    // and it is the one that never appeared in the reviewed diff.
    scanned.sort_by(|a, b| a.path.cmp(&b.path));
    digest.field("candidates", &(scanned.len() as u64).to_le_bytes());
    for candidate in &scanned {
        digest.field("path", candidate.path.as_os_str().as_bytes());
        digest.field("content", &candidate.content);
    }
    let digest = digest.finish();

    let changes: Vec<FileChange> = scanned.into_iter().filter_map(|s| s.change).collect();
    let total_matches: usize = changes.iter().map(|c| c.matches).sum();
    debug!(files_changed = changes.len(), total_matches, %digest, "rewrite plan ready");

    check_match_counts(total_matches, opts.at_least, opts.at_most)?;

    if total_matches == 0 {
        debug!("already applied (zero matches, permitted by the guard)");
        return Ok(Plan {
            changes: Vec::new(),
            total_matches: 0,
            files_scanned,
            outcome: PlanOutcome::AlreadyApplied,
            digest,
        });
    }

    Ok(Plan { changes, total_matches, files_scanned, outcome: PlanOutcome::Changes, digest })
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
        return Err(Error::TooFewMatches { found, required: min });
    }
    if let Some(max) = at_most
        && found > max
    {
        return Err(Error::TooManyMatches { found, allowed: max });
    }
    Ok(())
}

/// Per-file rewrite shared by the regex, scripted, and rename
/// pipelines. `convergence` is `None` only where the rewrite's safety
/// was established before the walk — a [`RenameMap`] validates its own
/// stability at construction, and a per-file idempotency probe would
/// reject exactly the swaps and chains that mode exists to allow.
/// One candidate the walk turned up, with the hash of exactly the bytes
/// the planner read. The digest is built from these, and the post-image
/// in `change` comes from that same read — validating one read and
/// writing from another would leave the gap the digest exists to close.
pub(crate) struct Scanned {
    pub path: PathBuf,
    pub content: [u8; 32],
    pub change: Option<FileChange>,
}

impl Scanned {
    fn untouched(path: &Path, content: [u8; 32]) -> Self {
        Self { path: path.to_path_buf(), content, change: None }
    }
}

fn process_one<P, R, C>(
    pattern: &P,
    path: &Path,
    opts: &PlanOptions,
    rewrite: R,
    convergence: Option<(C, NonConvergence)>,
) -> Result<Scanned>
where
    R: Fn(&P, &str) -> Result<RewriteOutcome>,
    C: Fn(&P, &str) -> Result<usize>,
{
    let (before, permissions, content) = match read_candidate(path, opts.max_bytes)? {
        Candidate::Text { text, permissions, content } => (text, permissions, content),
        Candidate::Binary { content } => return Ok(Scanned::untouched(path, content)),
    };

    let outcome = rewrite(pattern, &before)?;
    if outcome.matches == 0 || outcome.after == before {
        return Ok(Scanned::untouched(path, content));
    }
    trace!(path = %path.display(), matches = outcome.matches, "file would change");

    if let Some((check, cause)) = convergence.as_ref()
        && !opts.allow_non_convergent
    {
        let extra = check(pattern, &outcome.after)?;
        if extra > 0 {
            return Err(cause.error(path, extra));
        }
    }

    #[cfg(any(
        feature = "lang-rust",
        feature = "lang-ts",
        feature = "lang-js",
        feature = "lang-python",
    ))]
    if !opts.allow_syntax_errors {
        crate::structural::guard_syntax(path, &before, &outcome.after)?;
    }

    Ok(Scanned {
        path: path.to_path_buf(),
        content,
        change: Some(FileChange {
            path: path.to_path_buf(),
            matches: outcome.matches,
            before,
            after: outcome.after,
            permissions: Some(permissions),
        }),
    })
}

/// Read a candidate file, enforce the per-file byte limit, and yield
/// `None` for paths whose contents aren't valid UTF-8 (binary skip).
/// Returns the file contents alongside the permissions captured from
/// the same metadata call so the commit phase doesn't have to stat the
/// file again. Shared by the regex and structural pipelines.
pub(crate) fn read_candidate(path: &Path, max_bytes: u64) -> Result<Candidate> {
    let metadata = fs::metadata(path).io_ctx(path)?;
    if metadata.len() > max_bytes {
        return Err(Error::FileTooLarge {
            path: path.to_path_buf(),
            size: metadata.len(),
            limit: max_bytes,
        });
    }
    let permissions = metadata.permissions();
    // Read the bytes once and hash those bytes. Hashing after a UTF-8
    // conversion would leave non-text candidates with no content in the
    // digest at all, so editing one would not invalidate an approval.
    let bytes = fs::read(path).io_ctx(path)?;
    let content = crate::digest::content_hash(&bytes);
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Candidate::Text { text, permissions, content }),
        Err(_) => Ok(Candidate::Binary { content }),
    }
}

/// A candidate as read: rewritable text, or bytes we will not touch.
/// Both carry the hash of what was actually on disk.
pub(crate) enum Candidate {
    Text { text: String, permissions: Permissions, content: [u8; 32] },
    Binary { content: [u8; 32] },
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
