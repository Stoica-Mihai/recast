---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-WE5839EA
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: [TASK-NMTA2RQE]
tags: []
waiting_on: null
commits: []
revision: "VZMZZ07RASYP"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:38ae792048d6fdb72b9466b98df6286a52742344e669861c1052118d1e8643d5"
---

# Keep a change only if a command passes

## Description

<!-- task:description:start -->
The syntax guard cannot see a compile error. An option such as --verify 'cargo check' would keep the backups until the command ends and restore them if it fails.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A command that fails, cannot be started or passes its time limit restores every file, says so and exits with an error. A command that passes keeps the change.
- [ ] AC-2: A process killed while the command runs is handled by --recover.
- [ ] AC-3: Over MCP the command comes from the server's configuration and never from the caller.

## Removed criteria

## Notes

## History

- VZMZZ07RASYP 2026-12-26T11:18:16Z claude: Created
