---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-75R9AM0A
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P0
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "97EKHVFEKGQQ"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:26:59Z"
fingerprint: "sha256:7209889a6fb54f987fb3020ee0e8edfd2b518994dbc3967679e2ac4e746c49c3"
---

# Keep dollar signs in a --literal replacement

## Description

<!-- task:description:start -->
rewrite_text always expands the replacement as a template, so with --literal a replacement of $100 or ${panel.id}-icon loses text and still exits 0. The MCP literal argument has the same fault. It has already damaged real edits.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: With --literal, the replacements $100, $HOME/bin, ${panel.id}-icon and $$ are written unchanged, through the CLI, --stdin and recast_apply.
  - Evidence: recast-build 2026-12-26T11:21:40Z
<!-- task:evidence:start -->
Commit 94b1eba. Tests literal_flag_writes_dollar_signs_unchanged, literal_flag_writes_dollar_signs_unchanged_on_stdin (CLI) and a_literal_replacement_keeps_its_dollar_signs_through_the_transport (recast_apply over stdio), each with $100, $HOME/bin, ${panel.id}-icon and $$. Before the fix all three failed, for example left: "a  b\n", right: "a $100 b\n". All 358 tests pass on 94b1eba alone. Full check on c815acc: fmt, clippy, test, doc and deny all exit 0, 375 tests passed, 0 failed; the tree was clean except for the untracked fuzz/Cargo.lock.
<!-- task:evidence:end -->
- [x] AC-2: A property test shows that any literal replacement appears verbatim in the output, and it fails on the code before the fix.
  - Evidence: recast-build 2026-12-26T11:21:40Z
<!-- task:evidence:start -->
Commit 94b1eba. Property test a_literal_replacement_appears_verbatim_in_the_output. Before the fix it failed with left: "", right: "$A", minimal input replacement = "$A"; that case is saved in proptest-regressions. It passes after the fix.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:26:59Z claude: Reviewed at c815acc in a separate checkout. The five checks exit 0, 375 tests passed. Compared with the installed old build by hand: -L PRICE with $100, ${panel.id}-icon, $$ and $HOME/bin lost text before and is written unchanged now, also over MCP.

## History

- 97EKHVFEKGQQ 2026-12-26T11:26:59Z claude: Moved review -> done: Accepted: both criteria hold, checked by hand against the old build
- 9W8G3M15FNBY 2026-12-26T11:26:59Z claude: Added note
- NZARWZE06D9W 2026-12-26T11:21:40Z recast-build: Moved in_progress -> review
- Z7GTN3XC35M1 2026-12-26T11:21:40Z recast-build: Checked AC-2
- TBZR7975CY9E 2026-12-26T11:21:40Z recast-build: Checked AC-1
- TQZAJB93A1PA 2026-12-26T11:14:45Z recast-build: Moved todo -> in_progress
- 3NECJ926SYPE 2026-12-26T11:14:44Z recast-build: Assigned to recast-build
- 2RJ7HTGPX9AS 2026-12-26T11:08:12Z claude: Created
