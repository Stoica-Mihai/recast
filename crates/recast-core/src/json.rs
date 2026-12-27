//! JSON output schema for the recast CLI.
//!
//! Stable, single-line-per-invocation. Every report carries a `kind`
//! discriminator. The reports of a rewrite share `outcome` (`"changes"`,
//! `"already_applied"` or `"nothing_searched"`), `files_scanned`,
//! `total_matches` and `digest` via the shared [`JsonHeader`]. Each mode adds
//! the count it owns:
//!
//! - `plan`: `files_changed`, `diffs_truncated`, `changes`
//! - `apply`: `files_written`, `diffs_truncated`, `changes`
//! - `check`: `files_would_change`
//!
//! `changes` lists every file as `{path, matches, diff}`. The diffs of one
//! report share a size limit; see [`DEFAULT_MAX_DIFF_BYTES`]. `skipped`, in
//! every non-error report, says what was not searched.
//!
//! Errors emit `{kind: "error", error: <snake_case type>, message, exit_code}`.

use std::borrow::Cow;

use serde::Serialize;

use crate::commit::ApplyOutcome;
use crate::error::Error;
pub use crate::error::{ErrorType, Remedy};
use crate::leftovers::{Leftover, NotRestored};
use crate::near_miss::NearMisses;
use crate::plan::{FileChange, Plan, PlanOutcome};
use crate::search::SearchPlan;
use crate::skipped::{SkipReason, SkippedFile, SkippedFiles};

/// How many bytes of diff one report holds unless the caller says otherwise.
/// Claude Code moves an answer past 50000 characters out of the conversation
/// into a file; this leaves room for the JSON escapes and some 300 paths.
pub const DEFAULT_MAX_DIFF_BYTES: usize = 32 * 1024;

/// Fields shared by every non-error report. Flattened into the wire JSON
/// so consumers see the same flat object they always have.
#[derive(Debug, Serialize)]
pub struct JsonHeader {
    pub outcome: PlanOutcome,
    pub files_scanned: usize,
    pub total_matches: usize,
    /// Approval token for this exact plan. Pass it back as `expect` on
    /// apply and the write is refused unless the tree still yields it -
    /// the reviewed diff and the applied change become the same thing.
    pub digest: String,
    /// Names of a rename that matched nothing. Absent if there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmatched_names: Vec<String>,
}

/// The files a run could not search: a count for each reason, the first
/// [`SkippedFiles::MAX_LISTED`] that may hold matches, and as many binary ones
/// that are themselves a path of the run.
#[derive(Debug, Serialize)]
pub struct JsonSkipped<'a> {
    pub other_encoding: usize,
    pub unreadable: usize,
    pub too_large: usize,
    pub binary: usize,
    /// `files` leaves some out. Binary files below a folder are never in it
    /// and do not count here.
    pub files_truncated: bool,
    pub files: Vec<JsonSkippedFile<'a>>,
}

#[derive(Debug, Serialize)]
pub struct JsonSkippedFile<'a> {
    pub path: Cow<'a, str>,
    pub reason: SkipReason,
    pub detail: &'a str,
}

impl<'a> From<&'a SkippedFiles> for JsonSkipped<'a> {
    fn from(skipped: &'a SkippedFiles) -> Self {
        let to_json = |file: &'a SkippedFile| JsonSkippedFile {
            path: file.path.to_string_lossy(),
            reason: file.reason,
            detail: &file.detail,
        };
        let lists = [skipped.may_hold_matches(), skipped.named_binaries()];
        let max = SkippedFiles::MAX_LISTED;
        Self {
            other_encoding: skipped.count(SkipReason::OtherEncoding),
            unreadable: skipped.count(SkipReason::Unreadable),
            too_large: skipped.count(SkipReason::TooLarge),
            binary: skipped.count(SkipReason::Binary),
            files_truncated: lists.iter().any(|files| files.len() > max),
            files: lists.iter().flat_map(|files| files.iter().take(max)).map(to_json).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JsonReport<'a> {
    Plan {
        #[serde(flatten)]
        header: JsonHeader,
        files_changed: usize,
        /// Some diff below was cut or left out to stay within the limit.
        diffs_truncated: bool,
        skipped: JsonSkipped<'a>,
        changes: Vec<JsonFile<'a>>,
    },
    Apply {
        #[serde(flatten)]
        header: JsonHeader,
        files_written: usize,
        /// Some diff below was cut or left out to stay within the limit.
        diffs_truncated: bool,
        skipped: JsonSkipped<'a>,
        /// Backups that could not be deleted. Absent if there are none.
        #[serde(skip_serializing_if = "<[_]>::is_empty")]
        not_removed: &'a [Leftover],
        changes: Vec<JsonFile<'a>>,
    },
    Check {
        #[serde(flatten)]
        header: JsonHeader,
        files_would_change: usize,
        skipped: JsonSkipped<'a>,
    },
    Search {
        files_scanned: usize,
        total_matches: usize,
        skipped: JsonSkipped<'a>,
        files: Vec<JsonSearchFile>,
    },
    Error {
        error: ErrorType,
        message: String,
        exit_code: u8,
        /// Knobs that could clear this error. Empty when the caller has
        /// to change the pattern or the tree instead. Branch on these
        /// rather than reading `message`, which is prose.
        remedies: Vec<Remedy>,
        /// Absent unless nothing matched and something close to it would.
        #[serde(skip_serializing_if = "Option::is_none")]
        near_misses: Option<&'a NearMisses>,
        /// Absent unless a run with too few matches skipped some file.
        #[serde(skip_serializing_if = "Option::is_none")]
        skipped: Option<JsonSkipped<'a>>,
        /// Files that a failed apply could not give their original text back.
        /// Absent if there are none.
        #[serde(skip_serializing_if = "<[_]>::is_empty")]
        not_restored: &'a [NotRestored],
        /// Temp files that a failed apply could not delete. Absent if there
        /// are none.
        #[serde(skip_serializing_if = "<[_]>::is_empty")]
        not_removed: &'a [Leftover],
    },
}

