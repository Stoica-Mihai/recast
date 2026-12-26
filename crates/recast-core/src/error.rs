//! Typed errors returned by the planner, walker, and commit phases.
//!
//! [`Error`] is the single source of truth for failure shapes;
//! [`ErrorType`] is the machine-readable discriminator that tags each
//! variant for JSON output. The mapping lives here so adding an
//! [`Error`] variant without extending [`ErrorType`] is a compile
//! error rather than a runtime mis-tag.
//!
//! **Messages here name no flags.** A knob that could clear the error is
//! reported as a typed [`Remedy`]; each front end renders it in its own
//! vocabulary, because this crate does not know whether it is serving
//! the CLI (`--word`) or the MCP server (`word: true`). A test asserts
//! no message leaks either spelling.

use std::path::{Path, PathBuf};

use crate::leftovers::IncompleteRollback;
use crate::near_miss::NearMisses;
use crate::skipped::SkippedFiles;

/// Where two rules of a batch, or two edits of a list, claim the same text.
/// A place is `rule 2` or `edit 3`.
#[derive(Debug)]
pub struct BatchConflict {
    pub path: PathBuf,
    pub text: String,
    pub first_place: String,
    pub first: String,
    pub second_place: String,
    pub second: String,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// An error of one part of a run. In everything but its message it is
    /// `error`.
    #[error("{place}: {error}")]
    InPlace { place: String, error: Box<Error> },

