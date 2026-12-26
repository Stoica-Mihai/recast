//! MCP tool surface for the recast engine.
//!
//! Seven tools, 1:1 with the planner API:
//! - `recast_preview` — dry-run a regex rewrite, return the per-file plan.
//! - `recast_apply` — apply a regex rewrite to disk, with rollback.
//! - `recast_rename` — N whole-word renames in a single pass.
//! - `recast_batch` — renames that differ per path scope, one pass.
//! - `recast_structural` — same shape via tree-sitter `--ast` patterns.
//! - `recast_search` — match locations, no rewriting.
//! - `recast_recover` — sweep leftover `.recast.bak.*` / `.tmp.*` siblings.
//!
//! Each tool wraps the corresponding `recast-core` entry point directly
//! — no subprocess, no JSON parse round-trip. Engine errors are
//! converted to `McpError` with the original `kind` and message
//! preserved so callers can branch on guard violations vs. IO errors
//! vs. parse failures without string matching.

use std::path::PathBuf;

use recast_core::{
    Batch, BatchRule, DEFAULT_MAX_FILES, DEFAULT_MAX_SCAN, Language, PatternOptions, Plan,
    PlanOptions, RecoverySummary, Remedy, RenameMap, ScriptRewriter, SearchOptions, WalkOptions,
    acquire_workspace_lock_for_paths, apply_changes, compile_friendly_query, json, plan_batch,
    plan_rename, plan_rewrite, plan_rewrite_scripted, plan_search, plan_structural_rewrite,
    plan_structural_search, recover_sweep,
};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, Content, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo,
};
use rmcp::schemars::JsonSchema;
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

const DEFAULT_MAX_BYTES: u64 = 10 * 1024 * 1024;

/// Server handle. Stateless — every tool call constructs its own plan
/// from the supplied arguments. `tool_router` is consumed by the
/// `#[tool_handler]` macro at the trait impl below; rustc can't see
/// that use because it's macro-generated.
#[derive(Clone)]
pub struct RecastServer {
    #[allow(dead_code)]
    tool_router: ToolRouter<RecastServer>,
}

impl RecastServer {
    pub fn new() -> Self {
        Self { tool_router: Self::tool_router() }
    }
}

