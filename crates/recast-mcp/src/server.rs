//! MCP tool surface for the recast engine.
//!
//! Six tools, 1:1 with the planner API:
//! - `recast_preview` - dry-run a regex rewrite, return the per-file plan.
//! - `recast_apply` - apply a regex rewrite to disk, with rollback.
//! - `recast_rename` - N whole-word renames in a single pass.
//! - `recast_batch` - renames that differ per path scope, one pass.
//! - `recast_structural` - same shape via tree-sitter `--ast` patterns.
//! - `recast_search` - match locations, no rewriting.
//!
//! Each tool wraps the corresponding `recast-core` entry point directly,
//! with no subprocess and no JSON parse round-trip. Engine errors are
//! converted to `McpError` with the original `kind` and message
//! preserved so callers can branch on guard violations vs. IO errors
//! vs. parse failures without string matching.

use std::path::PathBuf;
use std::sync::Arc;

use recast_core::{
    AllowedRoots, Batch, BatchRule, Language, Plan, Remedy, RenameMap, RuleChange, ScriptRewriter,
    TextEdit, WorkspaceLock, acquire_workspace_lock_for_paths, apply_changes,
    compile_friendly_query, json, plan_batch, plan_rename, plan_rewrite, plan_rewrite_scripted,
    plan_search, plan_structural_rewrite, plan_structural_search,
};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};

use crate::arguments::{
    BatchArgs, EditArgs, RenameArgs, RewriteArgs, SearchArgs, StructuralArgs, WriteArgs,
    shorten_schema,
};
use crate::parameters::{Parameters, quoted};

/// Server handle. Every tool call makes its own plan from its arguments.
///
/// A client may load one tool without the others, so the description of a tool
/// names everything that a call with it can do wrong. `tests/stdio.rs` holds
/// the size of the list and runs every example in it.
#[derive(Clone)]
pub struct RecastServer {
    tool_router: ToolRouter<RecastServer>,
    allowed_roots: AllowedRoots,
}

impl RecastServer {
    /// A server that reads and writes only in `allowed_roots`.
    pub fn new(allowed_roots: AllowedRoots) -> Self {
        let mut tool_router = Self::tool_router();
        for tool in tool_router.map.values_mut() {
            shorten_schema(Arc::make_mut(&mut tool.attr.input_schema));
        }
        Self { tool_router, allowed_roots }
    }
}

