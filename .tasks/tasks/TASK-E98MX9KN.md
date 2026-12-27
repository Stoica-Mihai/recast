---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-E98MX9KN
story: STORY-RPETQ6CQ
sprint: null
status: cancelled
priority: P3
assignee: null
blocked_by: [TASK-JHXQQFS3]
tags: []
waiting_on: null
commits: []
revision: "X0DY4GKFDMH4"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:24:52Z"
fingerprint: "sha256:2aae3486fab7daaa26c4d6bf950d43b75fc52a136bdc94c56fdbbbd80da1e41e"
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

- X0DY4GKFDMH4 2026-12-27T09:24:52Z claude: Moved todo -> cancelled: recast is retired, see TASK-5QC3YYDX. The owner cancelled the open tasks on 2026-12-27.
- 11909XD0XTX9 2026-12-26T11:18:16Z claude: Created