#[tool_router]
impl RecastServer {
    #[tool(
        annotations(read_only_hint = true),
        description = "Dry-run a multi-file regex/literal rewrite. Returns the per-file plan \
                       (paths, match counts, unified diffs) without touching disk. Always call \
                       this before `recast_apply` for any non-trivial change.\n\
                       \n\
                       RESPONSE: `{kind: \"plan\", outcome, files_scanned, total_matches, digest, \
                       files_changed, diffs_truncated, skipped, changes: [{path, matches, diff}]}`. \
                       The diffs together hold at most `max_diff_bytes` (default 32768). Past that \
                       `diffs_truncated` is true: the first diff that does not fit is cut at a \
                       line end and marked `diff_truncated: true`, and the files after it have no \
                       `diff`. Every file is always listed with its match count.\n\
                       `skipped` is `{other_encoding, unreadable, too_large, binary, \
                       files_truncated, files: [{path, reason, detail}]}`. Its `files` were not \
                       searched and may hold matches, so read it before you call a change \
                       complete.\n\
                       \n\
                       WHEN TO USE:\n\
                       - Same simple text change in 5+ files (rename, version bump, import \
                       path migration). Below that, `Edit` is usually faster.\n\
                       - ANY shape-sensitive change (struct literal, enum variant, fn \
                       signature) — use `recast_structural` instead, but the decision is the \
                       same: regex on AST shapes is fragile.\n\
                       - Atomicity required (the change must not half-apply on failure).\n\
                       \n\
                       WHEN NOT TO USE: 1-4 isolated edits where you can see all callsites \
                       and the change is simple text. The escape-encoding round-trip and \
                       preview-then-apply two-step costs more than 4 `Edit` calls would.\n\
                       \n\
                       FOOTGUN — `replacement` is NOT escape-decoded. `\\n` in the JSON \
                       value becomes literal backslash-n on disk, NOT a newline. To insert a \
                       newline, put a real LF in the JSON string value (multiline JSON \
                       string), not the `\\n` escape. Same for `\\t`. Backreferences `$1` / \
                       `${name}` ARE interpolated.\n\
                       \n\
                       EXAMPLES:\n\
                       Rename `OldName` → `NewName` across src/ (literal):\n\
                       \x20  { \"pattern\":\"OldName\", \"replacement\":\"NewName\",\n\
                       \x20    \"paths\":[\"src/\"], \"literal\":true }\n\
                       \n\
                       Insert `, slot` as a second arg of `pane_title(...)` everywhere:\n\
                       \x20  { \"pattern\":\"pane_title\\\\(([^)]+)\\\\)\",\n\
                       \x20    \"replacement\":\"pane_title($1, slot)\" }\n\
                       \n\
                       Bump every version triplet via Rhai callback:\n\
                       \x20  { \"pattern\":\"\\\\d+\\\\.\\\\d+\\\\.\\\\d+\",\n\
                       \x20    \"script_source\":\"let v = whole.split('.'); v[2] = (parse_int(v[2])+1).to_string(); v.reduce(|a,b| a+\\\".\\\"+b)\",\n\
                       \x20    \"replacement\":\"\" }\n\
                       \n\
                       For shape-sensitive rewrites (struct literals, enum variants, fn \
                       signatures) use `recast_structural` instead — regex on AST shapes is \
                       fragile."
    )]
    async fn recast_preview(
        &self,
        Parameters(args): Parameters<RewriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let report = finish(&plan_for(&args)?, false, None, args.max_diff_bytes)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[tool(
        annotations(read_only_hint = false, destructive_hint = true),
        description = "Atomically apply a multi-file regex/literal rewrite to disk. \
                       Same argument shape as `recast_preview`; call preview first to inspect \
                       the diff, then call this to land it.\n\
                       \n\
                       RESPONSE: `{kind: \"apply\", outcome, files_scanned, total_matches, digest, \
                       files_written, diffs_truncated, skipped, changes: [{path, matches, diff}]}`. \
                       The diffs show what was written, under the same `max_diff_bytes` limit as \
                       in `recast_preview`, and `skipped` is the same as there.\n\
                       \n\
                       WHEN TO USE:\n\
                       - Same simple text change in 5+ files (rename, version bump, import \
                       path migration). Below that, `Edit` is usually faster.\n\
                       - ANY shape-sensitive change → reach for `recast_structural`.\n\
                       - Atomicity required (the change must not half-apply).\n\
                       \n\
                       WHEN NOT TO USE: 1-4 isolated edits where `Edit` with enough context \
                       fits in the same number of calls and avoids the escape-encoding \
                       round-trip.\n\
                       \n\
                       FOOTGUN — `replacement` is NOT escape-decoded. `\\n` in the JSON \
                       value becomes literal backslash-n on disk, NOT a newline. To insert \
                       a newline, put a real LF in the JSON string value, not the `\\n` \
                       escape. Same for `\\t`. Backreferences `$1` / `${name}` ARE \
                       interpolated.\n\
                       \n\
                       SAFETY (already enforced — no extra flags needed):\n\
                       - Two-phase commit: every file staged as sibling temp + fsync, then \
                       renamed into place. Any per-file failure rolls back every \
                       already-renamed original from its backup. End state is either fully \
                       rewritten or bit-identical to the pre-image.\n\
                       - Convergence check: refuses patterns whose replacement still matches \
                       (e.g. `a` → `aa`) so re-runs can't corrupt the tree.\n\
                       - Match-count guard: default `at_least=1` turns silent zero-match runs \
                       into typed errors.\n\
                       - Syntax-regression guard: for files whose extension maps to a \
                       tree-sitter grammar (rust, ts, tsx, js, py, sh, go, json, md), a \
                       rewrite whose output introduces NEW parse errors is rejected. Catches \
                       greedy regex that strands a brace or truncates an expression. Note: \
                       it is syntactic only — it will NOT catch an orphaned `#[test]` left on \
                       the wrong item (that parses clean; use `recast_structural` for \
                       shape-sensitive deletes). Pass `allow_syntax_errors=true` to override.\n\
                       - Crash recovery: if killed mid-apply, `recast_recover` restores from \
                       backup.\n\
                       \n\
                       USE INSTEAD OF: Edit-tool loops, sed -i across files, write_file \
                       rewriting whole files for a one-token change, hand-rolled find+replace \
                       — once the site count + rollback needs justify it (see WHEN TO USE).\n\
                       \n\
                       EXAMPLES: see `recast_preview` description — args are identical."
    )]
    async fn recast_apply(
        &self,
        Parameters(args): Parameters<RewriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        // Lock BEFORE planning, as the CLI does. Planning first would
        // let another recast rewrite the inputs between the read that
        // built these post-images and the write that commits them.
        let _lock =
            acquire_workspace_lock_for_paths(&args.paths_as_pathbufs()).map_err(to_mcp_err)?;
        let plan = plan_for(&args)?;
        let report = finish(&plan, true, args.expect.as_deref(), args.max_diff_bytes)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[tool(
        annotations(read_only_hint = false, destructive_hint = true),
        description = "AST-aware multi-file rewrite via tree-sitter. Use whenever the \
                       change is shape-sensitive — adding a field to every enum variant, \
                       renaming a function and all call sites, swapping arg order, reshaping \
                       struct literals. Regex on AST shapes is fragile; this is not.\n\
                       \n\
                       SUPPORTED LANGS: rust, ts, tsx, js, python, bash, go, json, markdown.\n\
                       \n\
                       PATTERN SYNTAX (`ast_pattern`): write the match in normal \
                       target-language source with `$NAME` for single-node placeholders and \
                       `$$$NAME` for variadic subtree placeholders. The engine compiles it \
                       to a tree-sitter Query. `template` is the rewrite; reference captures \
                       as `$NAME` / `${NAME}`.\n\
                       \n\
                       EXAMPLES:\n\
                       Rename every 0-arg fn `foo()` to `foo_v2()`:\n\
                       \x20  { \"lang\":\"rust\", \"ast_pattern\":\"fn $NAME() {}\",\n\
                       \x20    \"template\":\"fn ${NAME}_v2() {}\", \"apply\":true }\n\
                       \n\
                       Add `direction: None` field to every `ClientMessage::SplitPane { ... }` \
                       literal:\n\
                       \x20  { \"lang\":\"rust\",\n\
                       \x20    \"ast_pattern\":\"ClientMessage::SplitPane { $$$REST }\",\n\
                       \x20    \"template\":\"ClientMessage::SplitPane { direction: None, $REST }\",\n\
                       \x20    \"apply\":true }\n\
                       \n\
                       DELETING ITEMS: set `include_leading_attrs:true` to also remove the \
                       item's contiguous leading `#[attr]` / doc-comment lines. Without it, \
                       deleting `fn foo` leaves an orphaned `#[test]` / `///` behind (valid \
                       syntax, so the syntax guard won't catch it). A blank line ends the run; \
                       plain `//` comments are never swallowed.\n\
                       \n\
                       RESPONSE: as `recast_preview`, or as `recast_apply` with `apply:true`. \
                       Both list each file with its matches and its diff.\n\
                       \n\
                       Default `apply:false` returns a dry-run plan. Exactly one of \
                       `query` (raw S-expression) or `ast_pattern` (friendly form) is required."
    )]
    async fn recast_structural(
        &self,
        Parameters(args): Parameters<StructuralArgs>,
    ) -> Result<CallToolResult, McpError> {
        let opts = args.plan_options()?;
        let paths = args.paths_as_pathbufs();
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
        // Lock first when writing: planning first would let another
        // recast move the inputs out from under these post-images.
        let _lock = if args.apply {
            Some(acquire_workspace_lock_for_paths(&paths).map_err(to_mcp_err)?)
        } else {
            None
        };
        let plan = plan_structural_rewrite(
            lang,
            &query,
            &args.template,
            &paths,
            &opts,
            args.include_leading_attrs,
        )
        .map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, args.expect.as_deref(), args.max_diff_bytes)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[tool(
        annotations(read_only_hint = false, destructive_hint = true),
        description = "Rename N names across a tree in ONE pass. Use this instead of \
                       several `recast_apply` calls whenever the renames touch each other — \
                       that is the case it exists for.\n\
                       \n\
                       THE FAILURE IT PREVENTS: `Foo`→`Bar` then `Bar`→`Baz` as two separate \
                       calls turns the original `Foo` AND the original `Bar` into `Baz`. Both \
                       calls succeed, every guard passes, and the two names are now \
                       indistinguishable. One `recast_rename` with both entries leaves the \
                       original `Foo` as `Bar` and the original `Bar` as `Baz`.\n\
                       \n\
                       ACCEPTED: permutations (`Foo`→`Bar`, `Bar`→`Foo`) and chains \
                       (`Foo`→`Bar`, `Bar`→`Baz`). Both are correct exactly once — the \
                       response says so — because a replacement reuses a renamed name.\n\
                       REFUSED: a map that feeds itself, e.g. `Foo`→`Foo Bar`, which would \
                       grow on every run.\n\
                       \n\
                       Names match as WHOLE WORDS and are literal, not regexes. For \
                       substring or pattern rewrites use `recast_apply`; for shape-sensitive \
                       ones use `recast_structural`.\n\
                       \n\
                       RESPONSE: as `recast_preview`, or as `recast_apply` with `apply:true`. \
                       Both list each file with its matches and its diff.\n\
                       \n\
                       EXAMPLE:\n\
                       \x20  { \"renames\": {\"Foo\":\"Bar\", \"Bar\":\"Baz\"},\n\
                       \x20    \"paths\":[\"src/\"], \"apply\":true }"
    )]
    async fn recast_rename(
        &self,
        Parameters(args): Parameters<RenameArgs>,
    ) -> Result<CallToolResult, McpError> {
        let map =
            RenameMap::new(args.renames.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .map_err(to_mcp_err)?;
        let paths = args.paths_as_pathbufs();
        let _lock = if args.apply {
            Some(acquire_workspace_lock_for_paths(&paths).map_err(to_mcp_err)?)
        } else {
            None
        };
        let plan = plan_rename(&map, &paths, &args.plan_options()).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, args.expect.as_deref(), args.max_diff_bytes)?;
        Ok(CallToolResult::success(vec![report, Content::text(rerun_note(&map))]))
    }

    #[tool(
        annotations(read_only_hint = false, destructive_hint = true),
        description = "Rename the SAME identifier differently in different parts of the \
                       tree, in one preview and one apply. Use when one name means different \
                       things per module and each needs its own new name.\n\
                       \n\
                       WHEN `recast_rename` IS ENOUGH: every rename shares one scope, \
                       including chains and swaps. Reach for this tool only when the SAME old \
                       name needs DIFFERENT new names depending on the path.\n\
                       \n\
                       ORDER DOES NOT MATTER. Every rule sees the same original snapshot of \
                       each file, never another rule's output, so rules are independent views \
                       of one tree rather than a pipeline.\n\
                       \n\
                       CONFLICTS: two scopes claiming the same site with the same replacement \
                       collapse to one edit. With DIFFERENT replacements it is \
                       `batch_conflict` and the whole batch refuses — nothing is written. \
                       Narrow the scopes so each site is claimed once.\n\
                       \n\
                       RESPONSE: as `recast_preview`, or as `recast_apply` with `apply:true`. \
                       Both list each file with its matches and its diff.\n\
                       \n\
                       EXAMPLE:\n\
                       \x20  { \"rewrites\":[\n\
                       \x20      {\"paths\":[\"src/glob\"],  \"rename\":{\"Outcome\":\"GlobOutcome\"}},\n\
                       \x20      {\"paths\":[\"src/editor\"],\"rename\":{\"Outcome\":\"ReadOutcome\"}}],\n\
                       \x20    \"apply\":true }"
    )]
    async fn recast_batch(
        &self,
        Parameters(args): Parameters<BatchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let mut rules = Vec::with_capacity(args.rewrites.len());
        for (index, rule) in args.rewrites.iter().enumerate() {
            let pairs = rule.rename.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            let map = RenameMap::new(pairs)
                .map_err(|e| invalid_args(&format!("rule {} of the batch: {e}", index + 1)))?;
            rules.push(BatchRule { paths: rule.paths.iter().map(PathBuf::from).collect(), map });
        }
        let batch = Batch::new(rules).map_err(to_mcp_err)?;

        let paths: Vec<PathBuf> =
            args.rewrites.iter().flat_map(|r| r.paths.iter().map(PathBuf::from)).collect();
        let _lock = if args.apply {
            Some(acquire_workspace_lock_for_paths(&paths).map_err(to_mcp_err)?)
        } else {
            None
        };
        let plan = plan_batch(&batch, &args.plan_options()).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, args.expect.as_deref(), args.max_diff_bytes)?;
        Ok(CallToolResult::success(vec![report]))
    }

    #[tool(
        annotations(read_only_hint = false, destructive_hint = true),
        description = "Reconcile leftover `.recast.bak.*` / `.recast.tmp.*` sibling files \
                       from an interrupted `recast_apply` (panic, signal, power loss, OOM). \
                       Restores from backup when the target is missing; deletes stale temps \
                       and backups when the target is present. Idempotent — safe to run \
                       proactively after any failed apply.\n\
                       \n\
                       WHEN TO USE: only after a previous `recast_apply` was killed mid-run, \
                       or when you see `.recast.bak.*` / `.recast.tmp.*` files lingering in \
                       the tree. Normal applies clean up after themselves; you don't need to \
                       call this routinely."
    )]
    async fn recast_recover(
        &self,
        Parameters(args): Parameters<RecoverArgs>,
    ) -> Result<CallToolResult, McpError> {
        let paths: Vec<PathBuf> = args.paths.iter().map(PathBuf::from).collect();
        let _lock = acquire_workspace_lock_for_paths(&paths).map_err(to_mcp_err)?;
        let summary: RecoverySummary = recover_sweep(&paths).map_err(to_mcp_err)?;
        Ok(CallToolResult::success(vec![Content::json(summary)?]))
    }

    #[tool(
        annotations(read_only_hint = true),
        description = "Search for patterns across files and return structured match locations \
                       (file, line, column, snippet, capture name). Use for code navigation: \
                       finding definitions, usages, callsites — not for rewriting.\n\
                       \n\
                       Two modes:\n\
                       - **Regex:** supply `pattern`. All regex features apply (literal, \
                       word, ignore_case, single_line, globs, types).\n\
                       - **Structural:** supply `lang` + `ast_pattern` (or `query`). Capture \
                       names (e.g. `@root`, `@name`) surface in the `capture` field so callers \
                       can distinguish definitions from usages.\n\
                       \n\
                       WHEN TO USE OVER GREP:\n\
                       - Structured JSON output needed (file, line, col, snippet).\n\
                       - AST-aware search (exact `fn foo()` shape, not text substring).\n\
                       - Match-count guard: zero matches exits with an error (silent misses \
                       are impossible).\n\
                       \n\
                       OUTPUT: `{kind: \"search\", files_scanned, total_matches, skipped, files: \
                       [{path, matches: [{line, column, snippet, capture?}]}]}`. `skipped` names \
                       the files that were not searched, as in `recast_preview`.\n\
                       \n\
                       EXAMPLES:\n\
                       Find all uses of `TokenExpiry` across src/:\n\
                       `{\"pattern\": \"TokenExpiry\", \"paths\": [\"src/\"]}`\n\
                       \n\
                       Find all Rust function definitions:\n\
                       `{\"lang\": \"rust\", \"ast_pattern\": \"fn $NAME() {}\", \
                       \"paths\": [\"src/\"]}`"
    )]
    async fn recast_search(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let opts = args.search_options();
        let paths = args.paths_as_pathbufs();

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
                plan_structural_search(lang, &query_str, &paths, &opts).map_err(to_mcp_err)?
            }
            (None, _, _, Some(pattern)) => {
                plan_search(pattern, &paths, &opts).map_err(to_mcp_err)?
            }
            (None, _, _, None) => {
                return Err(invalid_args(
                    "either `pattern` (regex) or `lang` + `ast_pattern`/`query` (structural) is required",
                ));
            }
        };

        Ok(CallToolResult::success(vec![Content::json(json::from_search(&plan))?]))
    }
}

