---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-WE5839EA
story: STORY-RPETQ6CQ
sprint: null
status: cancelled
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "RQ2TK60WFW1M"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:24:50Z"
fingerprint: "sha256:bc047bf52802121de9155320dbcac003e710f8d9b158b0503f0839956473ede9"
---

# Keep a change only if a command passes

## Description

<!-- task:description:start -->
The syntax guard cannot see a compile error. An option such as --verify 'cargo check' would keep the backups until the command ends and restore them if it fails.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A command that fails, cannot be started or passes its time limit restores every file, says so and exits with an error. A command that passes keeps the change.
- [ ] AC-2: A process killed while the command runs leaves the originals beside their files, and the message shown before the command starts says so.
- [ ] AC-3: Over MCP the command comes from the server's configuration and never from the caller.

## Removed criteria

## Notes

## History

- RQ2TK60WFW1M 2026-12-27T09:24:50Z claude: Moved todo -> cancelled: recast is retired, see TASK-5QC3YYDX. The owner cancelled the open tasks on 2026-12-27.
- CM490WZESA7Q 2026-12-26T18:01:39Z claude: Edited AC-2
- 4CBMCSA64TN7 2026-12-26T18:01:36Z claude: Edited blockers
- VZMZZ07RASYP 2026-12-26T11:18:16Z claude: Created
