---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-P4V0SHTG
story: STORY-ATQG10EF
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "GKD1PW78VE0V"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:62c4ce4a04bde112368ac32a68e09e4f3d1e7340fafd42c386593f6845a3da7a"
---

# Make the rollback tests able to fail

## Description

<!-- task:description:start -->
rollback_leaves_originals_when_stage_fails never makes staging fail. The mid-commit test filters leftover recast files out of its listing, so it cannot notice them.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The first test makes staging fail and checks the originals. The second fails when a temp or backup is left behind. Each is shown failing on a planted fault.

## Removed criteria

## Notes

## History

- GKD1PW78VE0V 2026-12-26T11:08:12Z claude: Created
