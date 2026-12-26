Rewrites and searches many files at once. For the same change in several files, use these tools and not a loop of edits, `sed` or a script of your own: they fail when nothing matches, and undo everything when one file fails.

WHICH TOOL
- `recast_preview`, then `recast_apply` with the same arguments: a regex, literal text or a script, in any language. Different edits to the same files go in one call, as `edits`.
- `recast_rename`: several names at once, also a swap.
- `recast_batch`: one name that gets a different new name in each folder.
- `recast_structural`: code by its syntax tree.
- `recast_search`: only find.

NOTHING MATCHED
- After an apply of the same change it is most likely done. Stop.
- Otherwise the error says what was close. Change the pattern, or set what the end of the error names. Do not go back to single edits.
- Set `hidden` or `no_ignore` only when those files are meant to be changed. Most ignored files are build output.

An ERROR starts with its type, as in `recast: locked: ...`. If arguments could help, it ends with `set` and their names. If not, change the pattern or stop.
- `invalid_arguments`: nothing ran. Correct them as the message says.
- `non_convergent_replacement`: a second run would change the result again. Set `word`, or `allow_non_convergent` if the replacement is meant to keep the match and add to it.
- `locked`: another process is writing here now. Wait and try again, or tell the user.
- `file_changed`: a file was edited during the apply, and everything was undone. Preview again.
- `hard_linked`: other names of the file would keep the old text. Ask before you set `split_hard_links`.
- `incomplete_rollback`: the message lists files without their original text, and where that is. Stop and tell the user.
- `outside_allowed_roots`: the user limited this server to the folders named. Ask, and do not make the change another way.
- `apply_leftover`: the path is a file that a killed apply left, maybe the only copy of an original. Tell the user, and do not delete it.
