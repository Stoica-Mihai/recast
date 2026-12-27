# JSON output schema

`--json` emits exactly **one line of compact JSON** on stdout per
invocation. Snapshot-locked in `crates/recast-core/src/snapshots/` —
changing field names or order is a breaking change.

Errors go to **stdout** too (not stderr) so agents have a single stream
to parse.

## Common shape

Every report carries a `kind` discriminator:

```text
kind: "plan" | "apply" | "check" | "search" | "error"
```

The reports of a rewrite share `outcome`, `files_scanned`, `total_matches` and
`digest` as a header that appears in that order; the mode-specific
count (`files_changed` / `files_written` / `files_would_change`) follows.
`files_scanned` counts every file that was found, also the skipped ones.

`outcome` says what the run means for the caller:

- `changes`: at least one file changes, or would.
- `already_applied`: some file was searched, and nothing in it changes.
- `nothing_searched`: every file was skipped, or there was none. Nothing is known
  about what they hold.

The last two need `--at-least 0`. Without it such a run is the error
`too_few_matches`.

### `unmatched_names`

The report of a rename that found some of its names lists the ones it did not
find, after `digest`. Without any the field is absent:

```jsonc
"unmatched_names": ["Outcme"]
```

### `skipped`

Every report but an error says what was not searched:

```jsonc
"skipped": {
  "other_encoding": 1,       // text that is not UTF-8
  "unreadable": 0,           // files and folders that could not be opened
  "too_large": 1,            // over --max-bytes
  "binary": 212,
  "files_truncated": false,
  "files": [
    { "path": "src/names.c", "reason": "other_encoding", "detail": "not UTF-8" },
    { "path": "src/dump.sql", "reason": "too_large",
      "detail": "20971520 bytes, over the limit of 10485760" }
  ]
}
```

The four counts are always complete. `files` lists what may hold matches, by
reason and then by path, and at most 50 of them; `files_truncated` is `true`
when there are more. For text in another encoding `detail` names it when recast
can tell, such as `UTF-16 LE`.

A binary file that is itself a path of the run comes after them in `files`, with
the reason `binary`, and at most 50 of those too. A binary file below a folder is
only counted. An `outcome` of `already_applied` does not say that a file in
`files` was searched.

An error `too_few_matches` has the same `skipped` when some file was skipped.

### `near_misses`

An error `too_few_matches` that found nothing at all says what a slightly
different run would have found:

```jsonc
"near_misses": {
  "unchanged": 1,                   // already read as the replacement does
  "with_lf_line_ends": 2,           // fail only because the lines end in CR LF
  "ignoring_case": 2,
  "without_word": 1,                // inside longer words
  "in_hidden_files": 1,
  "in_ignored_files": 2,
  "in_hidden_and_ignored_files": 3, // in files that are both
  "files_of_other_types": 4,        // files, left out because of `--lang`
  "incomplete": true                // the search of those files stopped at its limit
}
```