#[tool_handler]
impl ServerHandler for RecastServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            // `from_build_env` is compiled in rmcp, so it names rmcp 1.7.0.
            .with_server_info(Implementation::new("recast-mcp", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2025_03_26)
            .with_instructions(
                "Safe, rollback-capable, multi-file rewrites. Read this in full — the tool \
                 descriptions are short, the decision rule is here.\n\
                 \n\
                 DECISION RULE: If you're about to make the same syntactic change in 3+ \
                 files (renames, struct-field additions, fn-signature changes, enum-variant \
                 reshapes, version bumps), call `recast_preview` FIRST. Do NOT default to \
                 Edit / write_file loops or sed for repeated transforms — those silently \
                 fail on zero matches, can't roll back mid-failure, and blast-radius across \
                 unintended sites.\n\
                 \n\
                 TWO-STEP WORKFLOW:\n\
                 1. `recast_preview` → inspect the per-file plan + diffs.\n\
                 2. If the plan looks right, call `recast_apply` with identical args.\n\
                 If `recast_preview` finds 0 matches after an apply of the same change, the \
                 change is most likely done: stop. Otherwise its error says what was close \
                 in `near_misses` (matches in another case, inside longer words, in hidden \
                 or ignored files). Set `ignore_case` or `word=false` if `remedies` lists \
                 it, or iterate the pattern, do NOT fall back to per-file Edit. Set \
                 `hidden` or `no_ignore` ONLY when those files are meant to be changed: \
                 ignored files are mostly build output and dependencies.\n\
                 \n\
                 TOOL PICK:\n\
                 - `recast_apply` (regex / literal / Rhai script) for text-level rewrites \
                 anywhere — works on any language.\n\
                 - `recast_structural` (tree-sitter `ast_pattern`) when the change is \
                 shape-sensitive (struct literals, enum variants, fn signatures, AST node \
                 reshapes). Supported langs: rust, ts, tsx, js, python, bash, go, json, \
                 markdown.\n\
                 - `recast_recover` only after a prior `recast_apply` was killed mid-run.\n\
                 - `recast_search` for finding definitions/usages/callsites without rewriting. \
                 Returns structured locations with capture names for structural queries. Prefer \
                 over grep for structured output and AST-aware queries.\n\
                 \n\
                 SAFETY ALREADY ON: two-phase commit with rollback on per-file \
                 failure, convergence check (refuses `a` → `aa`), `at_least=1` guard \
                 (refuses silent zero-match runs), syntax-regression guard (refuses rewrites \
                 that introduce new tree-sitter parse errors; `allow_syntax_errors` to \
                 override), crash-recovery sweep, workspace lock.\n\
                 \n\
                 ON ERROR: every failure carries `kind` plus `remedies`, a list of the \
                 arguments that could clear it (e.g. `[\"word\", \"allow_non_convergent\"]`). \
                 Branch on those, not on the message text. An EMPTY `remedies` means no \
                 argument will help — fix the pattern, or stop.\n\
                 - `hidden` and `no_ignore` widen the run to files that were left out on \
                 purpose. They are not a routine fix, see the workflow above.\n\
                 - `kind: \"locked\"` always has empty `remedies`. Another process is \
                 applying to this tree RIGHT NOW; a crashed one would have released the \
                 lock. Wait and retry, or tell the user. There is no force argument.\n\
                 - `kind: \"file_changed\"`: a file was edited while the apply ran, and \
                 everything was undone. Preview again.\n\
                 - `kind: \"hard_linked\"`: the file has other names that would keep the old \
                 text. Ask the user before you set `split_hard_links`.\n\
                 - `kind: \"incomplete_rollback\"`: `not_restored` lists files without their \
                 original text, each with the `backup` that holds it. Stop and tell the user. \
                 Do NOT call `recast_recover`, it can delete those backups."
                    .to_owned(),
            )
    }
}

