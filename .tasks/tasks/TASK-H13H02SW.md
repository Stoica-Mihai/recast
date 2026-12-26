---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-H13H02SW
story: STORY-B31KS26R
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: [TASK-2ZDA6G5K]
tags: []
waiting_on: null
commits: []
revision: "CBEMWN8ZQ468"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:306e6a68c2ac5ec42be9b3311ac99d3b8282487842fb51e4ec2bd31de009f320"
---

# Accept a quoted glob as a path

## Description

<!-- task:description:start -->
The help and the MCP schema say paths or globs, but a quoted src/**/*.rs fails with No such file or directory. An MCP caller has no shell to expand it.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: src/**/*.rs works as a path in the CLI and MCP. A glob that finds no file is an error that names it. A real file whose name holds a bracket still works.

## Removed criteria

## Notes

## History

- CBEMWN8ZQ468 2026-12-26T11:08:12Z claude: Created
