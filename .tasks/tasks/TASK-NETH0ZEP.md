---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NETH0ZEP
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-2ZDA6G5K]
tags: []
waiting_on: null
commits: []
revision: "CC823G4N146N"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:25Z"
fingerprint: "sha256:3a2caddedfc064b9713dfc04aeb337dd567d81d3bc4c5f8595545a5724994e9c"
---

# Mix types of rule in one batch

## Description

<!-- task:description:start -->
A batch holds only renames, so a regex and a structural rule cannot share one preview and one rollback. Found by reading the code.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A batch holds rename, regex and structural rules, each reading the original text. Two rules that claim overlapping text are refused and nothing is written.

## Removed criteria

## Notes

## History

- CC823G4N146N 2026-12-26T11:18:25Z claude: Renamed task to: Mix types of rule in one batch
- R1EJZ5GRVWMC 2026-12-26T11:18:16Z claude: Created
