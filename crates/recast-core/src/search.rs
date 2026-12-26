use std::ops::Range;
use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::candidate::{Candidate, ReadLimits, ResultLimit};
use crate::error::Result;
use crate::near_miss::{NearPatterns, Scope, find_near_misses};
use crate::pattern::{CompiledPattern, PatternOptions};
use crate::plan::{DEFAULT_MAX_FILES, DEFAULT_MAX_SCAN, check_match_counts};
use crate::skipped::{SkippedFile, SkippedFiles};
use crate::walker::{WalkOptions, find_files};

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SearchMatch {
    pub line: usize,
    pub column: usize,
    pub snippet: String,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub capture: Option<String>,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SearchFile {
    pub path: PathBuf,
    pub matches: Vec<SearchMatch>,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SearchPlan {
    pub files: Vec<SearchFile>,
    pub total_matches: usize,
    pub files_scanned: usize,
    /// The files that were found and could not be searched.
    pub skipped: SkippedFiles,
}

// PatternOptions and WalkOptions are not Serialize; serde omitted for SearchOptions
#[derive(Debug, Clone)]
pub struct SearchOptions {
    pub pattern_options: PatternOptions,
    pub walk_options: WalkOptions,
    pub at_least: Option<usize>,
    pub at_most: Option<usize>,
    /// Skip any file larger than this many bytes.
    pub max_bytes: u64,
    /// Refuse a search that finds matches in more files than this.
    pub max_files: usize,
    /// Refuse to read more files than this in one run.
    pub max_scan: usize,
    /// Refuse if a file is skipped that is not binary.
    pub strict: bool,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            pattern_options: PatternOptions::default(),
            walk_options: WalkOptions::default(),
            at_least: Some(1),
            at_most: None,
            max_bytes: 10 * 1024 * 1024,
            max_files: DEFAULT_MAX_FILES,
            max_scan: DEFAULT_MAX_SCAN,
            strict: false,
        }
    }
}

// column is byte-based - consistent with tree-sitter's `start_position`
pub(crate) fn line_col(source: &str, byte_offset: usize) -> (usize, usize) {
    debug_assert!(source.is_char_boundary(byte_offset), "byte_offset must be on a char boundary");
    let prefix = &source[..byte_offset];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let col = match prefix.rfind('\n') {
        Some(nl) => byte_offset - nl,
        None => byte_offset + 1,
    };
    (line, col)
}

pub(crate) fn truncate_snippet(s: &str) -> String {
    let first_line = s.lines().next().unwrap_or("").trim();
    first_line.chars().take(200).collect()
}

pub fn plan_search<P: AsRef<Path>>(
    pattern: &str,
    roots: &[P],
    opts: &SearchOptions,
) -> Result<SearchPlan> {
    let compiled = CompiledPattern::compile(pattern, "", &opts.pattern_options)?;
    let to_match = |source: &str, found: Range<usize>| {
        let (line, column) = line_col(source, found.start);
        SearchMatch { line, column, snippet: truncate_snippet(&source[found]), capture: None }
    };
    search_files(
        roots,
        opts,
        || (),
        |(), source| {
            let found = compiled.matcher().find_iter(source);
            found.map(|range| Ok(to_match(source, range?))).collect()
        },
        || NearPatterns::of_pattern(pattern, &opts.pattern_options),
    )
}

/// Run `search` over the text of every file under `roots`. Each worker
/// thread gets its own `init` value. `near_patterns` says what to look for
/// again if nothing matched.
pub(crate) fn search_files<P: AsRef<Path>, W>(
    roots: &[P],
    opts: &SearchOptions,
    init: impl Fn() -> W + Sync + Send,
    search: impl Fn(&mut W, &str) -> Result<Vec<SearchMatch>> + Sync + Send,
    near_patterns: impl FnOnce() -> NearPatterns,
) -> Result<SearchPlan> {
    let limits =
        ReadLimits { max_bytes: opts.max_bytes, max_scan: opts.max_scan, strict: opts.strict };
    let mut found = limits.check(find_files(roots, &opts.walk_options)?)?;
    let matching = ResultLimit::new(opts.max_files);

    let results: Vec<Result<(Vec<SearchMatch>, Option<SkippedFile>)>> = found
        .files
        .par_iter()
        .map_init(init, |worker, file| match limits.read(file)? {
            Candidate::Skipped { file, .. } => Ok((Vec::new(), Some(file))),
            Candidate::Text { text, .. } => {
                let matches = search(worker, &text).map_err(|error| error.in_file(&file.path))?;
                let kept = if matches.is_empty() { None } else { matching.admit(matches) };
                Ok((kept.unwrap_or_default(), None))
            }
        })
        .collect();

    let mut files = Vec::new();
    let mut skipped = Vec::new();
    for (result, file) in results.into_iter().zip(&found.files) {
        let (matches, skipped_file) = result?;
        skipped.extend(skipped_file);
        if !matches.is_empty() {
            files.push(SearchFile { path: file.path.clone(), matches });
        }
    }
    matching.check()?;
    let files_scanned = found.files.len();
    skipped.extend(found.take_skipped()?);
    let skipped = SkippedFiles::new(skipped);

    let total_matches: usize = files.iter().map(|file| file.matches.len()).sum();
    check_match_counts(total_matches, opts.at_least, opts.at_most).map_err(|err| {
        err.with_skipped(&skipped).with_near_misses(|| {
            let scope = Scope::new(roots, &found.files, near_patterns());
            find_near_misses(vec![scope], &opts.walk_options, limits)
        })
    })?;
    Ok(SearchPlan { files, total_matches, files_scanned, skipped })
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
