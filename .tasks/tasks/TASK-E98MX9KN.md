---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-E98MX9KN
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-JHXQQFS3]
tags: []
waiting_on: null
commits: []
revision: "11909XD0XTX9"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:8bc7477e67f909c81d0b2d8d3071eaed4016e736363f66214905c205f70816b3"
---

# Leave out single matches

## Description

<!-- task:description:start -->
If one of 50 matches is wrong, the whole pattern has to be reworked. The preview could give each match a stable ID, and --skip could leave those out. This does not make recast interactive.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Skipping one of two matches on the same line changes only the other, through the CLI and MCP.
- [ ] AC-2: An ID that no longer names a match, because the file changed, is refused and nothing is written.

## Removed criteria

## Notes

## History

- 11909XD0XTX9 2026-12-26T11:18:16Z claude: Created
