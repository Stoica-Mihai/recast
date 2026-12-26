# CLI flags

```text
recast [OPTIONS] <PATTERN> <REPLACEMENT> [PATHS]...
```

Without PATHS, recast scans the current directory. Paths may overlap: a file
that several of them reach is scanned, counted and written once. It is shown
by its shortest spelling. When the paths name both a symlink and the file it
points to, the real file is the one shown and written. Two hard links count
as two files.

## Modes

| Flag                | Effect                                                     |
|---------------------|------------------------------------------------------------|
| (default)           | Diff preview to stdout                                     |
| `--diff`            | Show the unified diff per file; the default when `--apply` is absent |
| `--apply`           | Two-phase commit with rollback                             |
| `--check`           | Exit 1 if any file would change; no output, no writes      |
| `--search`          | Report match locations (`file:line:col:snippet`) without rewriting |
| `--stdin`           | Read one buffer from stdin → stdout                         |
| `--recover`         | Reconcile leftover `.recast.bak.*` / `.recast.tmp.*` siblings |
| `--batch FILE`      | Apply a scoped rename batch from a JSON file. Replaces PATTERN and REPLACEMENT. See [Scoped rename batches](./batch-mode.md) |

## Match guards

| Flag                | Default | Effect                                          |
|---------------------|---------|-------------------------------------------------|
| `--at-least N`      | `1`     | Require at least N matches across all files     |
| `--at-most N`       | `∞`     | Require at most N matches                       |
| `--allow-non-convergent` | off | Skip the idempotency check                     |
| `--allow-syntax-errors` | off | Skip the syntax-regression guard (see [Safety](safety.md)) |

## Filters

| Flag                  | Effect                                                 |
|-----------------------|--------------------------------------------------------|
| `-t LANG`, `--type LANG`     | Include only files of this type (`rust`, `js`, `py`, …) |
| `-T LANG`, `--type-not LANG` | Exclude this file type                              |
| `-g PAT`, `--glob PAT`        | Include / exclude glob (`!pat` to exclude), matched relative to each path argument, not to the working directory |
| `--hidden`            | Include dot-files                                      |
| `--no-ignore`         | Bypass `.gitignore` filtering                          |
| `--max-bytes N`       | Refuse files larger than N bytes (default 10 MiB)      |
| `--max-files N`       | Refuse runs touching more than N files (default 1000)  |
| `--expect DIGEST`     | Only proceed if the plan matches the reviewed one. See [Approving a preview](./approved-apply.md) |

## Regex options

| Flag                  | Effect                                              |
|-----------------------|-----------------------------------------------------|
| `-L`, `--literal`     | Treat pattern + replacement as literal text; `$` in the replacement is an ordinary character |
| `-w`, `--word`        | Whole words only, same semantics as `rg --word-regexp`. Rejected with `--lang` |
| `--rename OLD=NEW`    | Whole-word literal rename, repeatable, all in one pass. See [Rename mode](./rename-mode.md) |
| `-i`, `--ignore-case` | Case-insensitive                                    |
| `-s`, `--single-line` | Disable implicit `(?s)` — `.` no longer matches `\n` |

## Script mode

| Flag           | Effect                                                |
|----------------|-------------------------------------------------------|
| `--script PATH`| Rhai script file run per match; return value = replacement |

## Structural mode

| Flag                   | Effect                                            |
|------------------------|---------------------------------------------------|
| `--lang LANG`          | Tree-sitter grammar (`rust`, `ts`, `python`, …)   |
| `--query QUERY`        | Raw tree-sitter S-expression query                |
| `--ast PATTERN`        | Friendly source-shaped pattern with `$NAME` metavars |
| `--include-leading-attrs` | Extend each match backward over leading `#[attr]` / doc-comment lines (see [Structural mode](structural-mode.md)) |

## Output

| Flag                   | Effect                                            |
|------------------------|---------------------------------------------------|
| `--json`               | Emit single-line JSON on stdout                   |
| `--max-diff-bytes N`   | With `--json`, include at most N bytes of diff (default 32768); see [the size limit](json-schema.md#the-size-limit) |
| `--quiet`              | Suppress diff body; print only the summary        |
| `-v`, `--verbose`      | Per-file timing and counters                      |

## Misc

| Flag                   | Effect                                            |
|------------------------|---------------------------------------------------|
| `--threads N`          | Worker threads (default = num CPUs)               |
| `--force`              | Bypass the workspace lock check                   |
| `--completions SHELL`  | Print shell completion script to stdout           |
| `--help`               | Help summary                                      |
| `--version`            | Version string                                    |
