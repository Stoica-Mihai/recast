# Scoped rename batches (`--batch`)

Rename the **same** identifier differently in different parts of the
tree, in one preview and one apply.

```bash
recast --batch rewrites.json
recast --apply --expect <digest> --batch rewrites.json
```

## The case `--rename` cannot express

[`--rename`](./rename-mode.md) applies one map everywhere it is pointed.
That covers chains and swaps, but not `Outcome` becoming `GlobOutcome`
under `src/glob/` and `ReadOutcome` under `src/editor/` — those are two
maps over two scopes.

Doing it as two invocations means two previews, two approvals, and a
window between them in which the tree can move. A batch is one plan.

## The file

JSON, a list of rules, each a scope plus the renames inside it:

```json
{
  "rewrites": [
    {"paths": ["src/glob"],   "rename": {"Outcome": "GlobOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}}
  ]
}
```

```bash
recast --batch rewrites.json
```

```text
--- a/src/editor/mod.rs
+++ b/src/editor/mod.rs
@@ -1 +1 @@
-fn scan() -> Outcome { Outcome::Ok }
+fn scan() -> ReadOutcome { ReadOutcome::Ok }
--- a/src/glob/mod.rs
+++ b/src/glob/mod.rs
@@ -1 +1 @@
-fn read() -> Outcome { Outcome::Ok }
+fn read() -> GlobOutcome { GlobOutcome::Ok }
recast: 2 file(s) would change, 4 match(es) across 2 scanned.
recast: plan 3543a412d40604aa6b1572f2ad4647f24aa8f4293d755abab1b9a6792a28b859
recast: apply exactly this with --expect 3543a412d40604aa6b1572f2ad4647f24aa8f4293d755abab1b9a6792a28b859
```

A rule's `paths` may name a directory, a single file or a
[glob](cli-reference.md) such as `src/**/*.rs`. A rule covers the
files that a lone `--rename` over the same paths would scan, so a file that
`.gitignore` or a filter hides from one rule is left to the others.

How a path is spelled does not matter: `.` and `src`, or `src` and its
absolute path, reach the same files. Each file is read, counted and written
once, however many rules cover it.

Each rule's map is validated exactly as a lone `--rename` would be, so a
batch cannot smuggle in a [self-feeding
map](./rename-mode.md#how-the-check-works).

## Every rule has to match

A rule that matches nothing in its own paths ends the run with exit code 2,
before any write, also when the other rules matched:

```text
recast: rule 2: match-count guard violated: found 0, required at least 1
```

`--at-least 0` allows it. A larger `--at-least` counts the matches of all rules
together.

## Order does not matter

Every rule is evaluated against the **same original snapshot** of each
file, never against another rule's output. Rules are independent views
of one tree, not a pipeline — so there is no rule ordering for a caller
to get wrong, and swapping two entries in the file cannot change the
result.

Edits from the rules that cover a file are then merged by position.

## Conflicts

Two scopes may overlap. What matters is whether they claim the same site
for the same text.

Same replacement — the edits collapse into one, and the batch proceeds:

```json
{
  "rewrites": [
    {"paths": ["src"],        "rename": {"Outcome": "ReadOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}}
  ]
}
```

Different replacements — the whole batch refuses, before any write:

```json
{
  "rewrites": [
    {"paths": ["src"],        "rename": {"Outcome": "GlobOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}}
  ]
}
```

```text
recast: batch rules disagree in src/editor/mod.rs: `Outcome` would
become `GlobOutcome` under rule 1 and `ReadOutcome` under rule 2. Narrow
the scopes so each site is claimed once
```

Claims that only partly overlap conflict too. With `a-b` renamed to `X` by
rule 1 and `b-c` to `Y` by rule 2, the text `a-b-c` is refused:

```text
recast: batch rules disagree in src/a.txt: `a-b-c` would become `X-c`
under rule 1 and `a-Y` under rule 2. Narrow the scopes so each site is
claimed once
```

Exit code 3, zero writes. Rules are numbered from 1, in file order.

## One approval for the whole batch

A batch carries a digest like any other plan, so the scoped rewrite gets
a single [approval](./approved-apply.md) rather than one per scope:

```bash
recast --apply --expect 3543a412…b859 --batch rewrites.json
```

If anything inside the scopes moved between preview and apply — including
a file that matched nothing — the run stops:

```text
recast: plan digest mismatch: the tree is not the one that preview
produced, so applying would write something nobody reviewed. Approved
3543a412…b859, tree now yields 14602de0…4c15. Re-run the preview, read
the new diff, and approve that
```

Changes **outside** every rule's scope do not invalidate the approval.
They were never scanned, so they cannot affect what gets written.

## Locking

`--apply --batch` takes the workspace lock over the union of the rules'
own scopes, before planning. The batch file supplies the scopes, so no
paths are passed on the command line and none are assumed.

## Notes

- `--batch` takes the place of PATTERN and REPLACEMENT; pass neither.
- Keys are literal and match as whole words, the same as `--rename`.
- Works with `--check`, `--diff`, `--json`, `--expect`, the match-count
  guard, and every filter flag.
- `-g` globs are matched relative to **each path** of each rule, not to the
  working directory. With the paths `src/glob` and `src/editor`,
  `-g '**/*.rs'` matches and `-g '**/editor/**'` does not, because nothing
  below those paths is named `editor` any more.
- Over MCP this is the `recast_batch` tool, with the same `rewrites`
  shape as the file.