    #[error("invalid regex: {0}")]
    InvalidRegex(#[from] regex::Error),

    #[error(
        "the replacement refers to `{reference}`, but the pattern has no such group; write {}`$$` for a dollar sign",
        .suggestion.as_ref().map(|s| format!("`{s}` for a group followed by text, or ")).unwrap_or_default()
    )]
    UnknownGroup { reference: String, suggestion: Option<String> },

    /// `path` is `None` for a text that is not from a file.
    #[error("the limit for patterns with lookaround was reached in {}", too_complex_note(.path.as_deref()))]
    PatternTooComplex { path: Option<PathBuf> },

    #[error("invalid glob: {0}")]
    InvalidGlob(#[from] globset::Error),

    /// `hidden` and `ignored` say that some file matches and was left out for
    /// that, and `not_language` that one is of another type than the language.
    #[error(
        "no file to search matches the path `{}`{}",
        .path.display(), left_out_note(*.hidden, *.ignored, *.not_language)
    )]
    NoFileMatches { path: PathBuf, hidden: bool, ignored: bool, not_language: Option<&'static str> },

    /// `original` is where a backup belongs, and `None` for a temp file.
    #[error("{} is {}", .path.display(), leftover_note(.original.as_deref()))]
    ApplyLeftover { path: PathBuf, original: Option<PathBuf> },

    /// `resolved` is where `path` leads.
    #[error(
        "the path `{}`{} is outside the allowed folders: {}",
        .path.display(), leads_to_note(.path, .resolved), listed(.allowed)
    )]
    OutsideAllowedRoots { path: PathBuf, resolved: PathBuf, allowed: Vec<PathBuf> },

    #[error("walk failed: {0}")]
    Walk(#[from] ignore::Error),

    #[error("i/o error at {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },

    #[error("file {path} was {change} after it was read, so the rewrite no longer fits it")]
    FileChanged { path: PathBuf, change: &'static str },

    #[error("{0}")]
    IncompleteRollback(Box<IncompleteRollback>),

    #[error("file {path} is {size} bytes, over the {limit}-byte per-file limit")]
    FileTooLarge { path: PathBuf, size: u64, limit: u64 },

    #[error("file {path} is {encoding}, and only UTF-8 text is searched")]
    OtherEncoding { path: PathBuf, encoding: &'static str },

    #[error("found matches in {count} files, over the limit of {limit}")]
    TooManyFiles { count: usize, limit: usize },

    #[error("the paths hold {count} files to read, over the limit of {limit} for one run")]
    TooManyScanned { count: usize, limit: usize },

    /// `whole_words_help` is false for a structural pattern, which has none.
    #[error(
        "pattern is non-convergent: the replacement itself still matches the pattern, so re-applying the rewrite to {path} would produce {extra} more match(es){}",
        if *.whole_words_help { "; matching whole words usually fixes this" } else { "" }
    )]
    NonConvergentReplacement { path: PathBuf, extra: usize, whole_words_help: bool },

    #[error(
        "pattern is non-convergent: the replacement is clean, but the rewrite brings surrounding text in {path} into {extra} new match(es); the pattern overlaps itself, so matching whole words will not help"
    )]
    NonConvergentContext { path: PathBuf, extra: usize },

    #[error(
        "pattern is non-convergent: re-applying the script to the rewrite of {path} would produce {extra} more match(es); the script's output is dynamic, so the cause cannot be narrowed statically"
    )]
    NonConvergentScript { path: PathBuf, extra: usize },

    #[error(
        "plan digest mismatch: the tree is not the one that preview produced, so applying would write something nobody reviewed. Approved {expected}, tree now yields {actual}. Re-run the preview, read the new diff, and approve that"
    )]
    PlanDigestMismatch { expected: String, actual: String },

    #[error("not a plan digest: expected 64 hex characters, got `{got}`")]
    MalformedPlanDigest { got: String },

    #[error("invalid batch: {reason}")]
    InvalidBatch { reason: String },

    // Boxed: six fields of conflict detail would otherwise set the
    // size of every Result in the crate.
    #[error(
        "two changes claim the same text in {}: `{}` would become `{}` under {} and `{}` under {}. Each text can be changed only once",
        .0.path.display(), .0.text, .0.first, .0.first_place, .0.second, .0.second_place
    )]
    BatchConflict(Box<BatchConflict>),

    #[error("invalid rename map: {reason}")]
    InvalidRenameMap { reason: String },

    #[error(
        "rename map does not settle: re-applying it to its own replacement of `{key}` -> `{value}` kept producing new text after {rounds} rounds, so the map feeds itself and grows. A map may be a permutation (`Foo`->`Bar`, `Bar`->`Foo`) or a chain (`Foo`->`Bar`, `Bar`->`Baz`); it may not expand a name into text containing that same name"
    )]
    RenameMapDiverges { key: String, value: String, rounds: usize },

    #[error(
        "match-count guard violated: found {found}, required at least {required}{}{}",
        .near_misses.note(), skipped_note(.skipped)
    )]
    TooFewMatches {
        found: usize,
        required: usize,
        near_misses: Box<NearMisses>,
        skipped: Box<SkippedFiles>,
    },

    #[error("match-count guard violated: found {found}, allowed at most {allowed}")]
    TooManyMatches { found: usize, allowed: usize },

    #[error("script parse error: {0}")]
    ScriptParse(String),

    #[error("script runtime error: {0}")]
    ScriptRuntime(String),

    #[error("structural: unknown language `{0}`")]
    UnknownLanguage(String),

    #[error("structural: query error: {0}")]
    StructuralQuery(String),

    #[error("structural: template error: {0}")]
    StructuralTemplate(String),

    #[error("structural: parse error")]
    StructuralParse,

    #[error("rewrite introduced {new_errors} new syntax error(s) in {path} ({lang})")]
    SyntaxRegression { path: PathBuf, lang: &'static str, new_errors: usize },

    #[error(
        "file {path} is one of {links} hard links to the same text, and a rewrite would change only this one"
    )]
    HardLinked { path: PathBuf, links: u64 },

    #[error("another recast is already applying to {root} (lockfile {path} held)")]
    Locked { path: PathBuf, root: PathBuf },

    #[error("invalid thread count: must be at least 1")]
    InvalidThreads,

    #[error("failed to build worker thread pool: {0}")]
    ThreadPool(String),
}

