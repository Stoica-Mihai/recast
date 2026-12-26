---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-BA4GD1G8
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "5QP6X08JS3ZM"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T18:01:40Z"
fingerprint: "sha256:1f1734c250359966710d0c7bc7ea2014ff1178c28da27cbfc56f744f7b21087a"
---

# Limit the MCP server to a folder

## Description

<!-- task:description:start -->
The server changed a file outside its working directory when given an absolute path. Without the new setting the behaviour stays as it is.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: With an allowed root set, every tool refuses a path outside it before reading. This covers an absolute path, one with .., a symlink that leads out, a batch scope and a script file.

## Removed criteria

## Notes

## History

- 5QP6X08JS3ZM 2026-12-26T18:01:40Z claude: Edited AC-1
- Y4X2EFPERJAD 2026-12-26T11:18:16Z claude: Created
