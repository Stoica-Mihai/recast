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
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "CM490WZESA7Q"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T18:01:39Z"
fingerprint: "sha256:83c67f76559b62f55262d657b2a7d3319e90015d03eb1673b395c70ce75f1cd4"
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

- CM490WZESA7Q 2026-12-26T18:01:39Z claude: Edited AC-2
- 4CBMCSA64TN7 2026-12-26T18:01:36Z claude: Edited blockers
- VZMZZ07RASYP 2026-12-26T11:18:16Z claude: Created
