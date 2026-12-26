Show what a regex, literal or scripted rewrite would change in many files. Nothing is written. Files in `skipped` were not searched. If the diffs are right, call `recast_apply` with the same arguments.

Add an argument. The pattern must not match its own result, or it is refused, because a second run would add it again:
`{ "pattern":"pane_title\\(([^(),]+)\\)", "replacement":"pane_title($1, slot)" }`
Make different edits to the same files in one call, here a swap:
`{ "edits":[{"pattern":"width", "replacement":"height"}, {"pattern":"height", "replacement":"width"}] }`
Raise the last number of each version, meant to change on every run:
`{ "pattern":"(\\d+\\.\\d+\\.)(\\d+)", "script_source":"captures[1] + (parse_int(captures[2]) + 1)", "allow_non_convergent":true }`