#[tool_router]
impl RecastServer {
    #[doc = include_str!("descriptions/preview.md")]
    #[tool(annotations(read_only_hint = true))]
    async fn recast_preview(
        &self,
        Parameters(args): Parameters<RewriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let report = finish(&plan_for(&args, &self.allowed_roots)?, false, &args.write)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[doc = include_str!("descriptions/apply.md")]
    #[tool(annotations(read_only_hint = false, destructive_hint = true))]
    async fn recast_apply(
        &self,
        Parameters(args): Parameters<RewriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let _lock = lock_to_write(true, &args.paths)?;
        let report = finish(&plan_for(&args, &self.allowed_roots)?, true, &args.write)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[doc = include_str!("descriptions/structural.md")]
    #[tool(annotations(read_only_hint = false, destructive_hint = true))]
    async fn recast_structural(
        &self,
        Parameters(args): Parameters<StructuralArgs>,
    ) -> Result<CallToolResult, McpError> {
        let lang = Language::from_name(&args.lang).map_err(to_mcp_err)?;
        let query = match (&args.query, &args.ast_pattern) {
            (Some(_), Some(_)) => {
                return Err(invalid_args("supply either `query` or `ast_pattern`, not both"));
            }
            (Some(q), None) => q.clone(),
            (None, Some(pat)) => compile_friendly_query(lang, pat).map_err(to_mcp_err)?,
            (None, None) => {
                return Err(invalid_args("one of `query` or `ast_pattern` is required"));
            }
        };
        let _lock = lock_to_write(args.apply, &args.paths)?;
        let plan = plan_structural_rewrite(
            lang,
            &query,
            &args.template,
            &args.paths,
            &args.plan_options(&self.allowed_roots),
            args.include_leading_attrs,
        )
        .map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[doc = include_str!("descriptions/rename.md")]
    #[tool(annotations(read_only_hint = false, destructive_hint = true))]
    async fn recast_rename(
        &self,
        Parameters(args): Parameters<RenameArgs>,
    ) -> Result<CallToolResult, McpError> {
        let map = RenameMap::new(args.renames.into_iter().collect()).map_err(to_mcp_err)?;
        let _lock = lock_to_write(args.apply, &args.paths)?;
        // A map checks itself for growth. The check of each file would refuse
        // the swaps and chains that this tool is for.
        let opts = args.write.plan_options(&args.scan, &self.allowed_roots);
        let plan = plan_rename(&map, &args.paths, &opts).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
        Ok(CallToolResult::success(vec![report, ContentBlock::text(rerun_note(&map))]))
    }

    #[doc = include_str!("descriptions/batch.md")]
    #[tool(annotations(read_only_hint = false, destructive_hint = true))]
    async fn recast_batch(
        &self,
        Parameters(args): Parameters<BatchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut rules = Vec::with_capacity(args.rewrites.len());
        for (index, rule) in args.rewrites.into_iter().enumerate() {
            let map = RenameMap::new(rule.rename.into_iter().collect())
                .map_err(|e| to_mcp_err(e.in_place(format!("rule {}", index + 1))))?;
            rules.push(BatchRule { paths: rule.paths, change: RuleChange::Rename(map) });
        }
        let batch = Batch::new(rules).map_err(to_mcp_err)?;

        let paths: Vec<PathBuf> =
            batch.rules().iter().flat_map(|rule| rule.paths.iter().cloned()).collect();
        let _lock = lock_to_write(args.apply, &paths)?;
        // The map of each rule has checked itself for growth.
        let opts = args.write.plan_options(&args.scan, &self.allowed_roots);
        let plan = plan_batch(&batch, &opts).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[doc = include_str!("descriptions/search.md")]
    #[tool(annotations(read_only_hint = true))]
    async fn recast_search(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let opts = args.search_options(&self.allowed_roots);
        let paths = &args.paths;

        let plan = match (&args.lang, &args.query, &args.ast_pattern, &args.pattern) {
            (Some(lang_name), query, ast_pattern, _) => {
                let lang = Language::from_name(lang_name).map_err(to_mcp_err)?;
                let query_str = match (query, ast_pattern) {
                    (Some(_), Some(_)) => {
                        return Err(invalid_args(
                            "supply either `query` or `ast_pattern`, not both",
                        ));
                    }
                    (Some(q), None) => q.clone(),
                    (None, Some(pat)) => compile_friendly_query(lang, pat).map_err(to_mcp_err)?,
                    (None, None) => {
                        return Err(invalid_args(
                            "one of `query` or `ast_pattern` is required with `lang`",
                        ));
                    }
                };
                plan_structural_search(lang, &query_str, paths, &opts).map_err(to_mcp_err)?
            }
            (None, _, _, Some(pattern)) => {
                plan_search(pattern, paths, &opts).map_err(to_mcp_err)?
            }
            (None, _, _, None) => {
                return Err(invalid_args(
                    "either `pattern` (regex) or `lang` + `ast_pattern`/`query` (structural) is required",
                ));
            }
        };

        Ok(CallToolResult::success(vec![ContentBlock::json(json::from_search(&plan))?]))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for RecastServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            // Without this the name and the version are those of rmcp 3.17.0.
            .with_server_info(Implementation::new("recast-mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions(include_str!("descriptions/instructions.md"))
    }
}

/// Plan a list of edits, which takes the place of the arguments for one.
fn plan_edits(
    args: &RewriteArgs,
    edits: &[EditArgs],
    allowed_roots: &AllowedRoots,
) -> Result<Plan, McpError> {
    let beside = args.given_for_one_edit();
    if !beside.is_empty() {
        let beside = quoted(&beside);
        return Err(invalid_args(&format!("`edits` cannot be given together with {beside}")));
    }
    if edits.is_empty() {
        return Err(invalid_args("`edits` is empty"));
    }
    let change = RuleChange::Edits(edits.iter().cloned().map(TextEdit::from).collect());
    let batch = Batch::new(vec![BatchRule { paths: args.paths.clone(), change }]);
    let opts = args.plan_options(allowed_roots);
    batch.and_then(|batch| plan_batch(&batch, &opts)).map_err(to_mcp_err)
}

/// Run the planner for a `RewriteArgs` call: a list of edits, a script or a
/// replacement. Both `recast_preview` and `recast_apply` route through here so
/// the choice lives in one place.
fn plan_for(args: &RewriteArgs, allowed_roots: &AllowedRoots) -> Result<Plan, McpError> {
    if let Some(edits) = &args.edits {
        return plan_edits(args, edits, allowed_roots);
    }
    let Some(pattern) = &args.pattern else {
        return Err(invalid_args("`pattern` is missing. Give it or `edits`"));
    };
    let opts = args.plan_options(allowed_roots);
    let paths = &args.paths;
    let script = match (&args.script_source, &args.script_path) {
        (Some(_), Some(_)) => {
            return Err(invalid_args("supply either `script_source` or `script_path`, not both"));
        }
        (Some(src), None) => Some(ScriptRewriter::from_source(src).map_err(to_mcp_err)?),
        (None, Some(path)) => {
            let script = allowed_roots.check(path).and_then(|()| ScriptRewriter::from_file(path));
            Some(script.map_err(to_mcp_err)?)
        }
        (None, None) => None,
    };
    match (script, &args.replacement) {
        (Some(script), _) => plan_rewrite_scripted(pattern, &script, paths, &opts),
        (None, Some(replacement)) => plan_rewrite(pattern, replacement, paths, &opts),
        (None, None) => {
            return Err(invalid_args(
                "`replacement` is missing. Give it or a script. An empty one deletes every match",
            ));
        }
    }
    .map_err(to_mcp_err)
}

/// The lock of the folder that `paths` are in, for a call that writes. It is
/// taken before the plan, or another recast could change the files between the
/// read and the write.
fn lock_to_write(apply: bool, paths: &[PathBuf]) -> Result<Option<WorkspaceLock>, McpError> {
    apply.then(|| acquire_workspace_lock_for_paths(paths)).transpose().map_err(to_mcp_err)
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;

/// The error for a call that is refused before the engine runs.
pub(crate) fn invalid_args(message: &str) -> McpError {
    let data = serde_json::json!({ "remedies": [] });
    mcp_error(json::ErrorType::InvalidArguments, message, data)
}

/// An error whose message starts with its type, because a client may show an
/// agent the message alone.
fn mcp_error(error_type: json::ErrorType, message: &str, mut data: serde_json::Value) -> McpError {
    data["kind"] = serde_json::json!(error_type);
    McpError::invalid_params(format!("recast: {error_type}: {message}"), Some(data))
}

/// Whether this map survives a second run, said in words, because the
/// difference is invisible in the plan JSON.
fn rerun_note(map: &RenameMap) -> String {
    if map.rerunnable() {
        "This rename map is re-runnable: no replacement reuses a renamed name.".to_owned()
    } else {
        "This rename map is correct exactly once: a replacement reuses a name the map also \
         renames, so running it again would keep rewriting. Do not retry it against a tree it \
         already succeeded on."
            .to_owned()
    }
}

/// This server's spelling of a [`Remedy`], or `None` when the knob has
/// no MCP argument.
///
/// `ForceLock` is deliberately absent. A crashed holder releases its
/// `flock` on exit, so a held lock always means a *live* peer is
/// mid-apply; the only thing forcing could do for an agent is barge
/// into someone else's two-phase commit. An empty remedy list is the
/// honest answer - wait and retry, or stop and ask.
fn remedy_arg(remedy: Remedy) -> Option<&'static str> {
    match remedy {
        Remedy::AtLeast => Some("at_least"),
        Remedy::AtMost => Some("at_most"),
        Remedy::MaxBytes => Some("max_bytes"),
        Remedy::MaxFiles => Some("max_files"),
        Remedy::MaxScan => Some("max_scan"),
        Remedy::Word => Some("word"),
        Remedy::WithoutWord => Some("word=false"),
        Remedy::IgnoreCase => Some("ignore_case"),
        Remedy::Hidden => Some("hidden"),
        Remedy::NoIgnore => Some("no_ignore"),
        Remedy::AllowNonConvergent => Some("allow_non_convergent"),
        Remedy::AllowSyntaxErrors => Some("allow_syntax_errors"),
        Remedy::SplitHardLinks => Some("split_hard_links"),
        Remedy::Threads => None,
        Remedy::ForceLock => None,
    }
}

/// Report `plan`. With `apply`, check the approval and write it first.
fn finish(plan: &Plan, apply: bool, args: &WriteArgs) -> Result<ContentBlock, McpError> {
    if !apply {
        let limit = args.max_diff_bytes.unwrap_or(json::DEFAULT_MAX_DIFF_BYTES);
        return ContentBlock::json(json::from_plan(plan, limit));
    }
    verify_digest(args.expect.as_deref(), plan)?;
    let outcome = apply_changes(plan).map_err(to_mcp_err)?;
    let limit = json::apply_diff_limit(args.max_diff_bytes, args.expect.is_some());
    ContentBlock::json(json::from_apply(plan, &outcome, limit))
}

/// Refuse unless the tree still yields the plan the caller approved.
fn verify_digest(expected: Option<&str>, plan: &Plan) -> Result<(), McpError> {
    let Some(expected) = expected else { return Ok(()) };
    let Some(parsed) = recast_core::PlanDigest::parse_hex(expected) else {
        return Err(to_mcp_err(recast_core::Error::MalformedPlanDigest {
            got: expected.to_owned(),
        }));
    };
    if parsed != plan.digest {
        return Err(to_mcp_err(recast_core::Error::PlanDigestMismatch {
            expected: parsed.to_hex(),
            actual: plan.digest.to_hex(),
        }));
    }
    Ok(())
}

/// An error of the engine with its type, its remedies and what it lists.
fn to_mcp_err(err: recast_core::Error) -> McpError {
    let remedies: Vec<&'static str> =
        err.remedies().iter().copied().filter_map(remedy_arg).collect();
    let hint = if remedies.is_empty() {
        String::new()
    } else {
        format!("; set {}", remedies.join(" or "))
    };
    let mut data = serde_json::json!({ "remedies": remedies });
    if let Some(near_misses) = err.near_misses() {
        data["near_misses"] = serde_json::json!(near_misses);
    }
    if let Some(skipped) = err.skipped() {
        data["skipped"] = serde_json::json!(json::JsonSkipped::from(skipped));
    }
    if let Some(rollback) = err.incomplete_rollback() {
        if !rollback.not_restored.is_empty() {
            data["not_restored"] = serde_json::json!(rollback.not_restored);
        }
        if !rollback.not_removed.is_empty() {
            data["not_removed"] = serde_json::json!(rollback.not_removed);
        }
    }
    mcp_error(err.error_type(), &format!("{err}{hint}"), data)
}