/// Machine-readable tag for an [`Error`] variant. Stable across releases;
/// every variant in [`Error`] has exactly one [`ErrorType`] counterpart.
/// `InvalidArguments` has no variant: a front end reports it for a call it
/// refuses before the engine runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ErrorType {
    InvalidRegex,
    UnknownGroup,
    PatternTooComplex,
    InvalidGlob,
    NoFileMatches,
    ApplyLeftover,
    OutsideAllowedRoots,
    Walk,
    Io,
    FileChanged,
    IncompleteRollback,
    FileTooLarge,
    OtherEncoding,
    TooManyFiles,
    TooManyScanned,
    NonConvergentReplacement,
    NonConvergentContext,
    NonConvergentScript,
    PlanDigestMismatch,
    MalformedPlanDigest,
    InvalidBatch,
    BatchConflict,
    InvalidRenameMap,
    RenameMapDiverges,
    TooFewMatches,
    TooManyMatches,
    ScriptParse,
    ScriptRuntime,
    UnknownLanguage,
    StructuralQuery,
    StructuralTemplate,
    StructuralParse,
    SyntaxRegression,
    HardLinked,
    Locked,
    InvalidThreads,
    ThreadPool,
    InvalidArguments,
}

/// The name that a report has, such as `too_few_matches`.
#[cfg(feature = "serde")]
impl std::fmt::Display for ErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        serde::Serialize::serialize(self, f)
    }
}

/// A knob that could clear an [`Error`], named by what it *is* rather
/// than by what any one front end calls it.
///
/// The CLI renders `Word` as `--word`; the MCP server renders it as
/// `word: true` and ships the slug in the error payload so an agent can
/// branch on it instead of parsing prose. `ForceLock` has no MCP
/// spelling on purpose — see [`Error::remedies`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Remedy {
    AtLeast,
    AtMost,
    MaxBytes,
    MaxFiles,
    MaxScan,
    Word,
    /// Turn `Word` off.
    WithoutWord,
    IgnoreCase,
    Hidden,
    NoIgnore,
    AllowNonConvergent,
    AllowSyntaxErrors,
    SplitHardLinks,
    ForceLock,
    Threads,
}

impl Error {
    /// Knobs that could clear this error, most useful first. Empty when
    /// the caller has to change the pattern or the tree instead.
    ///
    /// The match is exhaustive, so a new [`Error`] variant cannot be
    /// added without deciding its remedy — which is how the flag names
    /// drifted out of sync before this existed.
    pub fn remedies(&self) -> Vec<Remedy> {
        match self {
            Error::InPlace { error, .. } => error.remedies(),
            Error::NoFileMatches { hidden, ignored, .. } => {
                let hidden = hidden.then_some(Remedy::Hidden);
                hidden.into_iter().chain(ignored.then_some(Remedy::NoIgnore)).collect()
            }
            Error::FileTooLarge { .. } => vec![Remedy::MaxBytes],
            Error::TooManyFiles { .. } => vec![Remedy::MaxFiles],
            Error::TooManyScanned { .. } => vec![Remedy::MaxScan],
            Error::NonConvergentReplacement { whole_words_help: true, .. } => {
                vec![Remedy::Word, Remedy::AllowNonConvergent]
            }
            Error::NonConvergentReplacement { .. }
            | Error::NonConvergentContext { .. }
            | Error::NonConvergentScript { .. } => {
                vec![Remedy::AllowNonConvergent]
            }
            // Accepting zero would hide that the pattern is wrong.
            Error::TooFewMatches { found: 0, near_misses, .. } => near_misses.remedies(),
            Error::TooFewMatches { .. } => vec![Remedy::AtLeast],
            Error::TooManyMatches { .. } => vec![Remedy::AtMost],
            Error::SyntaxRegression { .. } => vec![Remedy::AllowSyntaxErrors],
            Error::HardLinked { .. } => vec![Remedy::SplitHardLinks],
            Error::Locked { .. } => vec![Remedy::ForceLock],
            Error::InvalidThreads | Error::ThreadPool(_) => vec![Remedy::Threads],
            Error::InvalidRegex(_)
            | Error::UnknownGroup { .. }
            | Error::PatternTooComplex { .. }
            | Error::InvalidGlob(_)
            | Error::ApplyLeftover { .. }
            | Error::OutsideAllowedRoots { .. }
            | Error::Walk(_)
            | Error::Io { .. }
            | Error::FileChanged { .. }
            | Error::IncompleteRollback(_)
            | Error::OtherEncoding { .. }
            | Error::PlanDigestMismatch { .. }
            | Error::MalformedPlanDigest { .. }
            | Error::InvalidBatch { .. }
            | Error::BatchConflict(_)
            | Error::InvalidRenameMap { .. }
            | Error::RenameMapDiverges { .. }
            | Error::ScriptParse(_)
            | Error::ScriptRuntime(_)
            | Error::UnknownLanguage(_)
            | Error::StructuralQuery(_)
            | Error::StructuralTemplate(_)
            | Error::StructuralParse => vec![],
        }
    }

