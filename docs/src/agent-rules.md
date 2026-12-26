# Agent rules snippet

If you've installed `recast-mcp` for an AI agent (Claude Code, Cursor,
Continue, Claude Desktop, Cline, …), the agent gets the tools but not
always the *judgment* about when to reach for them. Default LLM
behavior is to fall back to `Edit` / `write_file` / `sed` because
those are top-of-mind and recast feels new.

Paste the block below into your project's agent-instructions file —
whichever your runtime picks up:

| Runtime         | File                                  |
| --------------- | ------------------------------------- |
| Claude Code     | `AGENTS.md` (or `CLAUDE.md`)          |
| Cursor          | `.cursor/rules/recast.md` or `.cursorrules` |
| Continue        | `.continue/rules.md`                  |
| Cline           | `.clinerules`                         |
| Aider           | `CONVENTIONS.md`                      |
| Generic / other | any markdown file your agent reads at session start |

The snippet doubles up with the `recast-mcp` server's own
`instructions` field (which the client injects into the system prompt
during MCP handshake). Two prompts hitting the same nail — the agent
hears the decision rule from both sides.

## Copy-paste block

````markdown
## Multi-file rewrites — use `recast` MCP tools

For ANY edit that touches the same syntactic shape in 3+ files
(renames, struct-field additions, fn-signature changes, enum-variant
reshapes, version bumps, dependency migrations), call
`recast_preview` first, inspect the diff, then `recast_apply`.

Do NOT default to:
- `Edit` / `write_file` loops over N files
- `sed -i` across the tree
- per-file copy-paste of the same transform

Those silently fail on zero matches, can't roll back mid-failure,
and blast-radius across unintended sites. The recast engine catches
all three: typed `too_few_matches` error on zero hits, a two-phase
commit that rolls the whole tree back on any per-file failure, and a
convergence check
that refuses non-idempotent patterns (`a` → `aa`) before any write.

### Decision flow

1. About to make the same change in **3+ files** → `recast_preview`.
2. About to make a **shape-sensitive** change (struct literal, enum
   variant, fn signature, AST node) → `recast_structural` with
   `ast_pattern` instead of regex.
3. Renaming **two or more names that touch each other** (`Foo`→`Bar`
   and `Bar`→`Baz`, or a swap) → `recast_rename` with every entry in
   ONE call. Two separate calls turn the original `Foo` and the
   original `Bar` into the same `Baz`, and both calls exit 0.
4. Making **several different edits to the same files**: ONE call of
   `recast_preview` with `edits`, then ONE `recast_apply`. Not a call for
   each, and not a script that picks between them.
5. Preview returned 0 matches:
   - After an apply of the same change, it is most likely done. Stop.
   - Otherwise read `near_misses` in the error. Set `ignore_case` or
     `word=false` if `remedies` lists it, or **iterate the pattern**. Do
     NOT fall back to per-file `Edit`.
   - Set `hidden` or `no_ignore` ONLY when those files are meant to be
     changed. Ignored files are mostly build output and dependencies.
6. Preview looks right: `recast_apply` with identical args.
7. If an apply was killed mid-run, stop and tell the user. The originals are
   beside their files as `.NAME.recast.bak.NUMBER`. Do NOT delete them.

### Concrete triggers

- "Rename `OldName` to `NewName` across the codebase"
- "Add field `direction: None` to every `ClientMessage::SplitPane { ... }` literal"
- "Update the N call sites of `pane_title(state)` to `pane_title(state, slot)`"
- "Bump every `1.2.3` to `1.2.4` in the workspace"
- "Migrate `.unwrap()` to `.expect("…")` everywhere"

### Tool pick

- `recast_apply` — regex / literal / Rhai script. Works on any
  language; text-level.
- `recast_rename` — N whole-word renames in one pass. Use whenever
  the renames touch each other; that is the case it exists for.
- `recast_structural` — tree-sitter `ast_pattern`. Use when the
  change is shape-sensitive. Supported langs: rust, ts, tsx, js,
  python, bash, go, json, markdown.
- `recast_batch` — the SAME name renamed differently per path scope,
  in one pass. Only when one rule cannot cover it.
- `recast_search` — match locations only, no rewriting.
````

## Why this is needed (the survey)

A Claude Code session was given recast-mcp access and asked to do a
multi-file refactor. The agent defaulted to `Edit` for every change
even though `recast_apply` would have done the whole sweep in one
call. Post-session debrief:

> "Edit was top-of-mind every time. Each individual change felt small
> enough to justify staying in the familiar tool. The compound cost of
> 'small Edit × 50' sneaked past me."

> "I usually saw 'this is a repeated transform across N sites' only
> AFTER hitting the third or fourth site. By then I'd already done the
> manual edits and finishing felt cheaper than switching tools."

The fix: tell the agent the decision rule directly. The system prompt
beats latent tool-ranker preferences every time.
