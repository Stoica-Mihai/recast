//! recast core engine.
//!
//! Compiles a regex pattern, walks a set of paths honoring ignore rules,
//! produces per-file rewrites with unified-diff previews, enforces the
//! match-count guard, and runs an idempotency (convergence) check before
//! applying any change. The binary crate wires this engine to a CLI.

mod allowed_roots;
mod batch;
mod candidate;
mod commit;
mod digest;
mod encoding;
mod error;
#[cfg(feature = "serde")]
pub mod json;
mod left_out;
mod leftovers;
mod lockfile;
mod matcher;
#[cfg(feature = "structural")]
mod metavar_scan;
mod near_miss;
mod parallel;
mod pattern;
mod plan;
#[cfg(test)]
mod proptests;
mod rename;
mod replacement;
mod rewrite;
mod roots;
mod scan;
#[cfg(feature = "script")]
mod script;
mod search;
mod sibling;
mod skipped;
mod stand_in;
#[cfg(feature = "structural")]
mod structural;
mod template_scan;
mod text_edit;
mod walker;

pub use allowed_roots::AllowedRoots;
pub use batch::{Batch, BatchRule, RuleChange};
pub use commit::{ApplyOutcome, apply_changes};
pub use digest::{PlanDigest, SEMANTICS_VERSION};
pub use error::{Error, Remedy, Result};
pub use leftovers::{IncompleteRollback, Leftover, NotRestored};
pub use lockfile::{
    WorkspaceLock, acquire_workspace_lock, acquire_workspace_lock_for_paths, lock_dir,
    workspace_lock_path, workspace_root,
};
pub use near_miss::{NearMisses, NearPatterns};
pub use parallel::build_pool;
pub use pattern::{CompiledPattern, PatternOptions};
#[cfg(feature = "script")]
pub use plan::plan_rewrite_scripted;
pub use plan::{
    DEFAULT_MAX_FILES, DEFAULT_MAX_SCAN, FileChange, Plan, PlanOptions, PlanOutcome,
    check_match_counts, plan_batch, plan_rename, plan_rewrite,
};
pub use rename::{NamesFound, RenameMap};
#[cfg(feature = "script")]
pub use rewrite::rewrite_text_scripted;
pub use rewrite::{RewriteOutcome, label_for_path, rewrite_text, unified_diff};
#[cfg(feature = "script")]
pub use script::ScriptRewriter;
pub use search::{SearchFile, SearchMatch, SearchOptions, SearchPlan, plan_search};
pub use skipped::{SkipReason, SkippedFile, SkippedFiles};
#[cfg(feature = "structural")]
pub use structural::{
    Language, StructuralOutcome, compile_friendly_query, plan_structural_rewrite,
    plan_structural_search, structural_rewrite, structural_rewrite_friendly, structural_search,
};
pub use text_edit::TextEdit;
pub use walker::{LanguageFiles, WalkOptions, walk_paths};
