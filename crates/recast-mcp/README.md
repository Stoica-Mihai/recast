# recast-mcp

[![crates.io](https://img.shields.io/crates/v/recast-mcp.svg?label=recast-mcp)](https://crates.io/crates/recast-mcp)
[![crates.io](https://img.shields.io/crates/v/recast-core.svg?label=recast-core)](https://crates.io/crates/recast-core)
[![docs.rs](https://img.shields.io/docsrs/recast-core)](https://docs.rs/recast-core)
[![license](https://img.shields.io/crates/l/recast-mcp.svg)](https://github.com/Stoica-Mihai/recast/blob/main/LICENSE)

Model Context Protocol server exposing [recast](https://github.com/Stoica-Mihai/recast)'s
safe, rollback-capable, multi-file rewrite engine to MCP-aware AI agents
(Claude Desktop, Cursor, Continue, Cline, Aider, custom MCP clients).

Same engine as `recast-cli`, library-linked — no subprocess hop, no
CLI string assembly on the agent side, no version skew between
client and engine.

## Install

```bash
cargo install recast-mcp
```

Pre-built binaries for Linux (x86_64 / aarch64, gnu + musl) are also
attached to each
[GitHub release](https://github.com/Stoica-Mihai/recast/releases). Only
Linux is supported.

## Configure your MCP client

The server speaks JSON-RPC over stdio. Add one entry to your client's
MCP config.

**Claude Desktop** (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "recast": { "command": "recast-mcp" }
  }
}
```

**Cursor** (`.cursor/mcp.json` in your project, or `~/.cursor/mcp.json` globally):

```json
{
  "mcpServers": {
    "recast": { "command": "recast-mcp" }
  }
}
```

**Continue / Cline / other MCP clients:** same shape — point at the
`recast-mcp` binary on `PATH`. Restart the client.

### Limit the server to a folder

Without an argument the server goes to any path that the agent names. With
`--root`, once for each folder, it refuses every path that leads out of them:

```json
{
  "mcpServers": {
    "recast": { "command": "recast-mcp", "args": ["--root", "/home/me/project"] }
  }
}
```

This guards against a mistake of the agent and is not a sandbox. See [what it
covers](https://stoica-mihai.github.io/recast/safety.html#keep-the-mcp-server-in-a-folder).

## Tools exposed

| Tool | Purpose |
|---|---|
| `recast_preview`    | Dry-run a regex rewrite, return per-file plan + unified diffs. |
| `recast_apply`      | Apply a regex rewrite to disk. Two-phase commit with rollback. |
| `recast_rename`     | N whole-word renames in a single pass, so dependent renames can't collapse into each other. |
| `recast_batch`      | The same name renamed differently per path scope, in one preview and one apply. |
| `recast_structural` | Tree-sitter `--ast` rewrite (dry-run or apply). Friendly `fn $NAME() {}` patterns supported. |
| `recast_search`     | Find match locations (file/line/col/snippet/capture) without rewriting. |

`tools/list` marks `recast_preview` and `recast_search` as read-only
(`readOnlyHint`), so a client can treat them differently. Every other tool
is marked as one that can write, also those that write only with `apply`
set.

Every tool that rewrites answers a preview and an apply with the list of
files, each with its match count and its unified diff. The diffs of one
answer hold at most 32768 bytes together; `max_diff_bytes` changes that.
Past the limit `diffs_truncated` is `true` and every file is still listed. An
apply with `expect` lists no diff unless `max_diff_bytes` is given.
See the [JSON schema](https://stoica-mihai.github.io/recast/json-schema.html#the-size-limit).

Every answer also has `skipped`: how many files could not be searched, and
which ones may hold matches, because they are not UTF-8, too large or
unreadable. `strict: true` makes the call fail on one instead.

A call with a missing argument, one of the wrong type or one that the tool
does not have is refused before anything is read, with the `kind`
`invalid_arguments`. `recast_preview` and `recast_apply` need a
`replacement` or a script: only `"replacement": ""` deletes the matches.

Both also take a list of `edits` in place of one `pattern`, for several
different edits to the same files with one preview, one digest and one apply:

```json
{ "edits": [
    { "pattern": "width", "replacement": "height" },
    { "pattern": "height", "replacement": "width" }
], "paths": ["src/"] }
```

See [Several changes at
once](https://stoica-mihai.github.io/recast/batch-mode.html#a-list-of-edits).

Engine errors propagate as MCP errors with a stable `kind`
discriminator (`too_few_matches`, `non_convergent_replacement`, `io`, …) — agents
branch on `kind` instead of string-matching messages. The message starts with
it too, as in `recast: too_few_matches: ...`, because some clients, such as
Claude Code, show the agent only the message.

When nothing matched, the error also has `near_misses`: how many matches there
would be ignoring case, without `word`, or in hidden and ignored files.
`remedies` names the arguments that would bring them in. See the
[JSON schema](https://stoica-mihai.github.io/recast/json-schema.html#near_misses).

## Make the agent actually use it

Installing the server is half the job — the LLM still has to *pick*
recast over its default `Edit` / `write_file` muscle memory. Drop the
[agent-rules snippet] into your project's instructions file
(`AGENTS.md`, `CLAUDE.md`, `.cursor/rules`, `.clinerules`, …) so the
agent's system prompt carries the decision rule:

> If you're about to make the same syntactic change in 3+ files, call
> `recast_preview` first. Don't fall back to per-file `Edit` if it
> returns 0 matches — iterate the pattern.

[agent-rules snippet]: https://stoica-mihai.github.io/recast/agent-rules.html

## Why agents reach for it

Multi-file rewrites driven by `write_file` loops, `sed`, or python
heredocs share two silent failure modes:

- **Silent zero-match.** The pattern doesn't fire; nothing changes;
  the agent reports success. `recast_preview` / `recast_apply`
  default to `at_least=1` so zero-match runs surface as typed
  errors.
- **Non-idempotent re-runs.** The pattern matches its own
  replacement (e.g. `a` → `aa`), so re-running corrupts the tree.
  The engine refuses non-convergent patterns before any write.

Plus a rollback-capable apply (two-phase commit, rollback on any
per-file failure), structured JSON output, and
typed error variants that survive language-agnostic agent loops.

## Example invocations

Once the server is wired into your client, the agent invokes tools
directly. As a human, you can poke the server via the official MCP
inspector:

```bash
npx @modelcontextprotocol/inspector recast-mcp
```

Or with raw JSON-RPC over stdio for smoke testing:

```bash
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke","version":"0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  | recast-mcp
```

## Related crates

- [`recast-cli`](https://crates.io/crates/recast-cli) — same engine
  for humans on the shell.
- [`recast-core`](https://crates.io/crates/recast-core) — the engine
  library both binaries embed.

## License

MIT. See [LICENSE](https://github.com/Stoica-Mihai/recast/blob/main/LICENSE).