/// Arguments shared by `recast_preview` and `recast_apply`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RewriteArgs {
    /// Regex pattern to match. Multi-line by default; `.` matches `\n`.
    pub pattern: String,
    /// Replacement template. `$1`, `${name}` interpolated unless
    /// `literal: true`. Ignored when `script_source` or `script_path`
    /// is set — pass `""` in that case.
    #[serde(default)]
    pub replacement: String,
    /// Inline Rhai script source. Mutually exclusive with
    /// `script_path`. When set, the script runs per regex match and
    /// its return value is the replacement; `replacement` is ignored.
    /// Script sees `captures` (array; index 0 is the full match) and
    /// `whole` (full match alias).
    #[serde(default)]
    pub script_source: Option<String>,
    /// Path to a Rhai script file. Mutually exclusive with
    /// `script_source`. Same semantics — return value per match
    /// becomes the replacement.
    #[serde(default)]
    pub script_path: Option<PathBuf>,
    /// Paths or globs to scan. Defaults to `["."]` if omitted.
    #[serde(default = "default_paths")]
    pub paths: Vec<String>,
    /// Treat pattern and replacement as literal strings (no regex metas).
    #[serde(default)]
    pub literal: bool,
    /// Match whole words only, as `rg --word-regexp` does. Wraps the
    /// pattern in half word boundaries, so a pattern whose own edges
    /// aren't word characters stays matchable.
    #[serde(default)]
    pub word: bool,
    /// Case-insensitive matching.
    #[serde(default)]
    pub ignore_case: bool,
    /// Disable implicit `(?s)` so `.` no longer matches `\n`.
    #[serde(default)]
    pub single_line: bool,
    /// Include hidden files in the walk. `.git`, `.hg`, `.jj` and `.svn`
    /// stay out unless a path names something inside.
    #[serde(default)]
    pub hidden: bool,
    /// Disable `.gitignore` filtering.
    #[serde(default)]
    pub no_ignore: bool,
    /// Follow symlinks below the paths. Off by default for safety: a rewrite
    /// changes the target, also outside the paths, and keeps the link. A
    /// symlink that is itself a path is always followed.
    #[serde(default)]
    pub follow_symlinks: bool,
    /// Ripgrep `--type` filter (e.g. `["rust", "ts"]`).
    #[serde(default)]
    pub types: Vec<String>,
    /// Ripgrep `--type-not` filter.
    #[serde(default)]
    pub types_not: Vec<String>,
    /// Ripgrep glob include/exclude (e.g. `["!vendor/**"]`), matched
    /// relative to each of `paths`. A file named in `paths` is always
    /// searched.
    #[serde(default)]
    pub globs: Vec<String>,
    /// Require at least N total matches. Defaults to 1 — set to 0 to
    /// allow zero-match runs explicitly.
    #[serde(default = "default_at_least")]
    pub at_least: Option<usize>,
    /// Require at most N total matches. None = unbounded.
    #[serde(default)]
    pub at_most: Option<usize>,
    /// Skip the convergence (idempotency) check.
    #[serde(default)]
    pub allow_non_convergent: bool,
    /// The `digest` a previous `recast_preview` returned. When set,
    /// apply refuses unless the tree still yields that exact plan — so
    /// what lands is what was reviewed, not a fresh rescan. Full
    /// 64-character digest; abbreviations are for reading.
    #[serde(default)]
    pub expect: Option<String>,
    /// Skip the syntax-regression guard. By default a rewrite whose
    /// output introduces new tree-sitter parse errors (in a file whose
    /// extension maps to a compiled grammar) is rejected.
    #[serde(default)]
    pub allow_syntax_errors: bool,
    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. By default such a file
    /// stops the run.
    #[serde(default)]
    pub split_hard_links: bool,
    /// Return at most this many bytes of diff. Defaults to 32768. Every
    /// file is still listed, and `diffs_truncated` says when some diff was
    /// cut or left out. 0 leaves out all of them.
    #[serde(default = "default_max_diff_bytes")]
    pub max_diff_bytes: usize,
    /// Skip files larger than this many bytes. Defaults to 10 MiB.
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    /// Refuse runs that would change more than this many files. Defaults
    /// to 1000.
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    /// Refuse runs that would read more than this many files. Defaults to
    /// 100000.
    #[serde(default = "default_max_scan")]
    pub max_scan: usize,
    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and listed in `skipped`. Binary
    /// files never stop a run.
    #[serde(default)]
    pub strict: bool,
}

