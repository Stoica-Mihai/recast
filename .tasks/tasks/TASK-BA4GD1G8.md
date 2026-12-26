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
revision: "Y4X2EFPERJAD"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:e2a8ca7d442a66d46a0d583f02f1a817db9917e13e4135cb23387697bf3ca7ee"
---

# Limit the MCP server to a folder

## Description

<!-- task:description:start -->
The server changed a file outside its working directory when given an absolute path. Without the new setting the behaviour stays as it is.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: With an allowed root set, every tool refuses a path outside it before reading. This covers an absolute path, one with .., a symlink that leads out, a batch scope, a script file and recast_recover.

## Removed criteria

## Notes

## History

- Y4X2EFPERJAD 2026-12-26T11:18:16Z claude: Created
