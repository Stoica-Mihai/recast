---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-P4V0SHTG
story: STORY-ATQG10EF
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "7CETQJ20X3GQ"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T15:23:28Z"
fingerprint: "sha256:a3ab895fd594d361b41dff4846888a4af7d74eea67d25360ad1cfc60f3094d1a"
---

# Make the rollback tests able to fail

## Description

<!-- task:description:start -->
rollback_leaves_originals_when_stage_fails never makes staging fail. The mid-commit test filters leftover recast files out of its listing, so it cannot notice them.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The first test makes staging fail and checks the originals. The second fails when a temp or backup is left behind. Each is shown failing on a planted fault.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commits 2b9c010 and d33b4c6. rollback_leaves_originals_when_stage_fails gives the last temp file a folder that takes no new file, so that staging fails after the others are written, and compares the whole tree. rollback_restores_tree_when_commit_fails_midway compares the whole tree, hidden files included. Planted: temp files stay after a failure, noticed by both; a backup is copied back and stays, noticed by the second; originals are not moved back, noticed by the second. Repeated on d33b4c6. Without a fault all 21 tests of the module passed. Between 6c7148b and d33b4c6 the first test failed too early to notice temp files, which is why it was changed. just check on d33b4c6: exit 0, 534 tests passed, none failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 7CETQJ20X3GQ 2026-12-26T15:23:28Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, no fault found that needs a change first
- NX1XK5A1P1BN 2026-12-26T15:20:37Z recast-build: Moved in_progress -> review
- MDPWPYDQ62NS 2026-12-26T15:20:37Z recast-build: Checked AC-1
- TD58Z0J2BE17 2026-12-26T14:12:57Z recast-build: Moved todo -> in_progress
- GKD1PW78VE0V 2026-12-26T11:08:12Z claude: Created