/// Arguments for `recast_structural`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct StructuralArgs {
    /// Target language (rust, ts, tsx, js, python, bash, go, json, markdown).
    pub lang: String,
    /// Tree-sitter S-expression query. Mutually exclusive with
    /// `ast_pattern`; exactly one is required.
    #[serde(default)]
    pub query: Option<String>,
    /// Friendly `--ast` pattern in target-language source with `$NAME`
    /// / `$$$NAME` placeholders. Compiled to a tree-sitter Query by
    /// the engine. Mutually exclusive with `query`; exactly one is
    /// required.
    #[serde(default)]
    pub ast_pattern: Option<String>,
    /// Rewrite template; captures referenced as `$name` / `${name}`.
    pub template: String,
    /// Extend each match backward over its contiguous leading
    /// `#[attr]` / doc-comment siblings, so deleting an item also
    /// removes its attributes and docs instead of orphaning them. A
    /// blank line ends the run. Default false.
    #[serde(default)]
    pub include_leading_attrs: bool,
    /// Paths or globs to scan.
    #[serde(default = "default_paths")]
    pub paths: Vec<String>,
    /// Apply the changes. Default false = dry-run preview only.
    #[serde(default)]
    pub apply: bool,
    /// The `digest` a previous preview of this same call returned. When
    /// set, apply refuses unless the tree still yields that exact plan.
    #[serde(default)]
    pub expect: Option<String>,
    /// Shared filters (mirrors RewriteArgs).
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub no_ignore: bool,
    #[serde(default)]
    pub follow_symlinks: bool,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub types_not: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default = "default_at_least")]
    pub at_least: Option<usize>,
    #[serde(default)]
    pub at_most: Option<usize>,
    /// Skip the syntax-regression guard (see RewriteArgs).
    #[serde(default)]
    pub allow_syntax_errors: bool,
    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. By default such a file
    /// stops the run.
    #[serde(default)]
    pub split_hard_links: bool,
    /// Return at most this many bytes of diff. Defaults to 32768. Every
    /// file is still listed, and `diffs_truncated` says when some diff was
    /// cut or left out. 0 leaves out all of them.
    #[serde(default = "default_max_diff_bytes")]
    pub max_diff_bytes: usize,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    /// Refuse runs that would read more than this many files. Defaults to
    /// 100000.
    #[serde(default = "default_max_scan")]
    pub max_scan: usize,
    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and listed in `skipped`. Binary
    /// files never stop a run.
    #[serde(default)]
    pub strict: bool,
}

