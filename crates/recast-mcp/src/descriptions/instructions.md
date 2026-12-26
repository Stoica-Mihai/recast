Rewrites and searches many files at once. For the same change in several files, use these tools and not a loop of edits, `sed` or a script of your own: they fail when nothing matches, and undo everything when one file fails.

WHICH TOOL
- `recast_preview`, then `recast_apply` with the same arguments: a regex, literal text or a script, in any language. Different edits to the same files go in one call, as `edits`.
- `recast_rename`: several names at once, also when they touch, such as a swap.
- `recast_batch`: one name that gets a different new name in each folder.
- `recast_structural`: code by its syntax tree.
- `recast_search`: only find.

NOTHING MATCHED
- After an apply of the same change it is most likely done. Stop.
- Otherwise the error says in `near_misses` what was close. Change the pattern, or set what `remedies` names. Do not go back to single edits.
- Set `hidden` or `no_ignore` only when those files are meant to be changed. Ignored files are mostly build output and dependencies.

ERRORS have a `kind`, and in `remedies` the arguments that could help. Without any, change the pattern or stop.
- `invalid_arguments`: nothing ran. Correct the arguments as the message says, and call again.
- `non_convergent_replacement`: the pattern matches its own result, so a second run would change it again. Set `word`, or `allow_non_convergent` when the replacement is meant to keep the match and add to it.
- `locked`: another process is writing to this tree right now. Wait and try again, or tell the user.
- `file_changed`: a file was edited during the apply, and everything was undone. Preview again.
- `hard_linked`: other names of the file would keep the old text. Ask the user before you set `split_hard_links`.
- `incomplete_rollback`: `not_restored` lists files without their original text, and the `backup` that holds it. Stop and tell the user.
- `outside_allowed_roots`: the user limited this server to the folders in the message. Do not make the change another way. Ask the user.
- `apply_leftover`: the path is a file that a killed apply left. A `.NAME.recast.bak.NUMBER` holds the original text of NAME. Tell the user, and do not delete it.
