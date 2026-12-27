# Changelog

All notable changes to `recast` land here. Format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); the project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) once a
1.0.0 release exists.

## [Unreleased]

### Added

- **`recast-mcp --root DIR` limits the MCP server to a folder.** Give it once
  for each folder. Every tool then refuses a path that leads out of them, also
  through `..`, a glob or a symlink, with the new error
  `outside_allowed_roots`. Without it nothing changes. It guards against a
  mistake of the agent and is not a sandbox: see
  [the safety page](docs/src/safety.md#keep-the-mcp-server-in-a-folder).
- `recast-mcp` has `--help` and `--version`.

### Changed

- **Breaking: `--lang` reads only the files of its language**, such as `.rs` for
  `--lang rust`. It used to rewrite any file in which the grammar found a match,
  also a text file. `--type` takes the place of this limit, and a file that is
  itself a path is always read. It holds for `--search`, for
  `recast_structural` and for `recast_search` with `lang`. A run without a file
  of the language says how many others it left out, in the message and as
  `files_of_other_types` in `near_misses`.
- **Breaking: an apply with `expect` or `--expect` lists no diff.** Each entry
  of `changes` in its report has `path` and `matches` only, and
  `diffs_truncated` is `false`: the caller approved the preview and has had the
  diffs. `max_diff_bytes` or `--max-diff-bytes` brings them back up to that
  limit. It holds for every tool that applies and for `--json`; previews and an
  apply without `expect` are as before. In `recast-core`, `json::from_apply`
  takes `Option<usize>` for the limit, and `None` lists no diff.
- **Breaking: `--type` leaves hidden files out**, as every other run does, and so
  does `types` over MCP. `--type rust` used to take in `.build.rs` without
  `--hidden`. When nothing matches, the matches in such files are counted. An
  include glob that names a hidden file still brings it in.
- **Breaking: a structural rewrite that would grow on every run is refused**
  with `non_convergent_replacement`, as in regex mode. It used to be written,
  though the safety page promised the check for every rewrite.
  `--allow-non-convergent` allows it, and `recast_structural` has the new
  argument `allow_non_convergent`. `--stdin` is still not checked.
- The error for a wrong `--ast` pattern says "the pattern" and no longer names
  the flag, which an MCP client does not have.
- The help and the note about a `--rename` map that is correct only once are
  plain ASCII: `-` or `:` in place of a long dash.
- **Breaking for Rust code that uses `recast-core`:** `json::ErrorKind` is now
  `ErrorType`, and `Error::kind()` is `Error::error_type()`. The JSON is the
  same, with its field `kind`.
- **The message of an MCP error starts with its type**, as in
  `recast: locked: ...`. Some clients, such as Claude Code, show an agent only
  the message, so it could not see which error it had. The `data` of the error
  is the same, and so are the messages of the command.
- **`recast-mcp` refuses an argument it does not know**, and does not start. It
  used to ignore every argument, so a misspelled `--root` would have gone
  unnoticed.

- **The MCP server is built on `rmcp` 3.17.0**, up from 1.7.0. The tools, their
  arguments, their reports and their errors are the same. What a client sees
  differently:
  - The server speaks the protocol versions `2024-11-05`, `2025-03-26`,
    `2025-06-18` and `2025-11-25`, and answers with the one the client asks
    for. It used to answer `2025-03-26` to a client that asked for a newer one.
    To a version it does not know it answers `2025-11-25`, and no longer repeats
    that version.
  - A client on version `2026-07-28`, which has no `initialize`, can use the
    server.
  - `resources/list` and `prompts/list` answer "method not found". They used to
    answer with an empty list, though the server never offered either.
  - The argument schemas have no `title` any more.
  - A first message that is neither `initialize` nor a request of version
    `2026-07-28` gets an error. The server used to stop without an answer.

## [0.3.0] - 2026-12-26

Several edits fit in one call, a report shows its diffs, and many runs that
used to lose text or skip files without a word now stop or say so.

**Update from 0.2.0 if you use `--literal`, the MCP server, or `--hidden` in a
git repository.** There, 0.2.0 can lose text from a replacement with `$`,
delete every match when `replacement` is missing or misspelled, and write
inside `.git`.

What can break a caller, each under "Removed" or "Changed" below:

- There are no programs for macOS any more.
- `--recover` and `recast_recover` are gone.
- A replacement that names an unknown group is refused, such as `$1_new`.
- The MCP server refuses missing and unknown arguments.
- No scan enters `.git`, `.hg`, `.jj` or `.svn`, unless you name a path inside.
- A file with a NUL byte is skipped as binary.
- A run that would change a file with other hard links stops, unless you pass
  `--split-hard-links`.
- A file that cannot be searched is skipped and reported. `--strict` stops
  instead.
- `--max-files` counts the files that would change, and `--max-scan` the files
  that are read.
- `--include-leading-attrs` leaves `//!` and `/*! */` comments alone.
- Some values in the JSON reports changed: `outcome` can be `nothing_searched`,
  and `at_least` is no longer among the `remedies` for zero matches.
- The API of `recast-core` changed in several places.

### Added

- **Previews and applies return the diff of each file**, with `--json` and
  from every MCP tool that rewrites. `recast_preview` promised diffs and
  returned only paths and match counts, and an apply returned only a file
  count. Both now have `changes`, a list of `{path, matches, diff}`.

  The diffs of one report hold at most 32768 bytes together. Past that
  `diffs_truncated` is `true`, the first diff that does not fit is cut at a
  line end, and every file is still listed. `--max-diff-bytes` and the MCP
  argument `max_diff_bytes` change the limit.

  A file name that is not UTF-8 no longer makes a `--json` preview fail.

- **Several edits in one call.** `recast_preview` and `recast_apply` take
  `edits`, a list of patterns with their replacements, and so does a rule in
  the `--batch` file:

  ```json
  { "edits": [
      { "pattern": "width", "replacement": "height" },
      { "pattern": "height", "replacement": "width" }
  ] }
  ```

  One preview, one digest and one apply cover the list. Each edit reads the
  original text, so their order does not matter and a swap works. Each has its
  own `literal`, `word`, `ignore_case`, `at_least` and
  `allow_non_convergent`. An edit that matches nothing, or two that claim the
  same text, end the run before any write, and the error names them. A list
  holds no scripts and no structural patterns.

- **A rename says which of its names matched nothing.** With one name
  misspelled and another found, `--rename` succeeded without a word. The names
  are on stderr, and in `unmatched_names` with `--json` and from
  `recast_rename`. The run still succeeds, because a map may be wide on
  purpose.

- **The MCP server says which tools only read.** `recast_preview` and
  `recast_search` carry `readOnlyHint: true`. Every other tool is marked as
  one that can write, also those that write only with `apply` set.

- **`--batch FILE`: scoped rename batches.** The same identifier renamed
  differently in different parts of the tree, in one preview and one
  apply:

  ```json
  { "rewrites": [
      { "paths": ["src/glob"],   "rename": { "Outcome": "GlobOutcome" } },
      { "paths": ["src/editor"], "rename": { "Outcome": "ReadOutcome" } }
  ] }
  ```

  `--rename` already covered chains and swaps sharing one scope; this is
  the case it cannot express, which otherwise needs one invocation per
  scope — several previews, several approvals, and a window between each.

  **Order-independent by construction.** Every rule sees the same
  original snapshot of each file, never another rule's output, so there
  is no rule ordering for a caller to get wrong. Edits from different
  rules merge per file by position. Two scopes claiming one site with
  the same replacement deduplicate; with different replacements it is a
  `batch_conflict` and the whole batch refuses before any write. That
  holds however the scopes are spelled, such as `.` and `src`, and when
  the claims overlap only in part. Each rule's map goes through the same
  validation a lone `--rename` gets, so a batch cannot smuggle in a
  self-feeding map.

  **Every rule has to match.** A rule that matches nothing ends the run
  before any write, and the error names it. `--at-least 0` allows it. A key
  that a rule does not have is an error too.

  `RenameMap` now exposes `edits()` — the byte ranges and replacements —
  with `rewrite()` defined as that plus splicing, so single and batch
  mode share one matcher rather than two that can drift.

  Batches carry a digest like any other plan, so a scoped batch gets one
  combined approval.

- **`--expect DIGEST` (CLI) and `expect` (MCP): apply exactly the plan
  that was reviewed.** Preview prints a digest; passing it back on apply
  refuses unless the tree still yields that same plan.

  Preview and apply are separate invocations, each planning from a fresh
  read, so anything that edits the tree in between silently changes what
  lands. Reproduced before building: a preview showing `1 file(s) would
  change, 1 match(es) across 2 scanned` was followed by an apply that
  wrote **2 files, 2 matches** — the extra file had matched nothing at
  preview time and so never appeared in the reviewed diff at all.

  That shape is why the digest covers **every scanned candidate**, not
  only the ones that would change. It also covers the semantics version
  (so an approval cannot cross a tool upgrade that changes behaviour),
  the recipe — pattern, replacement, rename pairs, script body,
  structural query and template — every matching option, the guards and
  filters, and the workspace root.

  Content hashes come from the same read that produced the post-images
  being written. Validating one read and rewriting from another would
  leave the gap open.

  `--expect` takes the full 64-character digest. The short form printed
  in summaries is for recognising a plan, not approving one. Stale
  approvals fail as `plan_digest_mismatch`, truncated ones as
  `malformed_plan_digest`; both carry empty `remedies`, because no
  argument makes a stale approval valid — you re-preview.

- **A quoted glob works as a path,** as the help and the MCP schema always
  said: `recast Old New 'src/**/*.rs'`. It failed with "No such file or
  directory", and an MCP caller has no shell to expand it. It works in every
  mode, in the rules of a batch and in every MCP tool,
  and leaves out hidden and ignored files as a folder does. A glob that leads
  to no file is the new error `no_file_matches`. A file or folder whose name
  is exactly what was typed still wins.

- **An error for zero matches says what was close.** `found 0` did not tell a
  wrong pattern from a wrong option. The error now counts the matches there
  would be ignoring case, inside longer words when `--word` is on, and in
  hidden and ignored files. It also says when a pattern such as `end$` misses
  only because the lines end in CR LF, and when the matches already read as
  the replacement does. With `--json` and over MCP the counts are in
  `near_misses`, and `remedies` names the options that would help.

  The second search runs only after a run that found nothing. In hidden and
  ignored files it stops after 10000 files and folders or 64 MiB, and says so.

- **Patterns can use lookaround:** `(?=...)`, `(?!...)`, `(?<=...)` and
  `(?<!...)`, in a rewrite, `--search`, `--stdin`, `--script` and over MCP.
  `(?<!Read)Outcome` to `ReadOutcome` can be run twice. Such a pattern runs on
  the `fancy-regex` crate and is over 100 times slower on a large file. A file
  that is too much for it ends the run with the new error `pattern_too_complex`,
  and nothing is written. Every other pattern runs on the `regex` crate as
  before.

### Fixed

- **Every error of a `--json` run is one JSON line on stdout.** A failed
  write, a missing or broken script, a malformed `--rename`, an unknown
  language, a `--threads 0` and any wrong flag printed plain text on stderr
  and left stdout empty. Exit codes are unchanged. A refused flag is the
  `invalid_arguments` error.

- **`--literal` keeps dollar signs in the replacement.** The replacement
  was still read as a template, so `$100` or `${panel.id}-icon` lost text
  and the run exited 0. It is now written exactly as given, through the
  CLI, `--stdin` and the MCP `literal` argument. A preview approved
  before this fix has to be previewed again, because the same command can
  now write different text.

- **A file that several paths reach is handled once.** Files were told
  apart by the spelling of their path, so `. src` scanned `src` twice and
  doubled its match count, which could also trip `--at-most`. A file is
  shown by its shortest spelling, and as the real file when the paths name
  both it and a symlink to it.

- **A typed `.` after other paths is no longer dropped.**
  `recast --rename Foo=Bar a b .` scanned only `a` and `b`. `--search` did the
  same.

- **`--glob` starts at every path, not only at the first.** With
  `-g '!gen/*.rs' src tests` a file in `tests/gen` was still found, and an
  apply changed it. An include missed files below the later paths without a
  word. The same went for `globs` over MCP, for a batch rule with several
  paths, and for the count of hidden and ignored matches.

- **An apply no longer overwrites a file that changed after it was read.** An
  edit saved between the plan and the write was lost without a word. Such a
  file, also one that was deleted or replaced by a folder, now ends the apply
  with the new error `file_changed`, and every file gets its original back.

- **A rollback that fails says which files it could not restore.** It was
  reported as the ordinary error that caused it. The new error
  `incomplete_rollback` names each file, the backup that holds its original and
  the reason, also in `not_restored` with `--json` and over MCP. A file that was
  edited after the apply replaced it is kept and named as well.

- **A failed write or sync leaves no temp file,** and one that cannot be deleted
  is named in `not_removed`. So is a backup that is still there after an apply
  that worked.

- **The new text of a private file is never readable by others.** Its temp file
  had the default mode until the text was in it. It also keeps the owner and
  the group of the original where the system allows it.

- **A folder that cannot be synced ends the apply.** The error was ignored, and
  a folder was not synced at all for a path such as `a.txt` without a folder in
  front.

- **A symlink that is named as a path stays a symlink.** An apply put a file in
  its place and left the target as it was. Now the target is rewritten. The same
  goes for links that are followed over MCP with `follow_symlinks`.

- **Extended attributes survive an apply, and on Linux access lists do too.** They
  were lost. In a folder that gives an access list to every new file, the
  rewritten file got that list, so that others could read a file they could not
  read before. On macOS access lists are still not kept.

- **Builds without some features compile again.** The slim install from the
  README, `--no-default-features --features lang-rust`, failed, and so did every
  set without both `script` and one of Rust, TypeScript, JavaScript or Python.
  Such a build keeps the flags of the modes it lacks, and names the missing
  feature when one is used.

- **The syntax guard works in a build with only Bash, Go, JSON or Markdown.** It
  was left out of such a build of `recast-core` without a word, and so was
  structural mode.

- **The MCP server gives its own name and version.** It introduced itself to
  clients as `rmcp`, with the version of that library.

- **No run reads or writes the files that a killed apply left.** A second apply
  with `--hidden` rewrote the text in the backups, so the originals were lost.
  Temp files and backups are now left out of every scan. One that is named as a
  path is refused with the new error `apply_leftover`, which says where a backup
  belongs.

- **`--include-leading-attrs` no longer deletes a doc comment above a blank
  line.** A `///` or `//!` comment with one blank line below it was deleted with
  the item, without a word, although the documentation said that a blank line
  ends the run. The same went for `include_leading_attrs` over MCP.

- **The examples in the MCP tool descriptions work as written.** Three of them
  were refused. The one that renames functions deleted `pub`, `async` and the
  return type, and the one that finds every Rust function found only those
  with nothing in them. The note on newlines was wrong too: `\n` in the JSON
  of a call is a newline. The descriptions now say that a structural template
  replaces the whole matched node.

### Removed

- **Breaking: macOS is no longer supported.** Releases hold programs for Linux
  only, and nothing is tested on macOS. `cargo install` is not blocked there, and
  0.2.0 is the last release with macOS programs.

- **Breaking: `--recover`, the MCP tool `recast_recover` and
  `recast_core::recover_sweep` are gone.** An apply that fails still undoes
  itself. One that is killed leaves the originals beside their files as
  `.NAME.recast.bak.NUMBER`, and no run deletes them. The safety page says how to
  move them back.

### Changed

- **Breaking: a replacement that names a group the pattern does not have
  is refused.** `$1_new` means a group called `1_new`, which used to
  expand to nothing, so the matched text was deleted and the run exited 0.
  It now fails before any write with the `unknown_group` error, exit 3,
  and suggests `${1}_new`. The same goes for `$name`, `$9` and `${}` when
  there is no such group. Write `$$` for a dollar sign. A group that
  exists but took no part in the match is still empty, and a `--script`
  run does not read its replacement.

  The convergence check now reads the replacement the way the rewrite
  does. An unbraced `$name` used to count as plain text there, which
  could blame the replacement for a match it does not cause.

- **Breaking: `--include-leading-attrs` leaves `//!` and `/*! */` comments
  alone,** also directly above the item. They are about the module, and used to
  be deleted with the item. A comment with four slashes or three stars is an
  ordinary comment in Rust, and stays as well.

- **Breaking for users of `recast-core`: `CompiledPattern::replacement()`
  is removed.** The replacement is parsed when the pattern is compiled,
  and nothing used the original string any more. Keep the string you pass
  to `CompiledPattern::compile` if you need it.

- **Breaking for users of `recast-core`: `rewrite_text` returns a `Result`,
  and `CompiledPattern::regex()` is removed.** A pattern with lookaround can
  reach its limit, and has no `regex::Regex` behind it.

- **Breaking: no scan enters `.git`, `.hg`, `.jj` or `.svn`,** also with
  `--hidden` and `--no-ignore`. `--hidden --apply Foo Bar .` on a branch
  named `Foo` used to rewrite `.git/HEAD`, and git then showed a repository
  without commits. The `.git` file of a worktree or a submodule and links
  that lead into such a folder are left out as well. Name a path inside,
  such as `.git/config` or `.git/hooks`, to work on it. There is no option.

- **Breaking: a file that cannot be searched is skipped and reported.** A
  file that is not UTF-8 used to be skipped without a word, so a rename could
  look complete when it was not. One file over `--max-bytes`, or one file or
  folder that could not be opened, stopped the whole run.

  Now the run goes on. stderr names each such file with the reason, and every
  JSON report has `skipped`, with a count for each reason and a list of up to
  50 files. Binary files are only counted, unless one is itself a path: then it is
  named on stderr and in `skipped`, so that `found 0` is not taken for an answer
  about it. A run that searched no file no longer says `already applied`.
  `--strict`, or `strict` over MCP,
  stops instead, and does so for text in another encoding too. A path that
  you name yourself still has to exist and be readable.

  UTF-16 and UTF-32 text without a byte order mark can pass for UTF-8. It is
  recognized now, and skipped like any other encoding.

- **Breaking: a file with a NUL byte in it is binary, and is skipped.** An
  uncompressed tar of text files is valid UTF-8, so `--apply Foo Barbar .`
  changed the text inside one, and tar could then no longer read the archive.
  A text file with a NUL byte in it is skipped too, in every mode. Such files
  are reported like other binary files. `--stdin` still
  rewrites text with NUL bytes.

- **Breaking: `--max-files` counts the files that would change,** not the
  files that were read. A run over 1001 files with one match used to be
  refused by default. With `--search` it counts the files with a match. How
  many files a run may read has its own limit, `--max-scan`, 100000 by
  default. The MCP arguments are `max_files` and `max_scan`.

- **Breaking: a file with other hard links is not rewritten unless you say so.**
  The rewrite made it a file of its own without a word, and the other links kept
  the old text. A run that would change such a file now stops with the new error
  `hard_linked`, before any write. Pass `--split-hard-links`, or
  `split_hard_links` over MCP, to rewrite it all the same.

- **Breaking: `at_least` is no longer a remedy for zero matches.** It told an
  agent to accept that nothing was found, which hides a wrong pattern. It is
  still offered when some matches were found and more were required. Pass
  `--at-least 0` when no match is what you expect.

- **Breaking: the MCP server refuses a call with a missing or unknown
  argument.** `recast_apply` without `replacement` deleted every match and
  reported success, and so did one with the name misspelled. It now needs a
  `replacement` or a script, and `"replacement": ""` still deletes. Every tool
  refuses and names an argument it does not have, such as `apply` for
  `recast_apply`, also inside a rule of `recast_batch`.

  These errors have the `kind` `invalid_arguments`, and so do those for a wrong
  type and for arguments that exclude each other. They had no `kind` before. A
  rename map that a batch refuses keeps the `kind` it has in `recast_rename`.

- **The MCP tool descriptions are much shorter.** The list of tools takes about
  13,400 bytes, where it had grown to 32,063, and the instructions of the
  server are shorter too. Each tool says what a call with it can do wrong,
  because a client may load one without the others.

- **Breaking: the `outcome` of a run that searched no file is
  `nothing_searched`,** with `--json` and over MCP. With `--at-least 0` it was
  `already_applied`, which reads as finished work. The outcome is still
  `already_applied` when at least one file was searched and nothing matched.

- **Breaking for users of `recast-core`:** `PlanOptions` and `SearchOptions`
  have `max_scan` and `strict`, `Plan` and `SearchPlan` have `skipped`,
  `PlanOutcome` has `NothingSearched`, `Error::TooFewMatches` has `skipped` and `near_misses`,
  `Error::remedies` returns a `Vec`, and `json::from_error` borrows the
  error. `Plan` has `unmatched_names`, and an error of one rule or edit is
  wrapped in `Error::InPlace`, so ask an error for its `kind()`.

- **The search for the smallest diff of a file stops after one second.** A
  file with 40000 changed lines took more than 10 seconds to preview. Past the
  limit the diff is still complete, with larger blocks of changed lines.

- **A diff is built only when it is shown.** `--check` and an apply without
  `--json` used to build all of them. On one file with 40000 changed lines
  that took about 10 seconds, and takes a few milliseconds now.

- **Breaking for users of `recast-core`:** `FileChange::diff` is a method,
  and `FileChange::before` holds the original text. `json::from_plan` and
  `json::from_apply` take the limit for the diffs, and `JsonFile::path` is
  a string. `FileChange::permissions` is gone, because the apply reads them
  itself, and `ApplyOutcome` has `not_removed` and is no longer `Copy`.
  `FileChange::link_target` is the file behind a symlink, and `PlanOptions` has
  `split_hard_links`.

- **`recast-core` no longer depends on `tempfile`.** Only its tests use it.

- **"atomic" → "rollback-capable" where the claim was unqualified.**
  `commit.rs` gives two-phase commit with rollback: on failure the tree
  is restored to the pre-image. It is not a filesystem transaction — a
  reader watching mid-commit can see a partially renamed tree. README,
  AGENTS, the MCP README and the CLI `--help` blurb said "atomic" flatly.
  The per-phase descriptions were already accurate and are unchanged.

## [0.2.0] — 2026-09-18

Minor, not patch: three of the changes below break callers. A zero-match
run now exits 2, so a `--check` CI gate on a clean tree and a retry loop
re-running a finished rewrite both need `--at-least 0`. The
`non_convergent` JSON discriminant became three. The error object gained
`remedies`, and most error wording changed.

### Added

- **`--rename OLD=NEW` (CLI) and the `recast_rename` MCP tool:
  single-pass rename maps.** Repeatable; every rename lands in one
  traversal and one atomic commit.

  The hazard it closes is not repetition, it is silent information loss.
  `Foo`→`Bar` followed by `Bar`→`Baz` as two invocations turns the
  original `Foo` *and* the original `Bar` into `Baz`. Both runs exit 0
  and every guard passes, because each rewrite is convergent on its own
  and nothing in recast reasons across invocations. The two names are
  then indistinguishable.

  Keys match as whole words and are literal, not regexes — that is what
  makes "does this replacement contain one of my keys" decidable, which
  the validity check below depends on.

  **Convergence is the wrong question for a map, so it asks a different
  one.** Ordinary idempotency ("is the second run a no-op") rejects a
  permutation, which is precisely the case this mode exists to allow.
  Instead recast re-applies the map to its own replacements until the
  text settles or repeats:

  - Settles at once → no replacement reuses a key → re-runnable.
  - Settles later, or revisits a string → a chain or a permutation.
    Bounded, so correct exactly once. Accepted, and both the CLI and the
    MCP response say so in words, because the plan JSON cannot show it.
  - Never settles → the map feeds itself (`Foo`→`Foo Bar`). Refused with
    `rename_map_diverges`.

  Keys are sorted longest-first before compiling into one alternation:
  the `regex` crate matches alternation leftmost-first, measured, so
  `Foo=A` listed before `Foo-Bar=B` would otherwise rewrite `Foo-Bar`
  into `A-Bar`. Two new error kinds: `invalid_rename_map` and
  `rename_map_diverges`.

- **`--word` / `-w` (CLI) and `word` (MCP): whole-word matching.** Wraps
  the pattern as `\b{start-half}(?:PATTERN)\b{end-half}` — the same
  semantics as `rg --word-regexp`. Applied *after* `--literal` escaping,
  so the two combine; `--word --literal 'Outcome' 'ReadOutcome'` is the
  short fix for a rewrite rejected as `non_convergent_replacement`.
  Available in rewrite, `--search`, `--stdin`, and script mode; rejected
  with `--lang`, which does not use the regex pipeline. The
  `non_convergent_replacement` message now names `--word` directly,
  rather than advising "word boundaries" with no flag behind it.

  Half boundaries, not plain `\b`, on purpose. `\b` needs a word
  character on the *outside* as well, which makes any pattern whose own
  edges are punctuation — `-foo-`, `\.unwrap\(\)` — impossible to match
  rather than merely strict. Measured against ripgrep 15.2.0: over
  `x -foo- y`, `rg -w -e '-foo-'` matches and `rg -e '\b(?:-foo-)\b'`
  does not. `regex` 1.12.3 supports the `\b{start-half}` syntax.

- **`crates/recast-mcp/tests/stdio.rs`: transport-level tests.** Spawns
  the real binary and speaks JSON-RPC over its stdio, the way a client
  does. Runs in CI already — `cargo test --workspace` picks it up, no
  workflow change.

  The in-process tests call handler methods directly, which serializes
  nothing. Demonstrated rather than asserted: renaming the `word`
  argument in the advertised schema left **all 297 other tests green**,
  and only this file caught it. Same for the `locked` message naming
  `--force`, an argument that surface does not have — the bug that
  prompted the file, and one no existing test could see.

  Covers the handshake, the advertised tool list, the argument schema
  against what the docs promise, `kind` + `remedies` on the wire, an
  apply that actually writes, and the rename map's once-only note. A
  reader thread with `recv_timeout` means a server that never answers
  fails the test instead of hanging CI. No new dependency:
  `CARGO_BIN_EXE_recast-mcp` is the binary Cargo just built.

### Fixed

- **`--ast` pattern compilation was quadratic in pattern depth.**
  `emit_node` asked `subtree_ellipsis_capture` whether each node's
  subtree is a lone `$$$NAME` metavar, and that function walked the
  whole subtree to answer — once per node. The answer is now computed
  bottom-up in a single pass (`EllipsisIndex`).

  Measured on nested reference types, `fn f(x: &&&…u8) {}`:

  | depth | before | after |
  |---|---|---|
  | 400 | 7.2 ms | 0.27 ms |
  | 800 | 25.9 ms | 0.51 ms |
  | 1600 | 101.6 ms | 1.04 ms |
  | 3200 | 394.0 ms | 2.18 ms |

  Doubling the depth used to quadruple the time; it now doubles it.
  Emitted queries are byte-identical before and after — same lengths at
  every depth — so this is cost only, not behaviour. `--ast` takes an
  unbounded string from the CLI and from the MCP `ast_pattern`
  argument, so the old curve was reachable: depth 8000 took 16.4 s.

  Guarded by a test at depth 8000 with a 1 s budget, watched failing at
  16.4 s with the fix reverted. Linear is single-digit milliseconds
  there, so the budget tolerates a CI machine an order of magnitude
  slower.

- **Error messages named the wrong front end's flags.** `recast-core` is
  shared by the CLI and the MCP server, but its messages hardcoded one
  vocabulary — and not consistently: `Locked` said `--force`,
  `SyntaxRegression` said `allow_syntax_errors`, `FileTooLarge` said
  `--max-bytes`. Eight messages leaked a spelling. Over MCP the worst
  case was `locked` telling an agent to "use `--force`" when no such
  argument exists on that surface at all.

  Messages now describe the condition only. The knob is a typed
  `Remedy`, returned by `Error::remedies()` through an exhaustive match,
  and each front end renders its own vocabulary: the CLI appends
  `see --word / --allow-non-convergent`, the MCP server says
  `set word or allow_non_convergent` and ships the slugs as a
  `remedies` array beside `kind` — so an agent branches on structure
  instead of parsing prose. `--json` carries the same array.

  `force_lock` has no MCP spelling on purpose. Measured: a SIGKILLed
  holder releases its `flock`, so a held lock always means a live peer
  is mid-apply, and forcing past it is the one thing an agent should not
  do unprompted. The `locked` error returns `"remedies": []`, and the
  tool instructions say to wait or ask.

  A test asserts no core message contains `--` or any MCP argument name;
  it was watched failing on the exact `--force` text that started this.

- **The workspace lock is keyed on the VCS root and stored outside the
  tree.** Two separate defects, one mechanism:

  - *Scope.* The lock sat at the common ancestor of the paths *one*
    invocation named, which cannot unify two invocations at different
    depths. A lock held on `src/` did not stop an apply to `src/sub/`,
    contradicting the 0.1.13 changelog entry. It now walks up to the
    nearest `.git` / `.hg` / `.jj` / `.svn` and locks that.
  - *Litter.* Every apply left a zero-byte `.recast.lock` at whatever
    directory it was pointed at — four applies in four directories left
    four files. The lockfile now lives in
    `$XDG_RUNTIME_DIR/recast/<hash>.lock` (system temp dir as fallback),
    so the working tree stays clean.

  The file is still never unlinked, deliberately: deleting it on release
  lets a holder of the old inode and a creator of a fresh file lock two
  different objects and both succeed. `Error::Locked` now carries the
  root as well as the lockfile path, so an opaque hashed filename does
  not leave you guessing which tree is busy.

  Trees with no VCS marker have no principled root and still key on the
  common ancestor; that limitation is pinned by a test and documented in
  `docs/src/safety.md`.

- **The MCP server took no workspace lock at all.** `recast_apply`,
  `recast_structural` with `apply`, and `recast_recover` called straight
  into `apply_changes` / `recover_sweep`, so an agent driving the server
  contended with nothing — including a concurrent CLI `--apply`. All
  three now take the same lock the CLI does. Not part of the reported
  issue; found while fixing the above.

- **The match-count guard now fires on zero matches.** A pattern that
  matched nothing was reported as `already_applied` with exit 0, so a
  mistyped pattern looked like a successful no-op — the exact silent
  failure `--at-least` exists to prevent. `--at-least N` was ignored
  entirely on that path: `--at-least 2` against zero matches still exited
  0. The guard now runs *before* the zero-match classification, in the
  regex, scripted, and structural pipelines alike. Structural mode was
  worse: its zero-match return had no convergence condition at all, so it
  swallowed every zero-match run unconditionally.

  Root cause: the planner used pattern *convergence* to decide whether a
  zero-match run was a legitimate no-op. Convergence describes the
  pattern; "already applied" describes the tree. Nearly every well-formed
  pattern is convergent, so the test passed for everything except the
  pathological `a` → `aa` shape.

### Changed

- **Breaking: a zero-match run now exits 2 unless you opt in.** Pass
  `--at-least 0` (CLI) / `at_least: 0` (MCP) to get the previous
  `already_applied` + exit 0 behavior. This affects re-running a finished
  rewrite from a retry loop, and `--check` against an already-converted
  tree — both now need `--at-least 0`. `--at-least 0` was documented in
  `PlanOptions` and `docs/src/safety.md` but had no effect before this
  change, because the early return swallowed it in both directions.

- **Breaking: `non_convergent` split into three error kinds.** A rewrite
  can fail to converge for two genuinely different reasons, and they
  needed opposite fixes while printing identical text:

  - `non_convergent_replacement` — the replacement still matches the
    pattern (`'Outcome'` → `'ReadOutcome'`). Narrowing the pattern, e.g.
    with word boundaries, fixes it. Decidable from the pattern alone via
    `CompiledPattern::is_convergent`.
  - `non_convergent_context` — the replacement is clean, but the rewrite
    pulls surrounding text into a new match (`'ab'` → `'a'` over
    `aabb`). Word boundaries will not help. Only observable per file.
  - `non_convergent_script` — a `--script` run. The replacement is
    computed per match, so neither cause can be attributed.

  All three messages now name `--allow-non-convergent`, which the single
  old message omitted even though the neighbouring `SyntaxRegression`
  error named its own override. Agents matching `error == "non_convergent"`
  must update; a `startswith("non_convergent")` test still works.

## [0.1.15] — 2026-05-31

### Added

- `--search` flag: find match locations (file:line:col:snippet) without rewriting. Outputs grep-like human text or structured JSON (`kind: "search"`). Supports all filter flags, `--at-least`/`--at-most` guard, `--json`, `--quiet`, `--verbose`, and structural mode (`--lang` + `--ast`/`--query`).
- `recast_search` MCP tool: structured code navigation returning per-match line/column/snippet/capture. Supports regex and tree-sitter AST-aware queries; capture names distinguish definition from usage captures.

## [0.1.14] — 2026-05-29

### Added

- **Structural attr-aware delete (`--include-leading-attrs`).** In
  structural mode, deleting or replacing an item now optionally extends
  each match backward over the contiguous run of preceding
  `attribute_item` / doc-comment siblings — so deleting a function also
  removes its `#[test]` / `#[cfg(...)]` / `///` lines instead of
  orphaning them. This is the real fix for the orphaned-attribute class
  that the (syntactic-only) syntax-regression guard cannot catch: an
  orphaned `#[test]` parses clean.
  - A blank line ends the run (an attribute separated by an empty line
    is treated as detached and left in place). Plain `//` / `/* */`
    comments are never swallowed — only doc comments (`///`, `//!`,
    `/**`, `/*!`).
  - Node kinds are tree-sitter-rust's (`attribute_item`); languages
    without those kinds never extend (no-op), so the flag is safe to set
    in any language.
  - CLI `--include-leading-attrs` (structural mode only); MCP
    `include_leading_attrs: true` on `recast_structural`. Default off.

## [0.1.13] — 2026-05-29

### Added

- **Syntax-regression guard.** A third planner guard (alongside the
  match-count and convergence checks): for every changed file whose
  extension maps to a compiled tree-sitter grammar (rust, ts, tsx, js,
  py, sh, go, json, md), recast re-parses the post-image and rejects the
  rewrite if it introduces *new* parse errors relative to the pre-image.
  Catches greedy regex that strands a brace or truncates an expression
  before anything is written to disk. The check is a count delta — a
  file that was already unparsable stays acceptable as long as the
  rewrite doesn't make it worse. Runs at plan time, so `recast_preview`
  / `--diff` surface the regression too.
  - **Limitation (by design):** the guard is *syntactic*, not semantic.
    An orphaned `#[test]` left on the wrong item parses clean and is NOT
    caught — that is a rustc-level error one layer above tree-sitter. Use
    structural mode for shape-sensitive deletes.
  - Opt out per run with `--allow-syntax-errors` (CLI) /
    `allow_syntax_errors: true` (MCP `recast_preview` / `recast_apply` /
    `recast_structural`). On by default.
  - New `Error::SyntaxRegression` variant + `ErrorKind::syntax_regression`
    for JSON output.
  - New `Language::from_path` maps a file extension to its grammar; the
    guard is skipped (rewrite passes through unchecked) for extensions
    with no compiled grammar and for `--no-default-features` builds.

## [0.1.12] — 2026-05-22

Real-session feedback from a Claude Code user surfaced two
documentation gaps in v0.1.11's tool descriptions. Doc-only patch
release.

### Changed

- **MCP tool descriptions document the `\\n` footgun.**
  `recast_apply` / `recast_preview` `replacement` is a regex
  template — backreferences (`$1`, `${name}`) are interpolated but
  C-style escape sequences (`\\n`, `\\t`) are NOT decoded. An agent
  passing `"foo\\nbar"` ends up writing literal backslash-n on disk,
  not a newline. Descriptions now carry a `FOOTGUN —` block telling
  callers to use real LFs in the JSON string value, not the `\\n`
  escape.
- **Refined "when to use" threshold.** The flat "3+ files" rule
  under-served simple 4-site edits where `Edit` is genuinely faster.
  Descriptions now distinguish: **5+ sites** for simple text changes;
  **any count** for shape-sensitive changes (use
  `recast_structural`); **any count** when atomicity is required.
  Added an explicit `WHEN NOT TO USE` block so the agent can opt
  out without abandoning recast entirely for the harder cases.

## [0.1.11] — 2026-05-22

Agent-adoption pass for `recast-mcp`: real-world Claude Code survey
showed the agent defaulting to `Edit` / `write_file` loops even with
the MCP server installed. Three documentation-shaped fixes encode the
decision rule at every surface the agent reads.

### Changed

- **MCP tool descriptions rewritten with worked examples + decision
  rule.** `recast_preview`, `recast_apply`, `recast_structural`, and
  `recast_recover` now embed 2-3 concrete JSON invocations each plus
  the "if 3+ files, call recast first" trigger. The LLM tool-ranker
  reads these on every selection step; example-rich descriptions
  reduce uncertainty enough to flip the default away from `Edit`.
- **`ServerInfo.instructions` expanded** from one sentence into a
  decision-rule + two-step-workflow block. The MCP client injects
  this into its system prompt during handshake, so the heuristic
  reaches the agent before any tool call is considered.

### Added

- **`docs/src/agent-rules.md`** — copy-pasteable rules snippet for
  every common agent runtime (Claude Code, Cursor, Continue, Cline,
  Aider). Users drop the block into their project's `AGENTS.md` /
  `.cursorrules` / equivalent so the in-project system prompt
  doubles up with the MCP server's instructions field. Linked from
  both the root README and the `recast-mcp` crates.io README.

## [0.1.10] — 2026-05-22

Hotfix: replace the placeholder root README on the `recast-mcp`
crates.io page with a dedicated MCP-focused README. Otherwise
identical to 0.1.9.

### Fixed

- **`recast-mcp` crates.io listing showed CLI install instructions.**
  All three crates pinned `readme = "../../README.md"`, so the
  crates.io page for the MCP server told you to `cargo install
  recast-cli`. Added `crates/recast-mcp/README.md` with the MCP
  install + client-config + tool-list content and pointed the crate
  manifest at it. `recast-cli` and `recast-core` still share the
  root README (close enough to their actual landing-page audience).

## [0.1.9] — 2026-05-22

Post-`0.1.8` follow-through: a deep audit pass over the previously
untouched modules (walker, lockfile, json, rewrite, script, parallel),
the `recast-mcp` server crate for MCP-aware AI agents, a nightly
fuzz workflow, a criterion regression gate on PRs, and the symlink +
concurrent-apply regression tests that pin down behavior the audit
exposed.

### Added

- **`recast-mcp` crate.** Model Context Protocol server that exposes
  the recast engine to MCP-aware AI agents (Claude Desktop, Cursor,
  Continue, Cline, custom MCP clients). Library-linked against
  `recast-core` — no subprocess, no CLI string assembly, no JSON
  parse round-trip. Speaks JSON-RPC over stdio per MCP convention.
  Four tools, 1:1 with the planner API: `recast_preview`,
  `recast_apply`, `recast_structural`, `recast_recover`. Typed
  argument schemas (via `rmcp` 1.7 + `schemars` 1.x) so agents can't
  malform calls; engine errors propagate as `McpError` with the
  typed `kind` discriminator preserved in the payload.
- **Walker symlink regression tests.** Cover cycle detection,
  dangling links, escape-root behavior with/without
  `follow_symlinks`, and the gitignore interaction when following
  links. Symlink semantics now documented in `walker.rs` module
  doc-comment.
- **Concurrent-apply integration tests** in
  `crates/recast/tests/concurrency.rs`. External fs2 lock on
  `.recast.lock` forces `recast --apply` to exit non-zero with the
  `Locked` error; `--force` bypasses the guard.
- **Nightly fuzz workflow** (`.github/workflows/fuzz.yml`) runs three
  cargo-fuzz targets (compile_friendly_query,
  structural_rewrite_friendly, pattern_compile_convergence) for 60
  minutes each per day. Corpus cached across runs so coverage
  compounds.
- **Criterion regression gate** (`.github/workflows/bench.yml`) runs
  benches on every PR, diffs against the `main` baseline stored on
  `gh-pages`, comments + fails the check at >50% regression.

### Changed

- **Walker uses `WalkParallel`** instead of the single-threaded
  iterator. Honors the surrounding rayon pool's thread count so
  `--threads N` is now respected for the walk phase as well.
- **`label_for_path` fast path** for absolute / plain-relative paths
  — skips the PathBuf rebuild when no leading `./` needs stripping.
  Saves one allocation per labeled file in the planner's hot loop.
- **`from_apply` routes through `header(plan)`** to dedupe the
  JsonHeader construction; the two header builders no longer drift.

### Fixed

- **Lockfile error misclassification.** `acquire_workspace_lock`
  used to fold every `io::Error` from `try_lock_exclusive` into
  `Error::Locked`, hiding permission-denied / ENOSPC / EIO behind
  "another recast is already applying". Now matches on
  `ErrorKind::WouldBlock` and only that variant maps to `Locked`;
  every other variant propagates as `Error::Io` with the underlying
  source preserved.
- **Workspace lock derivation canonicalizes input paths** and locks
  at the deepest common ancestor. Two `--apply` invocations against
  the same tree from different CWDs (or one against `src/`, one
  against `src/sub/`) now share one `.recast.lock` instead of
  proceeding in parallel.
  - **Correction (Unreleased):** the `src/` versus `src/sub/` half of
    that claim was false. A common ancestor is computed from one
    invocation's own arguments, so it cannot unify two separate
    invocations naming different depths; a lock held on `src/` did not
    stop an apply to `src/sub/`. Fixed by keying on the VCS root.
- **EXDEV fallback** in `commit_one`, `rollback_committed`, and
  `recover_sweep`. A new `rename_with_exdev_fallback` helper catches
  `ErrorKind::CrossesDevices` from `fs::rename` and degrades to
  `copy + sync_all + remove_file`. Same-directory renames inside a
  normal filesystem never hit this path; overlayfs, unionfs, FUSE
  backends, and certain container layouts can return EXDEV even for
  lexically-sibling renames, so the apply now degrades cleanly
  rather than aborting.

## [0.1.8] — 2026-05-22

Post-`0.1.7` follow-through: residual cleanup-pass items + a CI
deprecation fix flagged by the 0.1.7 release run, plus a deep
correctness/durability audit pass over `commit`, `structural`, and
the CLI dispatch layer.

### Changed

- **`commit::apply_inner` hidden behind `#[cfg(test)]`.** Was
  `pub(crate)` so the rollback test could inject a mid-commit
  failure; that leaked the test-only seam into the production API.
  Production `apply_changes` and `commit_all` carry no hook
  references; `apply_inner` + `commit_all_with` exist only under
  `cfg(test)`. The two paths share a `finalize_apply` helper, and
  `commit_all` now delegates to a single `commit_all_with` impl with
  a no-op hook closure instead of duplicating the loop body.
- **Per-apply `NonceGen`** replaces the static `AtomicU64` counter
  inside `fn nonce()`. The struct is constructed once per
  `apply_changes` call and threaded by reference through stage and
  commit phases; sibling-filename uniqueness across rayon workers
  is unchanged, but the state is scoped to the invocation instead
  of living in static mutable memory.
- **`NonceGen::new` samples `SystemTime::now()` once** and stores
  it as a precomputed mix seed. The previous shape sampled the
  clock inside every `next()` call, so a 1k-file apply did 1k extra
  syscalls just to disambiguate sibling filenames.
- **`emit_diff` / `emit_apply` narrowed** from `&Cli` to
  `&OutputOptions, &Plan`. Dropped the transitive dependency on
  GuardOptions and StructuralCli substructs that those helpers
  never touched.
- **`--threads N` honored across the whole pipeline.** Previously
  only the regex planner ran inside the user-scoped rayon pool;
  scripted-plan, structural-plan, and the commit/stage phase all
  fell back to the global pool. The CLI now installs the pool once
  and wraps every parallel phase, regardless of mode.
- **Primary capture fallback in `structural::apply` is deterministic.**
  When a query lacks an explicit `@root`, the apply phase now picks
  the outermost-by-byte-range capture (smallest start, then largest
  end, then lowest capture index) instead of "the capture with the
  largest index", which was declaration-order dependent.

### Fixed

- **`recover_sweep` skips parentless sibling entries.** Previously
  fell back to `PathBuf::new()` as the HashMap target key when
  `path.parent()` returned None, silently bucketing unrelated
  parentless siblings together. Skip with a `trace!` line instead
  so recovery never makes cross-target decisions.
- **`recover_sweep` aggregates per-group errors** instead of
  bailing on the first failure. The user invokes `--recover`
  precisely when the tree is in a partial state; aborting at the
  first bad group left the rest unreconciled. All groups are
  attempted; the first error is propagated after the sweep so the
  exit code still reflects failure.
- **`structural::compile_friendly_query` passes child index, not
  node id, to `field_name_for_named_child`.** Was calling
  `field_name_for_child(child.id() as u32)`, conflating the
  pointer-derived opaque identifier with the positional child
  index. Generated `--ast` queries could silently drop / mis-name
  field annotations as a result.
- **UTF-8 corruption in three byte walkers.**
  `structural::parse_template`, `structural::substitute_metavars`,
  and `pattern::CompiledPattern::replacement_probe` advanced one
  byte at a time and pushed each raw byte as `char`, mojibaking
  every multibyte codepoint. All three now advance by a full UTF-8
  scalar via a shared `template_scan::utf8_char_len` helper.
- **`rollback_committed` no longer unlinks the target before
  restoring the backup.** The explicit `remove_file` was redundant
  (`rename` replaces atomically on Unix) and opened a window where
  neither the old nor the new content existed on disk.
- **`finalize_apply` fsyncs parent dirs before deleting backups.**
  The previous order unlinked the safety net before the rename
  batch's directory entries were durable; a crash in the window
  could leave the target absent with the backup already gone.
- **`structural::emit_node` is iterative.** The recursive
  implementation grew the stack proportionally to the depth of the
  user's `--ast` pattern AST, giving pathological patterns a
  stack-overflow vector. Replaced with an explicit `Open` / `Close`
  frame stack — identical output, bounded by heap.

### CI

- **`actions/checkout` / `actions/upload-artifact` /
  `actions/download-artifact` bumped from `@v4` to `@v5`** across
  audit, ci, docs, and release workflows. Closes the Node 20
  deprecation annotation surfaced by the v0.1.7 release run before
  the 2026-06-02 forced-Node-24 cutover.

### Removed

- **Windows as a supported target.** No longer running
  `cargo test` on `windows-latest`; no longer cross-compiling
  `x86_64-pc-windows-msvc` artifacts; no longer carrying the
  `#[cfg(windows)]` / `#[cfg(unix)]` carve-outs in source. The
  release matrix shrinks from seven targets to six (Linux gnu/musl
  × x86_64/aarch64 plus macOS x86_64/aarch64). The parent-directory
  fsync, the symlink walker tests, and the permission-preservation
  test all assume unix unconditionally now. `label_for_path` drops
  the backslash-to-forward-slash translation it carried for Windows
  diff headers.

## [0.1.7] — 2026-05-21

Post-`0.1.6` cleanup pass: targeted perf wins across the structural,
scripted, and commit pipelines plus a round of error-schema and DRY
hardening surfaced by an internal review.

### Performance

- **Structural mode is no longer per-file recompiled.** The tree-sitter
  `Query`, capture-index table, and rewrite template are built once
  per invocation as a shared `CompiledStructural`; only the
  `Parser` + `QueryCursor` are per-thread. `plan_structural_rewrite`
  now drives per-file work via `rayon par_iter().map_init(...)`. The
  rewrite template is pre-parsed into `Vec<TemplatePart::{Literal,
  Capture { index, name }}>` so capture-name lookup at match time is
  an index hit, not an O(N) byte scan.
- **`commit::stage_all` parallel.** Per-file write + `sync_all` runs
  on rayon workers so kernel fsync overlaps; commit phase stays serial
  for deterministic rollback. Local measurement: 500-file apply ~9ms,
  1000-file ~15ms (NVMe, ext4).
- **`plan_rewrite_scripted` parallel.** Each rayon worker gets a fresh
  sandboxed Rhai `Engine` via `ScriptRewriter::fresh()`; the compiled
  AST is shared. Enables `sync` feature on the rhai dep (Rc → Arc
  internally).
- **Single-pass match count in `rewrite_text`.** Drops the redundant
  `find_iter().count()` scan that ran before `replace_all` and the
  `before.to_owned()` clone on every changed file.
- **Cheaper regex convergence probe.** The per-file idempotency check
  uses `Regex::find_iter().count()` on the post-image instead of a
  full second `replace_all` round.
- **HashSet parent-dir dedup in fsync.** `best_effort_fsync_parents`
  was O(N²) via `Vec<PathBuf>::iter().any(...)`; now `HashSet<&Path>`.
- **Planner peak memory ~halved.** `FileChange::before` (full
  pre-image per changed file) is dropped — it was set during diff
  rendering and never read afterward. Worst-case (max_bytes 10 MiB ×
  max_files 1000) drops ~10 GiB from peak resident memory.
- **Hot-path micro-allocations trimmed.** `label_for_path` skips the
  `\` → `/` scan on Unix where it can't matter; structural splice
  pre-reserves `source.len() + (replacement - range) delta` so the
  output `String` doesn't realloc when matches grow text;
  `emit_node` writes literal-terminal predicates with `write!`
  instead of three intermediate `format!` Strings per terminal.

### Changed

- **Wire JSON field order shifted.** Plan / Apply / Check reports now
  emit `outcome`, `files_scanned`, `total_matches` as the shared
  prefix (extracted into `JsonHeader` with `#[serde(flatten)]`)
  followed by the mode-specific count. JSON members are unordered
  per spec so this is semantically identical, but the wire bytes do
  reorder. Snapshot fixtures updated.
- **`Error::kind()` returns `ErrorKind` directly.** The
  `Error → ErrorKind` mapping lives on `impl Error` instead of in
  `json::error_kind()`; the JSON module re-exports `ErrorKind` from
  `error` for back-compat.
- **`Language::from_name` returns `Result<Self, Error>`** instead of
  `Option<Self>`. Unknown names surface as `Error::UnknownLanguage`
  from the library boundary.
- **`RewriteOutcome` shape.** Dropped the `before` field — the caller
  already owns the pre-image. `changed()` method removed; compare
  `outcome.after != before` at the call site if needed.
- **`FileChange.before` field removed.** Was `#[serde(skip)]` and
  only used to render the diff during planning; `apply_changes` has
  always read from `after`. Pre-1.0 break for anyone reading the
  field directly; `FileChange.diff` carries the rendered diff.
- **`handle_plan_error` returns `Result<u8>`** instead of `u8` so a
  failed JSON serialize during error reporting is now observable
  rather than silently dropped.
- **CLI options grouped into substructs.** Output (`--diff` /
  `--json` / `--quiet` / `--verbose`), guards (`--at-least` /
  `--at-most` / `--allow-non-convergent` / `--max-bytes` /
  `--max-files`), and structural (`--lang` / `--query` / `--ast`)
  are now `#[command(flatten)]`-ed substructs. CLI surface
  byte-identical; only the in-code access path changes
  (`cli.output.json`, `cli.guard.max_files`, etc.).
- **`SiblingKind` enum drives recast-sibling filenames.** The
  `.{target}.recast.{token}.{nonce}` token (`bak` / `tmp`) is now
  emitted and parsed through one `SiblingKind::as_str` /
  `SiblingKind::from_token` pair so the two sides cannot drift.

### Added

- **`Error::InvalidThreads` + `Error::ThreadPool` variants** replace
  the synthetic `Error::Io { path: empty }` wrappers that
  `parallel::build_pool` used to emit for non-IO failures. JSON
  surfaces them as `invalid_threads` / `thread_pool` `error` kinds.
- **`ScriptRewriter::fresh()`** — sibling rewriter, new sandboxed
  Engine, shared AST. Designed for per-rayon-worker construction.
- **`template_scan` module** — shared `$NAME` / `${NAME}` / `$$$NAME`
  placeholder scanners. The regex convergence probe and the
  structural pattern preprocess + template parser now share one
  identifier grammar so the three byte walkers can't drift.
- **`plan::read_text_or_skip_binary`** — single helper that wraps the
  metadata + max-bytes check + `read_to_string` + UTF-8 skip. Used by
  both `plan_rewrite` and `plan_structural_rewrite`.
- **Multi-file structural criterion bench**
  (`bench_plan_structural_rewrite`) covering 10 / 100 / 500 file
  fixtures.

### Internal

- `commit::recover_sweep` reports `ignore::Error` via the existing
  `Error::Walk` variant instead of building a synthetic
  `Error::Io { path: empty }`.
- `commit` extracted `parent_dir` / `remove_nonced` helpers; rollback
  loops collapsed.
- Binary's `Language::from_name` / `dispatch(plan)` helpers consolidate
  the apply / check / diff trailer duplicated between `run` and
  `run_structural`.
- Binary `Cli` adds `min_matches()`, `paths_as_pathbufs()`,
  `recover_paths()`, and `acquire_workspace_lock_for(&cli)` helpers
  so the recurring `Some(at_least.unwrap_or(1))`, path conversions,
  the `--recover` clap-workaround fold, and the lock-root probe
  each live in one place.
- `CompiledStructural::apply` collects matches into a named
  `struct Hit { start, end, replacement }` instead of the positional
  `(usize, usize, String)` tuple it had before — readability only.

### Documentation

- `CHANGELOG.md` + `PLAN.md` §7.1 + `docs/src/json-schema.md`
  brought back in sync with the wire format (shared-header field
  order; full `ErrorKind` vocabulary including
  `invalid_threads` / `thread_pool`).
- `AGENTS.md` §11 records the harness-classifier workaround for
  `git commit`: split `git add` and `git commit` into separate
  shell calls; do not chain them with `&&` + heredoc.

## [0.1.6] — 2026-05-21

First successful crates.io release. v0.1.5's publish step failed
because the crates.io account hadn't verified its email yet; this
is the same content with the verified email now in place.

## [0.1.5] — 2026-05-21 (crates.io publish blocked on email verification)

Hotfix: v0.1.4's release matrix referenced the old `recast` package
name (renamed to `recast-cli` for the crates.io publish), so every
target leg failed to build and nothing shipped. The Cargo.toml
fix is the only code-level change; everything below is what 0.1.4
*was* meant to ship.

## [0.1.4] — 2026-05-21 (not shipped)

First crates.io release.

### Added

- Published to crates.io as `recast-core` (library) and `recast-cli`
  (binary). The bare `recast` name on crates.io is already taken by
  an unrelated serialization-format crate; the installed binary is
  still called `recast`. Install via `cargo install recast-cli`.
- Tag-pushed releases now publish both crates automatically via a
  new `publish-crates` job in `.github/workflows/release.yml`,
  gated on the `CARGO_REGISTRY_TOKEN` repository secret.
- Concurrent-apply lockfile (`.recast.lock` per workspace), `--force`
  escape hatch. Two `recast --apply` against the same tree no longer
  interleave; second invocation errors out cleanly.
- Friendlier tree-sitter query errors with line/column + caret;
  `--ast` parse failures name the grammar that choked.
- Criterion benchmark suite (`cargo bench --features lang-rust,script
  -p recast-core`) covering regex compile, plan over 10/100/500
  files, and a structural rewrite over a 200-fn source.
- mdBook documentation under `docs/`, deployed to
  https://stoica-mihai.github.io/recast/ on every push to `main`.

### Changed

- Workspace MSRV bumped from 1.85 to 1.89 to unlock
  `std::fs::File::sync_all` + `unlock` + `OpenOptions::truncate(false)`.
- Error chains print one cause per line instead of the previous
  `{err:#}` double-printed style.

## [0.1.3] — 2026-05-21

Big release bundling every prod-readiness item landed since v0.1.2:
structural-mode atomic apply, crash recovery (`--recover`), friendly
`$NAME` / `$$$ELLIPSIS` patterns, proptest harness, eight tree-sitter
grammars (Rust, TS, TSX, JS, Python, Bash, Go, JSON, Markdown), and a
release matrix that now ships aarch64-linux and musl static binaries
alongside the existing x86_64-linux / macOS / Windows targets.

### Added

- **Tree-sitter grammars** wired up for structural mode:
  - Tier 1: TypeScript / TSX / JavaScript (with JSX) / Python
  - Tier 2: Bash / Go
  - Tier 3: JSON / Markdown
  `Language` enum variants: `Rust | TypeScript | Tsx | JavaScript |
  Python | Bash | Go | Json | Markdown`. CLI names accept the obvious
  aliases (`ts`, `tsx`, `jsx`, `py`, `sh`, `golang`, `md`, …).
- **Per-language cargo features.** `structural` feature is gone;
  replaced by `lang-rust`, `lang-ts`, `lang-js`, `lang-python`,
  `lang-bash`, `lang-go`, `lang-json`, `lang-md`, and the
  convenience `lang-all`. At least one `lang-*` must be enabled
  for structural mode to compile.
- **Friendly `$NAME` / `$$$ELLIPSIS` patterns.** `--ast 'fn $NAME() {}'`
  compiles target-language source into a tree-sitter query, with
  `$NAME` for single-node capture and `$$$NAME` for variable-shape
  subtree capture.
- **Crash recovery sweep.** `recast --recover PATHS` scans for
  leftover `.recast.bak.*` / `.recast.tmp.*` siblings from a
  previously interrupted `--apply` and restores or cleans up.
- **Structural `--apply` is atomic** — now routed through the same
  two-phase commit + rollback used by regex/script modes.
- **Cross-compiled Linux release binaries.** The release matrix
  builds aarch64-unknown-linux-gnu plus x86_64 / aarch64
  unknown-linux-musl via cross-rs, so Alpine, distroless, and
  AWS Graviton consumers get pre-built artifacts. The `recast` binary defaults to
  `["script", "lang-all"]` so `cargo install --path crates/recast`
  still gets the full surface; users can opt out with
  `--no-default-features --features lang-rust` for a slim binary.
- **Proptest harness** covering compile / rewrite / template /
  friendly-pattern paths so adversarial input never panics.

### Breaking

- `--features structural` no longer exists — pick `lang-*` features.
- `recast-core` workspace dep now has `default-features = false` at
  the workspace level; downstream `recast` re-opts in.

## [0.1.2] — 2026-05-21

Windows build hotfix for the release workflow. The `rustix::fs::fsync`
call was Unix-only; the x86_64-pc-windows-msvc leg of the v0.1.1
release matrix failed to compile and the publish step was skipped, so
v0.1.1 shipped without binaries.

### Fixed

- Replace `rustix::fs::fsync` with `std::fs::File::sync_all()`
  (cross-platform). Parent-directory fsync is now `#[cfg(unix)]`-gated;
  Windows relies on per-file `sync_all` for durability.
- Drop the `rustix` workspace dependency entirely (no longer needed).

## [0.1.1] — 2026-05-21

Re-tag of 0.1.0 to ship pre-built binaries via the new release
workflow. No source-level feature changes vs 0.1.0.

### Fixed

- `cargo deny` no longer flags `recast-core` as a wildcard
  dependency (explicit `version = "=0.1.x"` pin on the workspace
  path dep).

### CI

- New `.github/workflows/release.yml` builds `recast` for
  `x86_64-unknown-linux-gnu`, `x86_64/aarch64-apple-darwin`, and
  `x86_64-pc-windows-msvc`, packages binary + README + LICENSE +
  CHANGELOG into a `.tar.gz` (or `.zip` on Windows) per target with
  a `.sha256` sidecar, and attaches everything to the matching
  GitHub Release.

## [0.1.0] — 2026-05-21

First tagged alpha. Charter from `PLAN.md` (phases 0–6) delivered;
shipped as an unpublished workspace (no crates.io release yet,
`publish = false`). Hardening tasks listed in §"Path to ready" remain
before a 1.0 ship: crash-time recovery sweep, structural `--apply`
through the 2-phase commit, cross-platform CI matrix, fuzz tests,
more tree-sitter grammars.

### Added

- **Phase 0 scaffold** — workspace layout (`crates/recast` +
  `crates/recast-core`), CI (`ci.yml`, `audit.yml`), `rustfmt`, `clippy`,
  `cargo-deny`, AGENTS.md / CLAUDE.md operating manual, MIT license.
- **Phase 1 MVP** — regex find/replace via the `regex` crate; unified
  diff preview via `similar`; `--apply` writes; match-count guard
  (`--at-least`, `--at-most`); convergence (idempotency) check; parallel
  per-file work via `rayon`.
- **Phase 2 atomicity** — two-phase commit: sibling temp + fsync, then
  per-file `original → backup` and `temp → original` rename pair. On any
  commit-phase failure the rename log walks back in reverse and restores
  every committed file from its backup; remaining staged temps are
  deleted. Test injects a mid-commit failure and verifies the tree is
  bit-identical to the pre-image.
- **Phase 3 filters** — `ignore`-crate integration with
  `-t/--type`, `-T/--type-not`, `-g/--glob`, `--no-ignore`, `--hidden`.
- **Phase 4 JSON schema** — `--json` emits one schema-locked line per
  invocation: `kind` ∈ `plan` | `apply` | `check` | `error`, plus
  machine-readable `error` kind and `exit_code` on the error variant.
  `insta` snapshots in `crates/recast-core/src/snapshots/` lock the wire
  format. Documented in `PLAN.md §7.1`.
- `--threads N` — explicit rayon worker count via a dedicated thread
  pool installed for the scan.
- `--completions <shell>` — bash, zsh, fish, elvish, powershell.
- `--stdin` — read input from stdin, rewrite once, write to stdout.
  Skips the walker and commit phases for one-shot pipelines.
- **Phase 5 scripted replacements** — feature-gated `script` flag
  pulls in `rhai`. `recast --script foo.rhai 'pattern' '' paths/`
  runs the script per regex match; the return value becomes the
  replacement. Script sees `captures` (array; index 0 is the full
  match) and `whole` (full-match alias, since `match` is a Rhai
  reserved keyword). Sandbox caps: 1M operations, 1 MiB strings,
  1024 array entries, expression depth 64. Available in `--stdin`
  too. Scripted scans run sequentially (rhai engine isn't `Sync`).
- **Phase 6 structural rewrites** — feature-gated `structural`
  flag pulls in `tree-sitter` + `tree-sitter-rust`. `recast
  --lang rust --query '<s-expr>' '' '<template>' paths/` parses
  each file with the named grammar, runs the tree-sitter Query
  against it, and substitutes the captures into the template.
  `$name` / `${name}` references the capture; `@root` (or the
  outermost capture when absent) defines the replace range.
  Supports `--stdin`, `--check`, `--apply`, default diff. Only
  Rust shipped initially; the `Language` enum is the extension
  point for more grammars.
- Tracing spans via `tracing` at `DEBUG` (phase markers) and `TRACE`
  (per-file events). `RUST_LOG=debug` surfaces them.
- Public-API rustdoc on every exported item; a `docs` CI job runs
  `cargo doc --no-deps -- -D warnings`.

### Fixed

- Diff path labels drop leading `./` so unified-diff headers read
  `a/src/a.rs` instead of `a/./src/a.rs` when the user passes `.` as
  the root.

### Tests

- 77 unit + integration tests at the time of writing. Snapshots cover
  JSON output (11 cases) and unified-diff output (4 cases). Integration
  tests under `crates/recast/tests/cli.rs` spawn the binary via
  `assert_cmd` and verify exit codes for every mode.