/// Arguments for `recast_recover`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RecoverArgs {
    /// Paths to sweep for leftover `.recast.bak.*` / `.tmp.*` siblings.
    #[serde(default = "default_paths")]
    pub paths: Vec<String>,
}

/// Arguments for `recast_search`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SearchArgs {
    /// Regex pattern to match. Required unless `lang` is set (structural search).
    #[serde(default)]
    pub pattern: Option<String>,
    /// Target language for structural search (rust, ts, tsx, js, python, bash, go, json, markdown).
    #[serde(default)]
    pub lang: Option<String>,
    /// Tree-sitter S-expression query (mutually exclusive with `ast_pattern`).
    #[serde(default)]
    pub query: Option<String>,
    /// Friendly structural pattern with `$NAME` placeholders (mutually exclusive with `query`).
    #[serde(default)]
    pub ast_pattern: Option<String>,
    /// Paths or globs to scan. Defaults to `["."]` if omitted.
    #[serde(default = "default_paths")]
    pub paths: Vec<String>,
    #[serde(default)]
    pub literal: bool,
    /// Match whole words only, as `rg --word-regexp` does.
    #[serde(default)]
    pub word: bool,
    #[serde(default)]
    pub ignore_case: bool,
    #[serde(default)]
    pub single_line: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub no_ignore: bool,
    #[serde(default)]
    pub follow_symlinks: bool,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub types_not: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default = "default_at_least")]
    pub at_least: Option<usize>,
    #[serde(default)]
    pub at_most: Option<usize>,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    /// Refuse runs that would read more than this many files. Defaults to
    /// 100000.
    #[serde(default = "default_max_scan")]
    pub max_scan: usize,
    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and listed in `skipped`. Binary
    /// files never stop a run.
    #[serde(default)]
    pub strict: bool,
}

impl SearchArgs {
    fn search_options(&self) -> SearchOptions {
        SearchOptions {
            pattern_options: PatternOptions {
                literal: self.literal,
                ignore_case: self.ignore_case,
                single_line: self.single_line,
                word: self.word,
            },
            walk_options: walk_options_from(
                self.hidden,
                self.no_ignore,
                self.follow_symlinks,
                &self.types,
                &self.types_not,
                &self.globs,
            ),
            at_least: self.at_least,
            at_most: self.at_most,
            max_bytes: self.max_bytes,
            max_files: self.max_files,
            max_scan: self.max_scan,
            strict: self.strict,
        }
    }

