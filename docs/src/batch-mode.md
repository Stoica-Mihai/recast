# Several changes at once (`--batch`)

Make different changes in one preview and one apply: rename the **same**
identifier differently in different parts of the tree, or make several edits
to the same files.

```bash
recast --batch rewrites.json
recast --apply --expect <digest> --batch rewrites.json
```

## The case `--rename` cannot express

[`--rename`](./rename-mode.md) applies one map everywhere it is pointed.
That covers chains and swaps, but not `Outcome` becoming `GlobOutcome`
under `src/glob/` and `ReadOutcome` under `src/editor/`: those are two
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

## A list of edits

A rule can have `edits` in place of `rename`:

```json
{
  "rewrites": [
    {"paths": ["src"], "edits": [
      {"pattern": "parse\\((\\w+)\\)", "replacement": "parse($1, mode)"},
      {"pattern": "use old;", "replacement": "use new;", "literal": true}
    ]}
  ]
}
```

`pattern` and `replacement` are required, and mean what they do in
[regex mode](./regex-mode.md). An empty `replacement` deletes the matches. The
rest is optional and holds for that edit alone:

| Key | Default | Meaning |
|---|---|---|
| `literal` | `false` | as `--literal` |
| `word` | `false` | as `--word` |
| `ignore_case` | `false` | as `--ignore-case` |
| `at_least` | `1` | how many matches this edit has to find; `0` allows none |
| `allow_non_convergent` | `false` | as `--allow-non-convergent` |

The [idempotency check](./regex-mode.md#idempotency-check) runs for each edit
as if it were the only one. So two edits that swap `width` and `height` pass,
and an edit that would match its own result is refused also when another one
may.

A list holds no scripts and no structural patterns. Those stay runs of their
own.

Over MCP, `recast_preview` and `recast_apply` take the same `edits`, with the
`paths` of the call.

## Every rule and every edit has to match

A rule that matches nothing in its own paths ends the run with exit code 2,
before any write, also when the other rules matched:

```text
recast: rule 2: match-count guard violated: found 0, required at least 1
```

For an edit the error says `edit 2 of rule 1`, or `edit 2` when there is only
one rule. When several fall short, it names the first.

`--at-least 0` allows a rename to match nothing. An edit has its own `at_least`
for that. A larger `--at-least` counts the matches of all rules together.

## Order does not matter

Every rule is evaluated against the **same original snapshot** of each
file, never against another rule's output, and so is every edit of a list.
They are independent views of one tree, not a pipeline, so there is no
ordering for a caller to get wrong, and swapping two entries in the file
cannot change the result.

What they change in one file is then merged by position.

## Conflicts

Two scopes may overlap. What matters is whether they claim the same text.

Two renames with the same new name collapse into one, and the batch proceeds:

```json
{
  "rewrites": [
    {"paths": ["src"],        "rename": {"Outcome": "ReadOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}}
  ]
}
```

With different names the whole batch refuses, before any write:

```json
{
  "rewrites": [
    {"paths": ["src"],        "rename": {"Outcome": "GlobOutcome"}},
    {"paths": ["src/editor"], "rename": {"Outcome": "ReadOutcome"}}
  ]
}
```

```text
recast: two changes claim the same text in src/editor/mod.rs: `Outcome`
would become `GlobOutcome` under rule 1 and `ReadOutcome` under rule 2.
Each text can be changed only once
```

Claims that only partly overlap conflict too. With `a-b` renamed to `X` by
rule 1 and `b-c` to `Y` by rule 2, the text `a-b-c` is refused:

```text
recast: two changes claim the same text in src/a.txt: `a-b-c` would become
`X-c` under rule 1 and `a-Y` under rule 2. Each text can be changed only
once
```

Edits are held to the same, and two of them conflict also when they would write
the same. Claims that touch without overlapping are both made.

Exit code 3, zero writes. Rules and edits are numbered from 1, in file order.

## One approval for the whole batch

A batch carries a digest like any other plan, so it gets
a single [approval](./approved-apply.md) rather than one per scope:

```bash
recast --apply --expect 3543a412...b859 --batch rewrites.json
```

If anything inside the scopes moved between preview and apply, including
a file that matched nothing, the run stops:

```text
recast: plan digest mismatch: the tree is not the one that preview
produced, so applying would write something nobody reviewed. Approved
3543a412...b859, tree now yields 14602de0...4c15. Re-run the preview, read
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
- The keys of `rename` are literal and match as whole words, the same as
  `--rename`.
- A key that a rule or an edit does not have is an error.
- Works with `--check`, `--diff`, `--json`, `--expect`, the match-count
  guard, and every filter flag. `--allow-non-convergent` has no effect on it.
- `-g` globs are matched relative to **each path** of each rule, not to the
  working directory. With the paths `src/glob` and `src/editor`,
  `-g '**/*.rs'` matches and `-g '**/editor/**'` does not, because nothing
  below those paths is named `editor` any more.
- Over MCP the scoped renames are the `recast_batch` tool, with the same
  `rewrites` shape as the file. It takes no `edits`.
