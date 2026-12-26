# Safety guarantees

The seven things that make recast safer than `sed` / `sd` / a Python
heredoc.

## 1. Match-required guard

Default `--at-least 1` makes a silent zero-match exit impossible. An
agent that types the wrong pattern gets an immediate non-zero exit
instead of "looks like it worked".

The error says what was close: matches with another case, inside longer words,
in hidden or ignored files, or missed only because the lines end in CR LF. See
[When nothing matches](cli-reference.md#when-nothing-matches).

Override with `--at-least 0` if you really do want to allow no-op runs. The
error does not suggest it, because it would also hide a wrong pattern.

A match that was not looked for is not passed over in silence either. A file
that is not UTF-8, too large or unreadable is skipped, and every report names
it with the reason. `--strict` stops the run instead. See
[Skipped files](cli-reference.md#skipped-files). A file that is too much for a
pattern with [lookaround](regex-mode.md#lookaround) ends the run with
`pattern_too_complex`.

A path has to lead somewhere too. One that does not exist, or a glob such as
`src/**/*.py` that leads to no file, stops the run, also when the other paths
have matches.

The replacement is checked as well. One that names a group the pattern does
not have, such as `$1_new` for `(\w+)_old`, is refused with `unknown_group`
before any write instead of deleting the matched text. There is no
override: write `${1}_new`, or `$$` for a dollar sign.

## 2. Idempotency / convergence

Before any write, recast re-applies the rewrite to its own post-image.
If any file would change again, the run is aborted with one of three
errors, split by cause because the fixes differ:
`non_convergent_replacement` (the replacement still matches the pattern
— narrow it, usually with word boundaries), `non_convergent_context`
(the replacement is clean but the rewrite pulls surrounding text into a
new match — word boundaries will not help), and
`non_convergent_script` (a `--script` run, where the replacement is
computed per match so the cause is not knowable up front). All three
name `--allow-non-convergent` as the override. A `--lang` run is checked in the
same way and has only the first of them.

Examples that pass:
- `'old' -> 'new'`
- `'fn (\w+)_old' -> 'fn ${1}_new'`

Examples that get rejected:
- `'a' -> 'aa'` (grows on every run)
- `'foo' -> 'foofoo'`

A successful first run followed by a re-run has nothing left to match,
so it is the guard in section 1 that decides the outcome, not
convergence. Re-run with `--at-least 0` to get `already_applied` and
exit 0; the default `--at-least 1` exits 2, because from the planner's
side an already-converted tree and a mistyped pattern are the same
observation.

## 3. Syntax-regression guard

For every changed file whose extension maps to a compiled tree-sitter
grammar (`.rs`, `.ts`, `.tsx`, `.js`/`.mjs`/`.cjs`/`.jsx`, `.py`,
`.sh`/`.bash`, `.go`, `.json`, `.md`), recast re-parses the post-image
and counts parse errors. If the rewrite introduces *new* errors
relative to the pre-image, the run is aborted with a
`syntax_regression` error before anything is written.

The comparison is a count delta, so a file that was already unparsable
(mid-refactor, exotic macro) stays acceptable as long as the rewrite
doesn't make it worse. This catches a greedy regex that strands a brace
or truncates an expression.

```text
# regex deletes the `fn open(` line but leaves the body + closing brace
recast --apply 'fn open\(\) \{\n' '' src/   # → syntax_regression, nothing written
```

**Limitation — syntactic, not semantic.** The guard sees parse errors,
not compiler errors. Deleting a function body while leaving its
`#[test]` attribute behind produces *valid syntax* (the attribute just
binds to the next item); tree-sitter does not flag it, so the guard does
not fire. That class is a job for `cargo check` or, better, for
[structural mode](structural-mode.md), which removes the attribute along
with the item.

Override per run with `--allow-syntax-errors` (CLI) /
`allow_syntax_errors: true` (MCP). Files with no compiled grammar — and
`--no-default-features` builds with every `lang-*` feature off — skip the
guard and pass through unchecked.

## 4. Two-phase apply with rollback

```
Phase A (stage)   per file:   write .recast.tmp beside it, copy its mode, fsync
Phase B (commit)  per file:   rename the original to .recast.bak, compare it with
                              what was read, rename .recast.tmp to the original
Phase C (finish)  per folder: fsync, then delete the backups
```

A failure in any phase before the backups are deleted undoes all of it: every
original is moved back and every temp file is deleted, so the files are as
they were.

This applies to every mode that rewrites.

**A file that changed is not overwritten.** The apply compares each original
with the text that was read for the plan, after it is moved aside and before
the new text takes its place. A file that was edited, deleted, replaced by a
folder or given another mode or owner in the meantime ends the apply with
`file_changed`, and every file gets its original back. A program that already
had the file open can still write to the original after that check.

**A rollback that fails says so.** The error is then `incomplete_rollback`. It
names every file that does not have its original text, why, and the backup that
holds the original, and every temp file that could not be deleted. A file that
someone wrote to after the apply replaced it is left as it is and named in the
same way. Move the originals back yourself. No other run deletes a backup.

**A temp file is never easier to read than its original**, apart from the access
lists of macOS, see below. It is created for its owner only, and gets the mode of
the original once the text is in it. It also gets the owner and the group where
the system allows that. Without its group, the new group and everyone else get
only the rights that both had: `640` becomes `600`.

**What belongs to a file stays with it.** The new file gets the extended
attributes of the original and, on Linux, its access list. An attribute that
cannot be set ends the apply, and the error names it. A few that the system
writes itself, such as `security.ima`, are left to the system.

**On macOS an access list is not kept.** It is not an extended attribute there, so
the new file does not get the list of the original. A folder can also have a
list that every new file in it inherits. The new file then has that list, and may
be easier to read than its original.

**A symlink stays a symlink.** A link that you name as a path, or that is followed
over MCP with `follow_symlinks`, leads to the file that is rewritten, also when
that is outside the paths. The temp file and the backup are beside that file. A
link that leads to another file by the time of the apply is `file_changed`.

**A hard link is not split in silence.** A rewrite puts a new file in the place of
the original, so the other hard links would keep the old text. When a file that
would change has more than one, the run stops with `hard_linked` before any
write, in a preview too. `--split-hard-links` (CLI) or `split_hard_links: true`
(MCP) goes on: each path in the run becomes a file of its own. A link that is made
between the plan and the write is not noticed.

**The renames last through a power loss.** Every folder is synced before a backup
is deleted. A folder that you may not read cannot be synced, and is passed
over.

## 5. A killed apply keeps the originals

An apply that is killed, or stopped by a power loss, cannot undo itself. Every
original it had moved is still beside its file as `.NAME.recast.bak.NUMBER`, and
new text that is not in place yet is in `.NAME.recast.tmp.NUMBER`. To find them:

```bash
find . -name '.*.recast.bak.*' -o -name '.*.recast.tmp.*'
```

- With a `.recast.tmp.` file among them, the apply did not finish. Move every
  backup back, as in `mv src/.a.rs.recast.bak.17 src/a.rs`, then delete the
  `.recast.tmp.` files.
- With backups alone, and no message that an undo failed, every file has its new
  text. Check that each file is there, then delete the backups.

**No run reads, writes or deletes these files.** A scan passes over them, also with
`--hidden`, `--no-ignore` or a glob that matches them. Naming one as a path is the
error `apply_leftover`, which says where a backup belongs.

## 6. Workspace lock

`--apply` takes an exclusive non-blocking lock so two
concurrent rewrites against the same tree don't interleave. The second
invocation gets an immediate `locked` error with exit 3 instead of
corrupting the tree. The same lock covers the MCP `recast_apply`, `recast_rename`,
`recast_batch` and `recast_structural` tools (with `apply`), and is taken
*before* planning so the inputs cannot move between the read that builds the
post-images and the write that commits them.

**What the lock is keyed on.** The enclosing VCS checkout — the nearest
ancestor holding `.git`, `.hg`, `.jj`, or `.svn` — not the paths a given
invocation happens to name. So `recast --apply … src/` and
`recast --apply … src/sub/` contend with each other, as do two runs from
different working directories. A glob counts as the folder in front of it.

**Where the file lives.** `$XDG_RUNTIME_DIR/recast/<hash>.lock`, or the
system temp directory when `XDG_RUNTIME_DIR` is unset. Never inside your
working tree, so a rewrite leaves no untracked file behind. The name is
a stable hash of the canonical root; the error message names the tree so
you don't have to decode it.

**The file is never deleted, on purpose.** Unlinking a lockfile on
release breaks mutual exclusion: a process still holding a descriptor on
the old inode and a process creating a fresh file at the same path end
up locking two different objects, and both succeed. The leftover files
are zero bytes and live in a directory the system clears.

**Limits worth knowing.**

- The lock is advisory and per-user. `$XDG_RUNTIME_DIR` is mode `0700`,
  so two *different* users rewriting one shared tree will not see each
  other's lock.
- A tree with no VCS marker has no principled root, so it falls back to
  the common ancestor of the path arguments. For those trees the
  `src/` versus `src/sub/` gap above still applies.
- Rollback is per-invocation, not cross-invocation. The lock stops
  interleaving; it is not a transaction across separate runs.

`--force` bypasses the lock for cases you genuinely understand, such as two
runs whose paths share no file. A killed run leaves no lock behind.
`--check` and `--diff` skip the lock since they don't write.

## 7. Version control data is out of reach

No scan enters `.git`, `.hg`, `.jj` or `.svn`. A rename over `.` with
`--hidden` cannot rewrite a branch name in `.git/HEAD` or break the link
between a worktree and its repository. This holds for every mode and for each
scope of a batch, and there is no option to turn it off.
The one way in is to name a path inside, such as `.git/config`.

## Keep the MCP server in a folder

An agent can give the server any path that you may read and write. To limit it,
start it with `recast-mcp --root DIR`, once for each folder it may go into:

```json
{ "command": "recast-mcp", "args": ["--root", "/home/me/project"] }
```

Every tool then refuses a path that leads out of these folders with the error
`outside_allowed_roots`, which names the path and the folders. Nothing is read
or written, also not by a batch with only one rule outside. What counts is where
a path leads once every `..` and symlink in it is resolved. This holds for:

- each path and each folder in front of a glob
- the default path, when the server runs in a folder outside
- the file in `script_path`
- a symlink that `follow_symlinks` finds on the way. One that is not followed,
  or that a filter leaves out, is no problem.

A `DIR` that does not exist or is not a folder stops the server at the start. A
relative one starts at the folder the server runs in.

**This guards against a mistake of the agent. It is not a sandbox.** An agent
with a shell or another tool can still go anywhere. A link that is changed
between the check and the write is not noticed, and a hard link inside to a file
that also has a name outside is a file inside. To say why it stops, the server
looks up where a refused path leads.

The `recast` command has no such option: whoever types the command names its
paths.
