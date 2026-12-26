//! MCP tool surface for the recast engine.
//!
//! Six tools, 1:1 with the planner API:
//! - `recast_preview` — dry-run a regex rewrite, return the per-file plan.
//! - `recast_apply` — apply a regex rewrite to disk, with rollback.
//! - `recast_rename` — N whole-word renames in a single pass.
//! - `recast_batch` — renames that differ per path scope, one pass.
//! - `recast_structural` — same shape via tree-sitter `--ast` patterns.
//! - `recast_search` — match locations, no rewriting.
//!
//! Each tool wraps the corresponding `recast-core` entry point directly
//! — no subprocess, no JSON parse round-trip. Engine errors are
//! converted to `McpError` with the original `kind` and message
//! preserved so callers can branch on guard violations vs. IO errors
//! vs. parse failures without string matching.

use std::path::PathBuf;

use recast_core::{
    Batch, BatchRule, Language, Plan, Remedy, RenameMap, ScriptRewriter, WorkspaceLock,
    acquire_workspace_lock_for_paths, apply_changes, compile_friendly_query, json, plan_batch,
    plan_rename, plan_rewrite, plan_rewrite_scripted, plan_search, plan_structural_rewrite,
    plan_structural_search,
};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, Content, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo,
};
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};

use crate::arguments::{BatchArgs, RenameArgs, RewriteArgs, SearchArgs, StructuralArgs, WriteArgs};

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
                       complete. A binary file is in `files` only if it is itself one of \
                       `paths`, and is otherwise only counted.\n\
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
                       ESCAPES: write `replacement` as an ordinary JSON string. `\\n` in it is \
                       a newline and `\\t` a tab; `\\\\n` is a backslash and an n. `$1` and \
                       `${name}` stand for groups, unless `literal` is set.\n\
                       \n\
                       EXAMPLES:\n\
                       Rename `OldName` → `NewName` across src/ (literal):\n\
                       \x20  { \"pattern\":\"OldName\", \"replacement\":\"NewName\",\n\
                       \x20    \"paths\":[\"src/\"], \"literal\":true }\n\
                       \n\
                       Add `slot` to every `pane_title(x)` with one simple argument. A pattern \
                       that also matched `pane_title(x, slot)` would be refused, because a second \
                       run would add it again:\n\
                       \x20  { \"pattern\":\"pane_title\\\\(([^(),]+)\\\\)\",\n\
                       \x20    \"replacement\":\"pane_title($1, slot)\" }\n\
                       \n\
                       Raise the last number of every version with a Rhai script. Each run \
                       raises it again, so the check for that has to be off:\n\
                       \x20  { \"pattern\":\"(\\\\d+\\\\.\\\\d+\\\\.)(\\\\d+)\",\n\
                       \x20    \"script_source\":\"captures[1] + (parse_int(captures[2]) + 1)\",\n\
                       \x20    \"allow_non_convergent\":true }\n\
                       \n\
                       For shape-sensitive rewrites (struct literals, enum variants, fn \
                       signatures) use `recast_structural` instead — regex on AST shapes is \
                       fragile."
    )]
    async fn recast_preview(
        &self,
        Parameters(args): Parameters<RewriteArgs>,
    ) -> Result<CallToolResult, McpError> {
        let report = finish(&plan_for(&args)?, false, &args.write)?;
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
                       ESCAPES: as in `recast_preview`. `\\n` in `replacement` is a newline.\n\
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
                       An apply that is KILLED cannot undo itself. It leaves each original beside \
                       its file as `.NAME.recast.bak.NUMBER`. Tell the user, and do not delete \
                       them.\n\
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
        let _lock = lock_to_write(true, &args.paths)?;
        let report = finish(&plan_for(&args)?, true, &args.write)?;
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
                       WHAT IS LOST: the template replaces the whole matched node. `fn $NAME() {}` \
                       also matches `pub async fn f() -> T {}`, and a template without them \
                       deletes `pub`, `async` and `-> T`. To change one part and keep the rest, \
                       use `query` and name that part `@root`.\n\
                       \n\
                       EXAMPLES:\n\
                       Rename every fn without parameters from `foo` to `foo_v2`. This changes \
                       the definitions, not the calls:\n\
                       \x20  { \"lang\":\"rust\",\n\
                       \x20    \"query\":\"(function_item name: (identifier) @root parameters: \
                       (parameters) @p (#eq? @p \\\"()\\\") (#not-match? @root \\\"_v2$\\\"))\",\n\
                       \x20    \"template\":\"${root}_v2\", \"apply\":true }\n\
                       \n\
                       Add `direction: None` to every `ClientMessage::SplitPane { ... }` literal \
                       without a `direction`:\n\
                       \x20  { \"lang\":\"rust\",\n\
                       \x20    \"query\":\"(struct_expression name: (_) @name body: \
                       (field_initializer_list \\\"{\\\" @root) @body \
                       (#eq? @name \\\"ClientMessage::SplitPane\\\") \
                       (#not-match? @body \\\"direction:\\\"))\",\n\
                       \x20    \"template\":\"{ direction: None,\", \"apply\":true }\n\
                       \n\
                       Delete `fn old_test()` with its attributes and doc comments:\n\
                       \x20  { \"lang\":\"rust\", \"ast_pattern\":\"fn old_test() { $$$BODY }\",\n\
                       \x20    \"template\":\"\", \"include_leading_attrs\":true, \"apply\":true }\n\
                       \n\
                       DELETING ITEMS: set `include_leading_attrs:true` to also remove the \
                       `#[attr]`, `///` and `/** */` directly above the item. Without it, \
                       deleting `fn foo` leaves an orphaned `#[test]` / `///` behind (valid \
                       syntax, so the syntax guard won't catch it). What is above a blank line \
                       stays, and so do `//!`, `/*! */` and plain comments.\n\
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
            &args.write.plan_options(&args.scan),
            args.include_leading_attrs,
        )
        .map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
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
        let map = RenameMap::new(args.renames.into_iter().collect()).map_err(to_mcp_err)?;
        let _lock = lock_to_write(args.apply, &args.paths)?;
        // A map checks itself for growth. The check of each file would refuse
        // the swaps and chains that this tool is for.
        let opts = args.write.plan_options(&args.scan);
        let plan = plan_rename(&map, &args.paths, &opts).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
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
        for (index, rule) in args.rewrites.into_iter().enumerate() {
            let map = RenameMap::new(rule.rename.into_iter().collect())
                .map_err(|e| invalid_args(&format!("rule {} of the batch: {e}", index + 1)))?;
            rules.push(BatchRule { paths: rule.paths, map });
        }
        let batch = Batch::new(rules).map_err(to_mcp_err)?;

        let paths: Vec<PathBuf> =
            batch.rules().iter().flat_map(|rule| rule.paths.iter().cloned()).collect();
        let _lock = lock_to_write(args.apply, &paths)?;
        // The map of each rule has checked itself for growth.
        let opts = args.write.plan_options(&args.scan);
        let plan = plan_batch(&batch, &opts).map_err(to_mcp_err)?;
        let report = finish(&plan, args.apply, &args.write)?;
        Ok(CallToolResult::success(vec![report]))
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
                       `{\"lang\": \"rust\", \"ast_pattern\": \"fn $NAME($$$ARGS) { $$$BODY }\", \
                       \"paths\": [\"src/\"]}`"
    )]
    async fn recast_search(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let opts = args.search_options();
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
                 - `recast_search` for finding definitions/usages/callsites without rewriting. \
                 Returns structured locations with capture names for structural queries. Prefer \
                 over grep for structured output and AST-aware queries.\n\
                 \n\
                 SAFETY ALREADY ON: two-phase commit with rollback on per-file \
                 failure, convergence check (refuses `a` → `aa`), `at_least=1` guard \
                 (refuses silent zero-match runs), syntax-regression guard (refuses rewrites \
                 that introduce new tree-sitter parse errors; `allow_syntax_errors` to \
                 override), workspace lock.\n\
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
                 original text, each with the `backup` that holds it. Stop and tell the user.\n\
                 - `kind: \"apply_leftover\"`: the path is a `.NAME.recast.bak.NUMBER` or \
                 `.NAME.recast.tmp.NUMBER` file that an earlier apply left, most likely because \
                 it was killed. A backup holds the original text of NAME. Tell the user, and do \
                 not delete it."
                    .to_owned(),
            )
    }
}

