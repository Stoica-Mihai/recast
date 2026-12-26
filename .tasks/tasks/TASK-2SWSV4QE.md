---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2SWSV4QE
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-ZEQ4MQY3]
tags: []
waiting_on: null
commits: []
revision: "4D9J0YVWF30T"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:6fb0746d8d137a9833ac096db4a60bd35910180252b9446abb70e2ebde3d9f40"
---

# Shorten the MCP tool descriptions

## Description

<!-- task:description:start -->
The tool list is about 25 KB, which every session pays for. recast_preview and recast_apply account for 11.7 KB and repeat each other.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The tool list is at most 12 KB, and a test holds the limit. The rules that prevent a wrong call are still there, each in one place.

## Removed criteria

## Notes

## History

- 4D9J0YVWF30T 2026-12-26T11:18:16Z claude: Created
