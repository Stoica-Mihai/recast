# recast

> **recast is retired.** It was made when coding agents wrote long scripts to
> change many files. Current models do most of these edits well with ordinary
> tools. `0.3.0` still works, but no fixes or new features are planned.

[![crates.io](https://img.shields.io/crates/v/recast-cli.svg?label=recast-cli)](https://crates.io/crates/recast-cli)
[![recast-mcp](https://img.shields.io/crates/v/recast-mcp.svg?label=recast-mcp)](https://crates.io/crates/recast-mcp)
[![recast-core](https://img.shields.io/crates/v/recast-core.svg?label=recast-core)](https://crates.io/crates/recast-core)
[![docs.rs](https://img.shields.io/docsrs/recast-core)](https://docs.rs/recast-core)
[![CI](https://github.com/Stoica-Mihai/recast/actions/workflows/ci.yml/badge.svg)](https://github.com/Stoica-Mihai/recast/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/recast-cli.svg)](./LICENSE)

CLI for safe, rollback-capable, transparent multi-file text rewrites. Pure Rust.
Tuned for LLM coding agents driving mechanical edits; equally usable by
humans for mechanical refactors.

`recast` differs from `sed` / `sd` / a Python heredoc in seven places:

1. **Match-required guard.** Default `--at-least 1` exits non-zero when
   nothing matches. Silent no-match is impossible by default — pass
   `--at-least 0` to allow a no-op run, such as re-running a finished
   rewrite from a retry loop.
2. **Idempotency check.** Refuses non-convergent rewrites — a pattern
   like `a` → `aa` that grows the file on every run.
3. **Syntax-regression guard.** For files with a tree-sitter grammar,
   refuses a rewrite whose output introduces new parse errors (a greedy
   regex stranding a brace). Syntactic only; override with
   `--allow-syntax-errors`.
4. **Rollback-capable apply.** Two-phase commit (sibling temp + fsync + rename)
   with rollback if any per-file step fails.
5. **Agent-friendly JSON.** `--json` emits a single-line,
   schema-locked report for plan / apply / check / error.
6. **Three pattern modes.** Regex (default), Rhai script callback
   (`--script`), or tree-sitter structural (`--lang` + `--query` /
   `--ast`).
7. **Reviewed-plan approval.** Preview prints a digest of everything it
   scanned; `--expect DIGEST` refuses to apply unless the tree still
   yields that same plan, so a file that changed between the two runs
   cannot join the change set unreviewed.

Status: retired. The last release is v0.3.0. All phases of [`PLAN.md`](./PLAN.md) landed.

- 📦 Install: `cargo install recast-cli` ([crates.io/recast-cli](https://crates.io/crates/recast-cli))
- 🤖 MCP server: `cargo install recast-mcp` ([crates.io/recast-mcp](https://crates.io/crates/recast-mcp))
- 📚 Library: [crates.io/recast-core](https://crates.io/crates/recast-core) · [docs.rs/recast-core](https://docs.rs/recast-core)
- 📥 Pre-built binaries: [GitHub Releases](https://github.com/Stoica-Mihai/recast/releases)
- 📖 Hosted docs: <https://stoica-mihai.github.io/recast/>
- 🛠 Operating manual: [`AGENTS.md`](./AGENTS.md)

## Install

### Pre-built binary

Download the matching artifact for your platform from
[Releases](https://github.com/Stoica-Mihai/recast/releases/latest):

| OS                | Targets                                                  |
|-------------------|----------------------------------------------------------|
| Linux x86_64      | `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`  |
| Linux aarch64     | `aarch64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`|

Only Linux is supported. macOS is not built or tested since 0.3.0.

The `musl` builds are statically linked — drop into an Alpine container
or distroless image without a glibc dependency.

### Cargo install (from crates.io)

```bash
cargo install recast-cli              # full feature set
cargo install recast-cli --no-default-features --features lang-rust  # slim
```

The crate on crates.io is named `recast-cli` (the bare `recast` name was
already taken by an unrelated serialization-format library). The
installed binary is still called `recast` — that's the command name
everything in this README uses.

### Cargo install (from source)

```bash
git clone https://github.com/Stoica-Mihai/recast
cd recast
cargo install --path crates/recast            # full feature set
```

Stock install ships every grammar, the Rhai script engine, and JSON
output. Opt out via `--no-default-features` and pick only the features
you want (see [§ Cargo features](#cargo-features)).

## Usage

```bash
recast [OPTIONS] <PATTERN> <REPLACEMENT> [PATHS]...
```

### Diff preview (default)

```bash
recast 'OldName' 'NewName' src/
```

Prints a unified diff per file plus a summary line. No writes.

### Rollback-capable apply

```bash
recast --apply 'OldName' 'NewName' src/
```

Two-phase commit: each file is written to a sibling temp + fsync, then
renamed into place. A failure mid-rename triggers reverse-rename of every
already-renamed file from its backup, leaving the tree bit-identical to
the pre-image.

### CI gate

```bash
recast --check 'TODO' 'FIXME' .
# exit 0: nothing would change
# exit 1: at least one file would change
```

### Capture groups

```bash
recast 'fn (\w+)_old\b' 'fn ${1}_new' src/
```

`$1`, `${name}` interpolated; use `--literal` (`-L`) to disable
interpolation. A group the pattern does not have is refused, and `$1_new`
names a group called `1_new`, so write `${1}_new`.

### Whole words

```bash
recast --apply --word 'foo' 'X' src/                 # skips `foobar`
recast --apply --literal --word 'Outcome' 'ReadOutcome' src/
```

`--word` (`-w`) has the same semantics as `rg --word-regexp`. It is the
usual fix when a prefix rename is rejected as non-convergent, because the
replacement no longer re-matches the pattern.

### Dependent renames

```bash
recast --apply --rename 'Foo=Bar' --rename 'Bar=Baz' src/
```

Run as two separate commands, `Foo`→`Bar` then `Bar`→`Baz` turns the
original `Foo` *and* the original `Bar` into `Baz` — both runs exit 0 and
every guard passes, because each is convergent on its own. `--rename`
applies the whole map in one pass, so the two stay apart. Permutations
(`Foo=Bar`, `Bar=Foo`) and chains are accepted and reported as correct
exactly once; a map that feeds itself (`Foo=Foo Bar`) is refused. See
[Rename mode](https://stoica-mihai.github.io/recast/rename-mode.html).

### Several changes at once

```bash
recast --apply --batch rewrites.json
```

```json
{
  "rewrites": [
    {"paths": ["src/glob"],   "rename": {"Outcome": "GlobOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}},
    {"paths": ["src"], "edits": [
      {"pattern": "parse\\((\\w+)\\)", "replacement": "parse($1, mode)"},
      {"pattern": "use old;", "replacement": "use new;", "literal": true}
    ]}
  ]
}
```

One identifier with a different new name per scope, or several edits, in
one preview and one apply. Every rule and every edit sees the same original
snapshot of each file, never another one's output, so their order cannot
change the result. Each has to match, and if two claim the same text the
whole batch refuses before any write. See [Several changes at
once](https://stoica-mihai.github.io/recast/batch-mode.html).

### Approve the plan you reviewed

```bash
recast --literal --word Outcome ReadOutcome src/
# recast: 1 file(s) would change, 1 match(es) across 2 scanned.
# recast: apply exactly this with --expect 590d1f22…1e0f

recast --apply --expect 590d1f22…1e0f --literal --word Outcome ReadOutcome src/
```

Preview and apply are separate runs, each planning from a fresh read, so
anything editing the tree in between silently changes what lands — most
dangerously a file that matched *nothing* at preview time and so never
appeared in the diff. The digest covers every scanned candidate, matched
or not; a mismatch exits 3 without writing. See [Approving a
preview](https://stoica-mihai.github.io/recast/approved-apply.html).

### Filters

```bash
recast -t rust 'Old' 'New' .                # only Rust files
recast -T markdown 'Old' 'New' .            # everything except Markdown
recast -g '!vendor/**' 'Old' 'New' .        # exclude vendor dir
recast --no-ignore 'Old' 'New' .            # ignore .gitignore
recast --hidden 'Old' 'New' .               # include dot-files
```

### Stdin mode

```bash
echo 'fn old_name() {}' | recast --stdin 'old_name' 'new_name'
# fn new_name() {}
```

Reads one buffer, rewrites once, writes to stdout. Skips the walker and
commit phases. The match-count guard still applies.

### Scripted replacement (Rhai callback)

`--script` takes a path to a Rhai script that runs per match. The
script's return value (coerced to string) becomes the replacement. The
positional `REPLACEMENT` is still required but ignored — pass `""`.

```bash
cat > bump.rhai <<'RHAI'
(parse_int(captures[1]) + 1).to_string()
RHAI

echo "version 3" | recast --stdin --script bump.rhai '(\d+)' ''
# version 4
```

The script sees `captures` (array; index 0 is the full match) and
`whole` (full-match alias — `match` is a Rhai reserved keyword).

### Structural rewrite (tree-sitter)

Two modes. Both require `--lang <LANG>`.

**Friendly `--ast`** — write the pattern in the target language with
`$NAME` (single-node) and `$$$NAME` (variable-shape subtree) placeholders:

```bash
recast --lang rust --apply \
  --ast 'fn old_name($$$ARGS) { $$$BODY }' \
  '' \
  'fn new_name$ARGS $BODY' \
  src/
```

Matches the function regardless of param count or body shape; rewrites
the name and keeps the original args/body verbatim. The template replaces the
whole function, so a `pub`, `async` or return type that it does not mention is
deleted. To change only the name, use `--query` and call it `@root`.

Only the files of the language are read, unless `--type` names others.

**Raw `--query`** — pass a tree-sitter S-expression query directly:

```bash
recast --lang rust --apply \
  --query '((identifier) @id (#eq? @id "old_name"))' \
  '' 'new_name' src/
```

Capture named `@root` (or, absent that, the outermost capture in each
match) defines the byte range to replace. The template uses
`$capture_name` / `${capture_name}` for substitution.

#### Supported languages

| Language    | CLI name                       | Feature       |
|-------------|--------------------------------|---------------|
| Rust        | `rust`, `rs`                   | `lang-rust`   |
| TypeScript  | `typescript`, `ts`             | `lang-ts`     |
| TSX         | `tsx`                          | `lang-ts`     |
| JavaScript  | `javascript`, `js`, `jsx`      | `lang-js`     |
| Python      | `python`, `py`                 | `lang-python` |
| Bash        | `bash`, `sh`, `shell`          | `lang-bash`   |
| Go          | `go`, `golang`                 | `lang-go`     |
| JSON        | `json`                         | `lang-json`   |
| Markdown    | `markdown`, `md`               | `lang-md`     |

### Search mode

Find match locations without rewriting. Outputs `file:line:col: snippet` per match.

```bash
# Regex search
recast TokenExpiry --search src/

# Structural: find all Rust function definitions
recast --lang rust --ast 'fn $NAME($$$ARGS) { $$$BODY }' --search src/

# Machine-readable output
recast TokenExpiry --search --json src/
```

Guard, filter, and type flags all apply to `--search`. `--json` emits `kind: "search"` with per-match `file`, `line`, `col`, `snippet`, and (in structural mode) `capture` name.

### After a killed apply

An apply that fails undoes itself. One that is killed cannot, and leaves the
originals beside their files as `.NAME.recast.bak.NUMBER`. See [how to move them
back](https://stoica-mihai.github.io/recast/safety.html#5-a-killed-apply-keeps-the-originals).

### Shell completions

```bash
recast --completions bash > /etc/bash_completion.d/recast
recast --completions zsh  > ~/.config/zsh/completions/_recast
recast --completions fish > ~/.config/fish/completions/recast.fish
```

Also supported: `elvish`, `powershell`.

### Agent-friendly JSON

```bash
recast --json --apply 'Old' 'New' src/
# {"kind":"apply","outcome":"changes","files_scanned":12,"total_matches":2,"digest":"f8032d10...",
#  "files_written":1,"diffs_truncated":false,"skipped":{"other_encoding":0,"unreadable":0,
#  "too_large":0,"binary":0,"files_truncated":false,"files":[]},"changes":[{"path":"src/a.rs",
#  "matches":2,"diff":"--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-Old Old\n+New New\n"}]}
```

The report is one line; it is wrapped here to fit. A preview and an apply
both list every file with its match count and its diff, except an apply with
`--expect`, which leaves out the diffs that you approved. The diffs share a
limit of 32768 bytes, set with `--max-diff-bytes`; past it
`diffs_truncated` is `true` and every file is still listed. `skipped` names
the files that could not be searched, such as text that is not UTF-8, and says
why. `--strict` stops on one instead.

Schema documented in [`PLAN.md §7.1`](./PLAN.md#71-json-output-schema).
Snapshot-locked in `crates/recast-core/src/snapshots/` — every
field-name / shape change is a visible PR diff.

## Exit codes

| Code | Meaning |
|-----:|---------|
| `0`  | Success, or "no changes needed" |
| `1`  | `--check` set and at least one file would change |
| `2`  | Match-count guard violated (`--at-least` / `--at-most`), or wrong flags |
| `3`  | Internal error (regex parse, I/O, non-convergent pattern, script error, …) |

## Cargo features

| Feature       | Default | What it enables                                              |
|---------------|:-------:|--------------------------------------------------------------|
| `script`      | ✅      | Rhai script callback (`--script`)                            |
| `lang-rust`   | ✅      | Rust grammar for structural mode                             |
| `lang-ts`     | ✅      | TypeScript + TSX grammars                                    |
| `lang-js`     | ✅      | JavaScript + JSX grammar                                     |
| `lang-python` | ✅      | Python grammar                                               |
| `lang-bash`   | ✅      | Bash grammar                                                 |
| `lang-go`     | ✅      | Go grammar                                                   |
| `lang-json`   | ✅      | JSON grammar                                                 |
| `lang-md`     | ✅      | Markdown grammar                                             |
| `lang-all`    | ✅      | Meta — enables every `lang-*` above                          |

Structural mode and the syntax guard know the languages whose `lang-*` feature
is on. A build without a mode keeps its flags, and says which feature is
missing when one is used. Drop the ones you don't need to keep the binary lean:

```bash
cargo install --path crates/recast \
  --no-default-features \
  --features script,lang-rust,lang-ts
```

## Build from source

```bash
cargo build --release --workspace --all-features
just check    # formatting, lints, tests, feature sets, docs and dependency policy
```

`just check` needs [`just`](https://just.systems) and `cargo-deny`. CI runs
the same recipes on Linux. Property tests feed random
input to patterns, replacements, scripts, structural queries and the syntax
guard.

## For AI agents (MCP server)

`recast-mcp` exposes the engine as a [Model Context Protocol] server
that MCP-aware agents (Claude Desktop, Cursor, Continue, Cline, …)
discover automatically through their tool registry. Same engine as
`recast-cli`, library-linked — no subprocess, no shell escaping, no
version skew.

```bash
cargo install recast-mcp
```

Add to your MCP client config (Claude Desktop example):

```json
{
  "mcpServers": {
    "recast": { "command": "recast-mcp" }
  }
}
```

With `"args": ["--root", "/home/me/project"]` beside `command`, the server
refuses every path outside that folder. See
[what it covers](docs/src/safety.md#keep-the-mcp-server-in-a-folder).

Restart the client. Six tools become available:

| Tool | Purpose |
|---|---|
| `recast_preview` | Dry-run a regex rewrite or a list of edits, return plan + diffs. |
| `recast_apply`   | Apply a regex rewrite or a list of edits to disk, with rollback on failure. |
| `recast_rename`  | N whole-word renames in one pass, so dependent renames stay apart. |
| `recast_batch`   | One identifier renamed differently per path scope, in one plan. |
| `recast_structural` | Tree-sitter `--ast` rewrite (dry-run or apply). |
| `recast_search`  | Find match locations (file/line/col/snippet/capture) without rewriting. |

A preview and an apply both answer with each file's match count and diff.

Why agents reach for it instead of `write_file` loops or `sed`:
default `--at-least 1` guard turns silent zero-match runs into
errors, convergence check refuses non-idempotent patterns, two-phase
commit rolls back mid-failure, and every response is structured JSON
so the agent can branch on `kind` without string-matching error
messages.

To actually make the LLM pick recast over its default `Edit` muscle
memory, paste the [agent rules snippet][agent-rules] into your
project's `AGENTS.md` / `CLAUDE.md` / `.cursor/rules`. The snippet
encodes the "3+ files → recast" decision rule the agent's
tool-ranker needs to flip its default.

[Model Context Protocol]: https://modelcontextprotocol.io
[agent-rules]: https://stoica-mihai.github.io/recast/agent-rules.html

### Benchmarks

```bash
cargo bench -p recast-core --features lang-rust,script --bench engine
```

Criterion suite under `crates/recast-core/benches/engine.rs` measures
`plan_rewrite`, `plan_structural_rewrite`, `pattern_compile`, and the
structural rewrite hot path. HTML reports land under
`target/criterion/`.

### Fuzzing

The `fuzz/` crate (excluded from the workspace) holds `cargo-fuzz`
targets for the byte-walker / parser / compiler surfaces. Nightly +
`cargo-fuzz` required; see [`fuzz/README.md`](./fuzz/README.md) for
the target list and run instructions.

## License

MIT. See [`LICENSE`](./LICENSE).