    /// Tag for this variant. The match is exhaustive; adding a new
    /// variant without extending [`ErrorType`] is a compile error.
    pub fn error_type(&self) -> ErrorType {
        match self {
            Error::InPlace { error, .. } => error.error_type(),
            Error::InvalidRegex(_) => ErrorType::InvalidRegex,
            Error::UnknownGroup { .. } => ErrorType::UnknownGroup,
            Error::PatternTooComplex { .. } => ErrorType::PatternTooComplex,
            Error::InvalidGlob(_) => ErrorType::InvalidGlob,
            Error::NoFileMatches { .. } => ErrorType::NoFileMatches,
            Error::ApplyLeftover { .. } => ErrorType::ApplyLeftover,
            Error::OutsideAllowedRoots { .. } => ErrorType::OutsideAllowedRoots,
            Error::Walk(_) => ErrorType::Walk,
            Error::Io { .. } => ErrorType::Io,
            Error::FileChanged { .. } => ErrorType::FileChanged,
            Error::IncompleteRollback(_) => ErrorType::IncompleteRollback,
            Error::FileTooLarge { .. } => ErrorType::FileTooLarge,
            Error::OtherEncoding { .. } => ErrorType::OtherEncoding,
            Error::TooManyFiles { .. } => ErrorType::TooManyFiles,
            Error::TooManyScanned { .. } => ErrorType::TooManyScanned,
            Error::NonConvergentReplacement { .. } => ErrorType::NonConvergentReplacement,
            Error::NonConvergentContext { .. } => ErrorType::NonConvergentContext,
            Error::NonConvergentScript { .. } => ErrorType::NonConvergentScript,
            Error::PlanDigestMismatch { .. } => ErrorType::PlanDigestMismatch,
            Error::MalformedPlanDigest { .. } => ErrorType::MalformedPlanDigest,
            Error::InvalidBatch { .. } => ErrorType::InvalidBatch,
            Error::BatchConflict(_) => ErrorType::BatchConflict,
            Error::InvalidRenameMap { .. } => ErrorType::InvalidRenameMap,
            Error::RenameMapDiverges { .. } => ErrorType::RenameMapDiverges,
            Error::TooFewMatches { .. } => ErrorType::TooFewMatches,
            Error::TooManyMatches { .. } => ErrorType::TooManyMatches,
            Error::ScriptParse(_) => ErrorType::ScriptParse,
            Error::ScriptRuntime(_) => ErrorType::ScriptRuntime,
            Error::UnknownLanguage(_) => ErrorType::UnknownLanguage,
            Error::StructuralQuery(_) => ErrorType::StructuralQuery,
            Error::StructuralTemplate(_) => ErrorType::StructuralTemplate,
            Error::StructuralParse => ErrorType::StructuralParse,
            Error::SyntaxRegression { .. } => ErrorType::SyntaxRegression,
            Error::HardLinked { .. } => ErrorType::HardLinked,
            Error::Locked { .. } => ErrorType::Locked,
            Error::InvalidThreads => ErrorType::InvalidThreads,
            Error::ThreadPool(_) => ErrorType::ThreadPool,
        }
    }

    /// The files that were skipped in a run that found too few matches.
    pub fn skipped(&self) -> Option<&SkippedFiles> {
        match self {
            Error::InPlace { error, .. } => error.skipped(),
            Error::TooFewMatches { skipped, .. } if !skipped.is_empty() => Some(skipped),
            _ => None,
        }
    }