    fn paths_as_pathbufs(&self) -> Vec<PathBuf> {
        self.paths.iter().map(PathBuf::from).collect()
    }
}

/// Run the planner for a `RewriteArgs` call, picking the regex or
/// scripted variant based on whether a Rhai script was supplied.
/// Both `recast_preview` and `recast_apply` route through here so the
/// script-vs-template branching lives in one place.
fn plan_for(args: &RewriteArgs) -> Result<Plan, McpError> {
    let opts = args.plan_options()?;
    let paths = args.paths_as_pathbufs();
    let script = match (&args.script_source, &args.script_path) {
        (Some(_), Some(_)) => {
            return Err(invalid_args("supply either `script_source` or `script_path`, not both"));
        }
        (Some(src), None) => Some(ScriptRewriter::from_source(src).map_err(to_mcp_err)?),
        (None, Some(path)) => Some(ScriptRewriter::from_file(path).map_err(to_mcp_err)?),
        (None, None) => None,
    };
    match script {
        Some(s) => plan_rewrite_scripted(&args.pattern, &s, &paths, &opts).map_err(to_mcp_err),
        None => plan_rewrite(&args.pattern, &args.replacement, &paths, &opts).map_err(to_mcp_err),
    }
}

fn default_paths() -> Vec<String> {
    vec![".".to_owned()]
}

fn default_at_least() -> Option<usize> {
    Some(1)
}

fn default_max_bytes() -> u64 {
    DEFAULT_MAX_BYTES
}

fn default_max_files() -> usize {
    DEFAULT_MAX_FILES
}

fn default_max_scan() -> usize {
    DEFAULT_MAX_SCAN
}

fn default_max_diff_bytes() -> usize {
    json::DEFAULT_MAX_DIFF_BYTES
}

impl RewriteArgs {
    fn paths_as_pathbufs(&self) -> Vec<PathBuf> {
        self.paths.iter().map(PathBuf::from).collect()
    }

    fn plan_options(&self) -> Result<PlanOptions, McpError> {
        Ok(PlanOptions {
            pattern_options: PatternOptions {
                literal: self.literal,
                ignore_case: self.ignore_case,
                single_line: self.single_line,
                word: self.word,
            },
            walk_options: walk_options_from(
                self.hidden,
                self.no_ignore,
                self.follow_symlinks,
                &self.types,
                &self.types_not,
                &self.globs,
            ),
            at_least: self.at_least,
            at_most: self.at_most,
            allow_non_convergent: self.allow_non_convergent,
            allow_syntax_errors: self.allow_syntax_errors,
            split_hard_links: self.split_hard_links,
            max_bytes: self.max_bytes,
            max_files: self.max_files,
            max_scan: self.max_scan,
            strict: self.strict,
        })
    }
}

/// One scope of a batch: the paths it covers and the renames inside it.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct BatchArgsRule {
    /// Paths or globs this rule's renames apply to.
    pub paths: Vec<String>,
    /// Old name -> new name, scoped to `paths`.
    pub rename: std::collections::BTreeMap<String, String>,
}

/// Arguments for `recast_batch`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct BatchArgs {
    /// The scoped rules. Order does not matter.
    pub rewrites: Vec<BatchArgsRule>,
    #[serde(default)]
    pub apply: bool,
    #[serde(default)]
    pub expect: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub no_ignore: bool,
    #[serde(default)]
    pub follow_symlinks: bool,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub types_not: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default = "default_at_least")]
    pub at_least: Option<usize>,
    #[serde(default)]
    pub at_most: Option<usize>,
    #[serde(default)]
    pub allow_syntax_errors: bool,
    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. By default such a file
    /// stops the run.
    #[serde(default)]
    pub split_hard_links: bool,
    /// Return at most this many bytes of diff. Defaults to 32768. Every
    /// file is still listed, and `diffs_truncated` says when some diff was
    /// cut or left out. 0 leaves out all of them.
    #[serde(default = "default_max_diff_bytes")]
    pub max_diff_bytes: usize,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    /// Refuse runs that would read more than this many files. Defaults to
    /// 100000.
    #[serde(default = "default_max_scan")]
    pub max_scan: usize,
    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and listed in `skipped`. Binary
    /// files never stop a run.
    #[serde(default)]
    pub strict: bool,
}

impl BatchArgs {
    fn plan_options(&self) -> PlanOptions {
        PlanOptions {
            pattern_options: PatternOptions::default(),
            walk_options: walk_options_from(
                self.hidden,
                self.no_ignore,
                self.follow_symlinks,
                &self.types,
                &self.types_not,
                &self.globs,
            ),
            at_least: self.at_least,
            at_most: self.at_most,
            // Each rule's map validated its own stability when built.
            allow_non_convergent: true,
            allow_syntax_errors: self.allow_syntax_errors,
            split_hard_links: self.split_hard_links,
            max_bytes: self.max_bytes,
            max_files: self.max_files,
            max_scan: self.max_scan,
            strict: self.strict,
        }
    }
}