#[derive(Debug, Serialize)]
pub struct JsonFile<'a> {
    /// Bytes that are not UTF-8 show as U+FFFD. A report on files already
    /// written must not fail over a name.
    pub path: Cow<'a, str>,
    pub matches: usize,
    /// Absent when the limit left no room for any of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
    /// `diff` stops at a line end before the whole diff does.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub diff_truncated: bool,
}

#[derive(Debug, Serialize)]
pub struct JsonSearchMatch {
    pub line: usize,
    pub column: usize,
    pub snippet: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct JsonSearchFile {
    pub path: String,
    pub matches: Vec<JsonSearchMatch>,
}

impl JsonReport<'_> {
    pub fn to_line(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }
}

fn header(plan: &Plan) -> JsonHeader {
    JsonHeader {
        outcome: plan.outcome,
        files_scanned: plan.files_scanned,
        total_matches: plan.total_matches,
        digest: plan.digest.to_hex(),
        unmatched_names: plan.unmatched_names.clone(),
    }
}

/// The limit for the diffs of an apply report: what the caller gave, else the
/// default. `None`, for no diffs, if the caller approved the plan: it has had
/// them.
pub fn apply_diff_limit(given: Option<usize>, is_approved: bool) -> Option<usize> {
    given.or((!is_approved).then_some(DEFAULT_MAX_DIFF_BYTES))
}

/// Every change with its diff, and whether a diff was cut or left out.
///
/// The diffs hold `max_diff_bytes` bytes together, in file order. The first
/// one that does not fit is cut after its last whole line, and `diff_of` is
/// not called for the files after it. With `None` it is never called.
fn list_changes<'a>(
    changes: &'a [FileChange],
    max_diff_bytes: Option<usize>,
    diff_of: impl Fn(&FileChange) -> String,
) -> (Vec<JsonFile<'a>>, bool) {
    let mut left = max_diff_bytes.unwrap_or(0);
    let mut truncated = false;
    let files = changes
        .iter()
        .map(|change| {
            let mut file = JsonFile {
                path: change.path.to_string_lossy(),
                matches: change.matches,
                diff: None,
                diff_truncated: false,
            };
            if left == 0 {
                truncated = max_diff_bytes.is_some();
                return file;
            }
            let mut diff = diff_of(change);
            if diff.len() > left {
                let line_end = diff.as_bytes()[..left].iter().rposition(|&byte| byte == b'\n');
                diff.truncate(line_end.map_or(0, |at| at + 1));
                file.diff_truncated = !diff.is_empty();
                truncated = true;
                left = 0;
            } else {
                left -= diff.len();
            }
            file.diff = Some(diff).filter(|diff| !diff.is_empty());
            file
        })
        .collect();
    (files, truncated)
}

/// Report a preview, with at most `max_diff_bytes` bytes of diff.
pub fn from_plan(plan: &Plan, max_diff_bytes: usize) -> JsonReport<'_> {
    let limit = Some(max_diff_bytes);
    let (changes, diffs_truncated) = list_changes(&plan.changes, limit, FileChange::diff);
    JsonReport::Plan {
        header: header(plan),
        files_changed: plan.changes.len(),
        diffs_truncated,
        skipped: (&plan.skipped).into(),
        changes,
    }
}

/// Report an apply, with at most `max_diff_bytes` bytes of diff, or with none
/// at all for `None`. See [`apply_diff_limit`].
pub fn from_apply<'a>(
    plan: &'a Plan,
    outcome: &'a ApplyOutcome,
    max_diff_bytes: Option<usize>,
) -> JsonReport<'a> {
    let (changes, diffs_truncated) = list_changes(&plan.changes, max_diff_bytes, FileChange::diff);
    // `outcome.total_matches` is always sourced from `plan.total_matches`
    // (see commit::apply_changes); routing through `header(plan)` keeps
    // a single source of truth so the two paths can't drift.
    JsonReport::Apply {
        header: header(plan),
        files_written: outcome.files_written,
        diffs_truncated,
        skipped: (&plan.skipped).into(),
        not_removed: &outcome.not_removed,
        changes,
    }
}

pub fn from_check(plan: &Plan) -> JsonReport<'_> {
    JsonReport::Check {
        header: header(plan),
        files_would_change: plan.changes.len(),
        skipped: (&plan.skipped).into(),
    }
}

pub fn from_error(err: &Error, exit_code: u8) -> JsonReport<'_> {
    let rollback = err.incomplete_rollback();
    JsonReport::Error {
        error: err.error_type(),
        message: err.to_string(),
        exit_code,
        remedies: err.remedies(),
        near_misses: err.near_misses(),
        skipped: err.skipped().map(JsonSkipped::from),
        not_restored: rollback.map_or(&[], |rollback| &rollback.not_restored),
        not_removed: rollback.map_or(&[], |rollback| &rollback.not_removed),
    }
}

pub fn from_search(plan: &SearchPlan) -> JsonReport<'_> {
    JsonReport::Search {
        files_scanned: plan.files_scanned,
        total_matches: plan.total_matches,
        skipped: (&plan.skipped).into(),
        files: plan
            .files
            .iter()
            .map(|f| JsonSearchFile {
                path: f.path.display().to_string(),
                matches: f
                    .matches
                    .iter()
                    .map(|m| JsonSearchMatch {
                        line: m.line,
                        column: m.column,
                        snippet: m.snippet.clone(),
                        capture: m.capture.clone(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "json_tests.rs"]
mod tests;