    /// What a failed apply left behind.
    pub fn incomplete_rollback(&self) -> Option<&IncompleteRollback> {
        match self {
            Error::IncompleteRollback(rollback) => Some(rollback),
            _ => None,
        }
    }

    /// What a slightly different run would have found, if this one found
    /// nothing.
    pub fn near_misses(&self) -> Option<&NearMisses> {
        match self {
            Error::InPlace { error, .. } => error.near_misses(),
            Error::TooFewMatches { near_misses, .. } if !near_misses.is_empty() => {
                Some(near_misses)
            }
            _ => None,
        }
    }

    /// Say why nothing matched. `find` searches again, so it is called only
    /// for a run that found nothing.
    pub fn with_near_misses(mut self, find: impl FnOnce() -> NearMisses) -> Self {
        if let Error::TooFewMatches { found: 0, near_misses, .. } = &mut self {
            **near_misses = find();
        }
        self
    }

    /// Say which part of a run this error is about, such as `rule 2`.
    pub fn in_place(self, place: impl Into<String>) -> Self {
        Error::InPlace { place: place.into(), error: Box::new(self) }
    }

    /// Name the file whose text was too much for the pattern.
    pub(crate) fn in_file(self, file: &Path) -> Self {
        match self {
            Error::PatternTooComplex { .. } => {
                Error::PatternTooComplex { path: Some(file.to_path_buf()) }
            }
            Error::InPlace { place, error } => error.in_file(file).in_place(place),
            other => other,
        }
    }

    pub(crate) fn with_skipped(mut self, files: &SkippedFiles) -> Self {
        if let Error::TooFewMatches { skipped, .. } = &mut self {
            **skipped = files.clone();
        }
        self
    }
}

fn too_complex_note(path: Option<&Path>) -> String {
    match path {
        Some(path) => {
            format!("{}; make the pattern simpler, or leave that file out", path.display())
        }
        None => "the input; make the pattern simpler".to_owned(),
    }
}

fn leads_to_note(path: &Path, resolved: &Path) -> String {
    if path == resolved {
        String::new()
    } else {
        format!(" leads to {}, which", resolved.display())
    }
}

fn listed(paths: &[PathBuf]) -> String {
    paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
}

fn left_out_note(hidden: bool, ignored: bool, not_language: Option<&str>) -> String {
    let reasons: Vec<String> = [
        hidden.then(|| "hidden".to_owned()),
        ignored.then(|| "ignored".to_owned()),
        not_language.map(|language| format!("not {language} files")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if reasons.is_empty() {
        return String::new();
    }
    format!("; the ones that do are {}", reasons.join(" or "))
}

fn leftover_note(original: Option<&Path>) -> String {
    let (name, advice) = match original {
        Some(original) => {
            let advice = format!("to put the original back, move it to {}", original.display());
            ("backup", advice)
        }
        None => ("temp file", "it can be deleted once no apply is running".to_owned()),
    };
    format!("a {name} that an apply left, and is not searched or rewritten; {advice}")
}

fn skipped_note(skipped: &SkippedFiles) -> String {
    let mut note = String::new();
    if let count @ 1.. = skipped.may_hold_matches().len() {
        note += &format!("; {count} file(s) that may hold matches were skipped");
    }
    if let count @ 1.. = skipped.named_binaries().len() {
        note += &format!("; {count} file(s) named as a path are binary and were not searched");
    }
    note
}

pub type Result<T> = std::result::Result<T, Error>;

/// Extension that converts a `std::io::Result<T>` into a `crate::Result<T>`
/// by attaching the offending path to the `Error::Io` variant. Cuts the
/// repeated `|e| Error::Io { path: ..., source: e }` closure that would
/// otherwise show up at every `fs::*` call site.
pub(crate) trait IoCtx<T> {
    fn io_ctx(self, path: &Path) -> Result<T>;
}

impl<T> IoCtx<T> for std::result::Result<T, std::io::Error> {
    fn io_ctx(self, path: &Path) -> Result<T> {
        self.map_err(|source| Error::Io { path: path.to_path_buf(), source })
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