/// Arguments for `recast_rename`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RenameArgs {
    /// Old name -> new name. Every entry lands in a single pass, so
    /// dependent renames cannot feed each other. Names match as whole
    /// words and are taken literally, not as regexes.
    pub renames: std::collections::BTreeMap<String, String>,
    /// Paths or globs to scan.
    #[serde(default = "default_paths")]
    pub paths: Vec<String>,
    /// Apply the changes. Default false = dry-run preview only.
    #[serde(default)]
    pub apply: bool,
    /// The `digest` a previous preview of this same call returned. When
    /// set, apply refuses unless the tree still yields that exact plan.
    #[serde(default)]
    pub expect: Option<String>,
    /// Shared filters (mirrors RewriteArgs).
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub no_ignore: bool,
    #[serde(default)]
    pub follow_symlinks: bool,
    #[serde(default)]
    pub types: Vec<String>,
    #[serde(default)]
    pub types_not: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default = "default_at_least")]
    pub at_least: Option<usize>,
    #[serde(default)]
    pub at_most: Option<usize>,
    #[serde(default)]
    pub allow_syntax_errors: bool,
    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. By default such a file
    /// stops the run.
    #[serde(default)]
    pub split_hard_links: bool,
    /// Return at most this many bytes of diff. Defaults to 32768. Every
    /// file is still listed, and `diffs_truncated` says when some diff was
    /// cut or left out. 0 leaves out all of them.
    #[serde(default = "default_max_diff_bytes")]
    pub max_diff_bytes: usize,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: u64,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    /// Refuse runs that would read more than this many files. Defaults to
    /// 100000.
    #[serde(default = "default_max_scan")]
    pub max_scan: usize,
    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and listed in `skipped`. Binary
    /// files never stop a run.
    #[serde(default)]
    pub strict: bool,
}

impl RenameArgs {
    fn paths_as_pathbufs(&self) -> Vec<PathBuf> {
        self.paths.iter().map(PathBuf::from).collect()
    }

    fn plan_options(&self) -> PlanOptions {
        PlanOptions {
            pattern_options: PatternOptions::default(),
            walk_options: walk_options_from(
                self.hidden,
                self.no_ignore,
                self.follow_symlinks,
                &self.types,
                &self.types_not,
                &self.globs,
            ),
            at_least: self.at_least,
            at_most: self.at_most,
            // A rename map validates its own stability when built; the
            // per-file idempotency probe would reject exactly the swaps
            // and chains this mode exists to allow.
            allow_non_convergent: true,
            allow_syntax_errors: self.allow_syntax_errors,
            split_hard_links: self.split_hard_links,
            max_bytes: self.max_bytes,
            max_files: self.max_files,
            max_scan: self.max_scan,
            strict: self.strict,
        }
    }
}

impl StructuralArgs {
    fn paths_as_pathbufs(&self) -> Vec<PathBuf> {
        self.paths.iter().map(PathBuf::from).collect()
    }

    fn plan_options(&self) -> Result<PlanOptions, McpError> {
        Ok(PlanOptions {
            pattern_options: PatternOptions::default(),
            walk_options: walk_options_from(
                self.hidden,
                self.no_ignore,
                self.follow_symlinks,
                &self.types,
                &self.types_not,
                &self.globs,
            ),
            at_least: self.at_least,
            at_most: self.at_most,
            allow_non_convergent: true,
            allow_syntax_errors: self.allow_syntax_errors,
            split_hard_links: self.split_hard_links,
            max_bytes: self.max_bytes,
            max_files: self.max_files,
            max_scan: self.max_scan,
            strict: self.strict,
        })
    }
}

fn walk_options_from(
    hidden: bool,
    no_ignore: bool,
    follow_symlinks: bool,
    types: &[String],
    types_not: &[String],
    globs: &[String],
) -> WalkOptions {
    WalkOptions {
        hidden,
        no_ignore,
        follow_symlinks,
        types: types.to_vec(),
        types_not: types_not.to_vec(),
        globs: globs.to_vec(),
    }
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;

/// MCP error for caller-side mistakes (mutual-exclusion violation,
/// missing required field). Distinguishes "agent sent bad args" from
/// "engine returned a typed error" so the agent's recovery branches
/// stay separable.
fn invalid_args(msg: &str) -> McpError {
    McpError::invalid_params(msg.to_owned(), None)
}

/// Convert a `recast-core::Error` into an `McpError` while preserving
/// the typed kind so callers can branch on the error variant without
/// string-matching. The MCP error payload carries `{kind, message}` —
/// agents can dispatch on `kind` programmatically.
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

/// The one [`Remedy`] that is a tool to call and not an argument to set.
const RECOVER_TOOL: &str = "recast_recover";

/// This server's spelling of a [`Remedy`], or `None` when the knob has
/// no MCP argument.
///
/// `ForceLock` is deliberately absent. A crashed holder releases its
/// `flock` on exit, so a held lock always means a *live* peer is
/// mid-apply; the only thing forcing could do for an agent is barge
/// into someone else's two-phase commit. An empty remedy list is the
/// honest answer — wait and retry, or stop and ask.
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
        Remedy::Recover => Some(RECOVER_TOOL),
        Remedy::Threads => None,
        Remedy::ForceLock => None,
    }
}

/// Report `plan`. With `apply`, check the approval and write it first.
fn finish(
    plan: &Plan,
    apply: bool,
    expect: Option<&str>,
    max_diff_bytes: usize,
) -> Result<Content, McpError> {
    if !apply {
        return Content::json(json::from_plan(plan, max_diff_bytes));
    }
    verify_digest(expect, plan)?;
    let outcome = apply_changes(plan).map_err(to_mcp_err)?;
    Content::json(json::from_apply(plan, &outcome, max_diff_bytes))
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

fn to_mcp_err(err: recast_core::Error) -> McpError {
    let remedies: Vec<&'static str> =
        err.remedies().iter().copied().filter_map(remedy_arg).collect();
    let hint = match &remedies[..] {
        [] => String::new(),
        [RECOVER_TOOL] => format!("; call {RECOVER_TOOL}"),
        arguments => format!("; set {}", arguments.join(" or ")),
    };
    let mut data = serde_json::json!({ "kind": err.kind(), "remedies": remedies });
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
    McpError::invalid_params(format!("recast: {err}{hint}"), Some(data))
}
