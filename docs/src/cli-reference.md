# CLI flags

```text
recast [OPTIONS] <PATTERN> <REPLACEMENT> [PATHS]...
```

Without PATHS, recast scans the current directory. Paths may overlap: a file
that several of them reach is scanned, counted and written once. It is shown
by its shortest spelling. When the paths name both a symlink and the file it
points to, the real file is the one shown and written. Two hard links count
as two files.

A symlink that is itself a path is followed: its target is rewritten, and the
link stays a link. One without a target is an error. Symlinks below a folder are
passed over. A file with more than one hard link is not rewritten without
`--split-hard-links`. See [Safety](safety.md#4-two-phase-apply-with-rollback).

A path is a file, a folder or a glob. Put a glob in quotes, so that the shell
leaves it alone:

```bash
recast 'OldName' 'NewName' 'src/**/*.rs' 'tests/*.rs'
```

- `*` and `?` stay within one folder, `**` spans any number of them, `[ab]` is
  one of the characters, `{a,b}` one of the alternatives. `\*` is a plain star.
- A folder that matches is searched with everything in it.
- What a run over a folder leaves out, a glob leaves out as well: hidden files,
  what `.gitignore` names, and `.git` and the like. Only the part in front of
  the glob counts as named, so `out/*.txt` looks into an ignored `out`. Without
  the quotes the shell may name more: it can expand `.*` to include `.git`.
- A glob that leads to no file is the error `no_file_matches`, also with
  `--at-least 0`. It says so when the files that match are hidden or ignored, or
  not of the language of `--lang`.
- A file or folder with exactly that name wins: `app/[id]/*.tsx` looks into the
  folder `[id]` if there is one.

## Modes

| Flag                | Effect                                                     |
|---------------------|------------------------------------------------------------|
| (default)           | Diff preview to stdout                                     |
| `--diff`            | Show the unified diff per file; the default when `--apply` is absent |
| `--apply`           | Two-phase commit with rollback                             |
| `--check`           | Exit 1 if any file would change. Writes nothing, and prints only the [skipped files](#skipped-files) |
| `--search`          | Report match locations (`file:line:col:snippet`) without rewriting |
| `--stdin`           | Read one buffer from stdin → stdout                         |
| `--batch FILE`      | Make the scoped renames and the edits that a JSON file lists. Replaces PATTERN and REPLACEMENT. See [Several changes at once](./batch-mode.md) |

recast looks for the smallest diff of a file for at most one second. A file with
tens of thousands of changed lines can take longer. Its diff is then still
complete, but shows larger blocks of removed and added lines, and may look
different the next time. The rewrite and its digest are not affected.

## Match guards

| Flag                | Default | Effect                                          |
|---------------------|---------|-------------------------------------------------|
| `--at-least N`      | `1`     | Require at least N matches across all files     |
| `--at-most N`       | `∞`     | Require at most N matches                       |
| `--allow-non-convergent` | off | Skip the idempotency check                     |
| `--allow-syntax-errors` | off | Skip the syntax-regression guard (see [Safety](safety.md)) |
| `--split-hard-links` | off | Rewrite a file that has other hard links. They keep the old text |

## Filters

| Flag                  | Effect                                                 |
|-----------------------|--------------------------------------------------------|
| `-t LANG`, `--type LANG`     | Include only files of this type (`rust`, `js`, `py`, …) |
| `-T LANG`, `--type-not LANG` | Exclude this file type                              |
| `-g PAT`, `--glob PAT`        | Include / exclude glob (`!pat` to exclude), matched relative to each path argument, not to the working directory |
| `--hidden`            | Include dot-files, but never `.git` and the like       |
| `--no-ignore`         | Bypass `.gitignore` filtering                          |
| `--max-bytes N`       | Skip files larger than N bytes (default 10 MiB)        |
| `--max-files N`       | Refuse runs that would change more than N files (default 1000). With `--search`, runs that find matches in more than N files |
| `--max-scan N`        | Refuse runs that would read more than N files (default 100000) |
| `--strict`            | Stop on a file that would be [skipped](#skipped-files), unless it is binary |
| `--expect DIGEST`     | Only proceed if the plan matches the reviewed one. See [Approving a preview](./approved-apply.md) |

`-g '!gen/*.rs' src tests` leaves out `src/gen/a.rs` and `tests/gen/a.rs`,
whatever the order of the paths. With a glob as the path, `--glob` is matched
relative to the folder in front of it: `src` for `src/**/*.rs`.

A run finds what each of its paths finds alone. With the paths `src` and
`src/gen`, the filter `-g '!gen/*.rs'` leaves nothing out of `src/gen`, because
no folder below that path is named `gen`. `-g '!a.rs'`, without a `/`, matches at
any depth below every path. A file that is itself a path is always searched, as
in ripgrep.

An include glob wins over the ignore rules, as in ripgrep: `-g '*.log'` also
takes in log files that are hidden or that `.gitignore` names, though not
those in a hidden or ignored folder. `--type` brings in neither: `--type rust`
takes a hidden `.build.rs` only with `--hidden`.

No filter brings in the data of version control: `.git`, `.hg`, `.jj` and
`.svn` are left out of every scan, also with `--hidden` and `--no-ignore`. That
includes the `.git` file of a worktree or a submodule, and links that lead into
one of them. To search or change such a file, name it or a folder in it as a
path, such as `.git/config` or `.git/hooks`. Files such as `.gitignore` and
`.github` are ordinary hidden files.

## Skipped files

A file that cannot be searched does not stop a run. It is skipped, and the
report says so:

| Reason           | What it is                                                  |
|------------------|-------------------------------------------------------------|
| `other_encoding` | Text that is not UTF-8, such as Latin-1 or UTF-16           |
| `unreadable`     | A file or a folder that could not be opened, or a link without a target when links are followed |
| `too_large`      | Larger than `--max-bytes`                                   |
| `binary`         | Not text: images, archives, compiled files, and any file with a NUL byte in it |

The first three may hold matches that were not seen, so they are listed on
stderr with the reason, at most 50 of them. `--quiet` leaves the number and
drops the list. Binary files below a folder are counted and never listed, and a
run that skipped nothing else prints nothing about them. With `--json` the counts
and the list are in [`skipped`](json-schema.md#skipped).

A path that you name yourself has to exist and be readable. If it is not,
that is an error, not a skip. If it is a binary file, the run says so:

```text
$ recast 'Foo' 'Bar' notes.txt
recast: match-count guard violated: found 0, required at least 1; 1 file(s)
named as a path are binary and were not searched
recast: 1 file(s) named as a path are binary and were not searched
  notes.txt: not text, or text with a NUL byte in it
```

One NUL byte anywhere makes a file binary, also when the rest is text. An
uncompressed tar of text files is such a file, and a rewrite in it would break
the archive. So a text file with a NUL byte in it is skipped too. Without
one, a file that is not UTF-8 is binary when it holds many other control
characters. A file over `--max-bytes` is judged by its first 8 KiB.

UTF-16 and UTF-32 are full of NUL bytes and still count as `other_encoding`.
Without a byte order mark they are recognized when most of the text is ASCII,
and are binary otherwise.

`--stdin` rewrites text with NUL bytes in it, such as a list from
`find -print0`, because it changes no file.

## When nothing matches

A run that finds nothing exits with 2, and the error says what was close:

```text
$ recast --word 'foo' 'bar' .
recast: match-count guard violated: found 0, required at least 1; there would
be 2 match(es) ignoring case, 1 inside longer words, 2 in ignored files; see
--ignore-case / without --word / --no-ignore
```

After such a run recast reads the files again and counts:

- matches with another case, and matches inside longer words when `--word` is on
- matches that fail only because the lines end in CR LF, as `end$` does
- matches that already read as the replacement does, so nothing would change
- matches of the same pattern in the hidden and ignored files of the same
  paths, with the same `--glob` and `--type`

Each count changes one thing. A match that needs two changes, such as another
case in a hidden file, is not counted. The only exception is a file that is
both hidden and ignored, which needs both `--hidden` and `--no-ignore`.

The search of hidden and ignored files stops after 10000 files and folders or
64 MiB, nearest to the given paths first, and the error says when it did. It
follows no link and never enters `.git` and the like.

What is counted depends on the mode:

- `--rename` counts another case and longer words too, but names no flag,
  because it has none for it.
- `--batch` counts for the rule or the edit that the error names, the first
  one that matched too little. For an edit it names the option of the edit.
- `--lang` counts no case, words or line ends. When it found no file of the
  language, it counts the files that it left out for that.
- `--stdin` looks only at the text it was given. With `--lang` it counts
  nothing.
- `--script` runs the pattern again, not the script.

When no match is what you expect, such as in a script that may run twice, say
so with `--at-least 0`. That run exits with 0 and searches nothing again.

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
| `--lang LANG`          | Tree-sitter grammar (`rust`, `ts`, `python`, ...). Reads only [the files of this language](structural-mode.md#which-files-are-read) unless `--type` names others |
| `--query QUERY`        | Raw tree-sitter S-expression query                |
| `--ast PATTERN`        | Friendly source-shaped pattern with `$NAME` metavars |
| `--include-leading-attrs` | Extend each match backward over the `#[attr]`, `///` and `/** */` directly above it (see [Structural mode](structural-mode.md)) |

## Output

| Flag                   | Effect                                            |
|------------------------|---------------------------------------------------|
| `--json`               | Emit single-line JSON on stdout                   |
| `--max-diff-bytes N`   | With `--json`, include at most N bytes of diff (default 32768); see [the size limit](json-schema.md#the-size-limit). An apply with `--expect` includes none unless this is given |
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