/// Run the planner for a `RewriteArgs` call, picking the regex or
/// scripted variant based on whether a Rhai script was supplied.
/// Both `recast_preview` and `recast_apply` route through here so the
/// script-vs-template branching lives in one place.
fn plan_for(args: &RewriteArgs) -> Result<Plan, McpError> {
    let opts = args.plan_options();
    let paths = &args.paths;
    let script = match (&args.script_source, &args.script_path) {
        (Some(_), Some(_)) => {
            return Err(invalid_args("supply either `script_source` or `script_path`, not both"));
        }
        (Some(src), None) => Some(ScriptRewriter::from_source(src).map_err(to_mcp_err)?),
        (None, Some(path)) => Some(ScriptRewriter::from_file(path).map_err(to_mcp_err)?),
        (None, None) => None,
    };
    match script {
        Some(s) => plan_rewrite_scripted(&args.pattern, &s, paths, &opts).map_err(to_mcp_err),
        None => plan_rewrite(&args.pattern, &args.replacement, paths, &opts).map_err(to_mcp_err),
    }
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
        Remedy::Threads => None,
        Remedy::ForceLock => None,
    }
}

/// Report `plan`. With `apply`, check the approval and write it first.
fn finish(plan: &Plan, apply: bool, args: &WriteArgs) -> Result<Content, McpError> {
    if !apply {
        return Content::json(json::from_plan(plan, args.max_diff_bytes));
    }
    verify_digest(args.expect.as_deref(), plan)?;
    let outcome = apply_changes(plan).map_err(to_mcp_err)?;
    Content::json(json::from_apply(plan, &outcome, args.max_diff_bytes))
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
    let hint = if remedies.is_empty() {
        String::new()
    } else {
        format!("; set {}", remedies.join(" or "))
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
