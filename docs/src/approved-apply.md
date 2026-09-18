# Approving a preview (`--expect`)

Make the change that lands be the change you reviewed.

## The gap this closes

Preview and apply are two separate invocations. Each one rescans and
builds its own plan. Anything that edits the tree in between — you, a
formatter on save, another agent — changes what apply writes, and
nothing tells you:

```bash
recast --literal --word Outcome ReadOutcome src/
# --- a/src/a.rs
# -let a: Outcome = x;
# +let a: ReadOutcome = x;
# recast: 1 file(s) would change, 1 match(es) across 2 scanned.

#        ... src/b.rs gains an `Outcome` here ...

recast --apply --literal --word Outcome ReadOutcome src/
# recast: applying 2 file(s), 2 match(es).
```

Two files were written. One of them never appeared in the diff.

That shape is the dangerous one: `src/b.rs` matched **nothing** at
preview time, so it wasn't in the reviewed output at all. A check that
only watched the files due to change would not have noticed.

## Using it

Preview prints a digest:

```bash
recast --literal --word Outcome ReadOutcome src/
# recast: 1 file(s) would change, 1 match(es) across 2 scanned.
# recast: plan 4f21…  (64 hex characters)
# recast: apply exactly this with --expect 4f21…
```

Pass it back to apply:

```bash
recast --apply --expect 4f21… --literal --word Outcome ReadOutcome src/
```

If anything in scope moved, the run stops before writing:

```text
recast: plan digest mismatch: the tree is not the one that preview
produced, so applying would write something nobody reviewed.
Approved 4f21…, tree now yields 9ab7…. Re-run the preview, read the new
diff, and approve that
```

Exit code 3, zero writes.

## What the digest covers

- The semantics version, so an approval can't cross a tool upgrade that
  changes how rewrites behave.
- The recipe: mode, pattern, replacement, rename pairs, script body,
  structural query and template.
- Every option that shapes matching — `--literal`, `--word`,
  `--ignore-case`, `--single-line` — and the guards and filters.
- The workspace root.
- **Every scanned candidate**, matched or not: its path and a hash of
  its contents as the planner read them.

That last point is the one that matters. A file with no match is still
part of the approval, because it is exactly the file that can quietly
join the change set.

Content hashes come from the same read that produced the post-images.
Validating one read and writing from another would leave the gap open.

## What it does not do

`--expect` guarantees **correspondence with the preview you approved**.
It is not a lock against the world:

- An external writer can still change a file in the moment between the
  check and the rename. recast's workspace lock coordinates recast
  processes with each other, not with arbitrary programs.
- Changes outside the scan scope don't invalidate an approval, by
  design — they can't affect the result.
- The apply is rollback-capable, not a filesystem transaction: on
  failure the tree is restored, but a reader watching mid-commit can see
  a partially renamed tree.

## Over MCP

`recast_preview` returns `digest` in its JSON. Pass it as `expect` to
`recast_apply`:

```jsonc
// preview →
{ "kind": "plan", "outcome": "changes", "digest": "4f21…", … }

// apply ←
{ "pattern": "Outcome", "replacement": "ReadOutcome",
  "paths": ["src/"], "literal": true, "word": true,
  "expect": "4f21…" }
```

A stale approval comes back as `kind: "plan_digest_mismatch"`; a
truncated one as `kind: "malformed_plan_digest"`. Both have empty
`remedies` — there is no argument that makes a stale approval valid.
Re-preview and review the new diff.

## Abbreviations are for reading

`--expect` takes the full 64-character digest. The short form that
appears in logs is for recognising a plan at a glance, not for approving
one — a prefix is far cheaper to collide on purpose.