A count of zero is left out, `incomplete` is there only when it is `true`, and
without any of them the error has no `near_misses`. See
[When nothing matches](cli-reference.md#when-nothing-matches) for what is
counted.

## `plan` (default mode)

```jsonc
{
  "kind": "plan",
  "outcome": "changes" | "already_applied" | "nothing_searched",
  "files_scanned": 5,
  "total_matches": 3,
  "digest": "<64 hex characters>",
  "files_changed": 2,
  "diffs_truncated": false,
  "skipped": { /* see above */ },
  "changes": [
    {
      "path": "src/a.rs",
      "matches": 2,
      "diff": "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-old old\n+new new\n"
    },
    {
      "path": "src/b.rs",
      "matches": 1,
      "diff": "--- a/src/b.rs\n+++ b/src/b.rs\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n"
    }
  ]
}
```

`changes` lists every file that would change, with its match count and its
unified diff. In a file name, bytes that are not UTF-8 show as U+FFFD.

### The size limit

The diffs of one report hold at most 32768 bytes together, counted before
JSON escaping. `--max-diff-bytes N` changes that, and so does
`max_diff_bytes` over MCP. `0` leaves out every diff, as `--quiet` does.
The limit does not change the plan, so an approval holds whatever its value.

Diffs are included in file order. When they pass the limit:

- `diffs_truncated` is `true`.
- The first diff that does not fit stops after its last whole line that
  does, and its file has `"diff_truncated": true`.
- The files after it have no `diff`. Neither does the first one, when not
  even its first line fits.
- Every file is still listed with its match count.

```jsonc
{
  "diffs_truncated": true,
  "changes": [
    { "path": "src/a.rs", "matches": 2, "diff": "..." },
    { "path": "src/b.rs", "matches": 900, "diff": "...", "diff_truncated": true },
    { "path": "src/c.rs", "matches": 1 }
  ]
}
```

## `apply`

```jsonc
{
  "kind": "apply",
  "outcome": "changes" | "already_applied" | "nothing_searched",
  "files_scanned": 5,
  "total_matches": 3,
  "digest": "<64 hex characters>",
  "files_written": 2,
  "diffs_truncated": false,
  "skipped": { /* see above */ },
  "changes": [
    {
      "path": "src/a.rs",
      "matches": 2,
      "diff": "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-old old\n+new new\n"
    }
    // one entry for each file written
  ]
}
```

`changes` and `diffs_truncated` mean the same as in `plan`, under the same
[size limit](#the-size-limit). The diffs show what was written.

An apply with `expect` (`--expect`) has no `diff` in any entry, only `path`
and `matches`: the caller approved the preview, and has had the diffs.
`diffs_truncated` is then `false`, because no limit cut anything. A limit that
the caller sets, `max_diff_bytes` or `--max-diff-bytes`, brings the diffs back
up to that limit. `--quiet` is a limit of `0`.

```jsonc
"diffs_truncated": false,
"changes": [
  { "path": "src/a.rs", "matches": 2 }
]
```

`not_removed` is there only when a backup could not be deleted, and comes before
`changes`. The files are written all the same:

```jsonc
"not_removed": [
  { "path": "src/.a.rs.recast.bak.17", "detail": "Permission denied (os error 13)" }
]
```

## `check`

```jsonc
{
  "kind": "check",
  "outcome": "changes" | "already_applied" | "nothing_searched",
  "files_scanned": 5,
  "total_matches": 3,
  "digest": "<64 hex characters>",
  "files_would_change": 2,
  "skipped": { /* see above */ }
}
```

## `search`

```jsonc
{
  "kind": "search",
  "files_scanned": 10,
  "total_matches": 1,
  "skipped": { /* see above */ },
  "files": [
    {
      "path": "src/auth.rs",
      "matches": [
        // "capture" only with --lang
        { "line": 84, "column": 5, "snippet": "struct TokenExpiry" }
      ]
    }
  ]
}
```

## `error`

```jsonc
{
  "kind": "error",
  "error":
      "too_few_matches"
    | "too_many_matches"
    | "non_convergent_replacement"
    | "non_convergent_context"
    | "non_convergent_script"
    | "plan_digest_mismatch"
    | "malformed_plan_digest"
    | "invalid_arguments"
    | "invalid_batch"
    | "batch_conflict"
    | "invalid_rename_map"
    | "rename_map_diverges"
    | "too_many_files"
    | "too_many_scanned"
    | "file_too_large"
    | "other_encoding"
    | "invalid_regex"
    | "pattern_too_complex"
    | "unknown_group"
    | "invalid_glob"
    | "no_file_matches"
    | "apply_leftover"
    | "outside_allowed_roots" // only from the MCP server
    | "walk"
    | "io"
    | "file_changed"
    | "incomplete_rollback"
    | "hard_linked"
    | "syntax_regression"
    | "script_parse"
    | "script_runtime"
    | "unknown_language"
    | "structural_query"
    | "structural_template"
    | "structural_parse"
    | "locked"
    | "invalid_threads"
    | "thread_pool",
  "message": "human-readable description",
  "exit_code": 2 | 3,
  "remedies": [
      "at_least" | "at_most" | "max_bytes" | "max_files" | "max_scan"
    | "word" | "without_word" | "ignore_case" | "hidden" | "no_ignore"
    | "allow_non_convergent" | "allow_syntax_errors" | "split_hard_links"
    | "force_lock" | "threads"
  ],
  "near_misses": { /* see above */ },  // only in too_few_matches
  "skipped": { /* see above */ },      // only in too_few_matches
  "not_restored": [ /* see below */ ], // only in incomplete_rollback
  "not_removed": [ /* see below */ ]   // only in incomplete_rollback
}
```

`incomplete_rollback` is an apply that failed and could not be undone in full.
`not_restored` lists every file that does not have its original text, and the
`backup` that holds it. `not_removed` lists the temp files that are still
there. A list that is empty is left out:

```jsonc
"not_restored": [
  { "path": "src/a.rs", "backup": "src/.a.rs.recast.bak.17",
    "detail": "Is a directory (os error 21)" }
],
"not_removed": [
  { "path": "src/.b.rs.recast.tmp.18", "detail": "Permission denied (os error 13)" }
]
```

The `exit_code` field mirrors the process exit code so agents can branch
on `kind: "error"` without re-reading `$?`.

Every error of a `--json` run is printed this way, also one that comes
before the scan, such as an unreadable batch file or an unknown flag. A
call that recast refuses for its flags is `invalid_arguments`. It exits
with 2 when the argument parser finds the mistake, and with 3 when recast
finds it afterwards. Over MCP it is the error for an argument that is
missing, unknown, of the wrong type or in conflict with another one.

Over MCP the type is `kind` in the `data` of the error, and the message starts
with it: `recast: locked: ...`.

`remedies` lists the knobs that could clear this error, most useful
first, and is empty when the fix is to change the pattern or the tree
instead. **Branch on it rather than reading `message`**, which is prose.
`recast-core` names the knob, not the flag, because it does not know
whether it is serving the CLI or the MCP server — so the same
`non_convergent_replacement` reports `["word", "allow_non_convergent"]`
here, prints `see --word / --allow-non-convergent` on the CLI, and says
`set word or allow_non_convergent` over MCP.

`too_few_matches` offers `at_least` only when something matched. When nothing
did, the pattern is probably wrong, and accepting zero would hide that. Its
`remedies` are then the options that would bring in some of the
[near misses](#near_misses), or empty. `without_word` means turning `word` off;
over MCP it is spelled `word=false`.

One knob is deliberately CLI-only. `force_lock` appears in this list but
has **no MCP argument**: a crashed holder releases its `flock` on exit,
so a held lock always means a live process is mid-apply, and the MCP
`locked` error returns `"remedies": []`. Wait and retry, or stop and
ask — there is nothing to set.

## Stability

Every shape above has an `insta` snapshot test. Any PR that changes
field names, drops a field, or reorders them shows up as a snapshot
diff in review — there's no quiet schema drift.
