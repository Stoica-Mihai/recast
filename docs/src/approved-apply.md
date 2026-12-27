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
```

```text
recast: 1 file(s) would change, 1 match(es) across 2 scanned.
recast: plan 590d1f2256acb3ac59139056439a96b0a03545c794e144a7c0b21051facf1e0f
recast: apply exactly this with --expect 590d1f2256acb3ac59139056439a96b0a03545c794e144a7c0b21051facf1e0f
```

Pass it back to apply:

```bash
recast --apply --expect 590d1f22…1e0f --literal --word Outcome ReadOutcome src/
```

Both lines print all 64 characters. The `…` here is this page eliding
them for width; recast never abbreviates a digest itself.

If anything in scope moved, the run stops before writing:

```text
recast: plan digest mismatch: the tree is not the one that preview
produced, so applying would write something nobody reviewed. Approved
3543a412…b859, tree now yields 14602de0…4c15. Re-run the preview, read
the new diff, and approve that
```

Exit code 3, zero writes.

## What the digest covers

- The semantics version, so an approval can't cross a tool upgrade that
  changes how rewrites behave.
- The recipe: mode, pattern, replacement, rename pairs, script body,
  structural query and template.
- Every option that shapes matching — `--literal`, `--word`,
  `--ignore-case`, `--single-line` — and the guards and filters.
- The scope: the path arguments **as given**, and the workspace root
  they resolve into.
- **Every scanned candidate**, matched or not: its path and a hash of
  the bytes as the planner read them.

That last point is the one that matters. A file with no match is still
part of the approval, because it is exactly the file that can quietly
join the change set. The same goes for a file that was
[skipped](cli-reference.md#skipped-files), which may be one that can be
rewritten by the time of the apply. The reason is always part of the digest,
and so is what recast knows of the file:

- Text in another encoding, or a binary file: a hash of its bytes.
- A file over `--max-bytes`: its size. Its content is not hashed, because
  that would mean reading all of it. An edit that keeps the size goes
  unnoticed, and changes nothing, since the file is still not rewritten.
- A file or a folder that could not be opened: only that it could not.

Scope is hashed separately from the file list because two invocations
can enumerate the same files today and diverge tomorrow. Approving
`recast … src/` is not approving `recast … src/a.rs src/b.rs`, even
when both scan exactly the same two files.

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

Every tool that writes takes `expect`: `recast_apply`, `recast_rename`,
`recast_structural` and `recast_batch`. The last three preview when
`apply` is false; `recast_apply` always writes, so its dry run is
`recast_preview`.

Each dry run returns `digest` in its JSON. Pass it back as `expect`:

```jsonc
// preview →
{ "kind": "plan", "outcome": "changes", "digest": "4f21…", … }

// apply ←
{ "pattern": "Outcome", "replacement": "ReadOutcome",
  "paths": ["src/"], "literal": true, "word": true,
  "expect": "4f21…" }
```

The report of an apply with `expect` lists each file without its diff, which
the preview has returned. See [the `apply` report](json-schema.md#apply).

A stale approval comes back as `kind: "plan_digest_mismatch"`; a
truncated one as `kind: "malformed_plan_digest"`. Both have empty
`remedies` — there is no argument that makes a stale approval valid.
Re-preview and review the new diff.

## A prefix is not an approval

`--expect` takes the full 64-character digest and rejects anything
shorter, including a correct prefix of the right answer. Abbreviating
one for a commit message or a chat line is fine — a prefix is for
recognising a plan at a glance, and it is far cheaper to collide on
purpose than the whole digest.
