---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-AX3GXGSK
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "BW6NDZ21VTXV"
created: "2026-12-26T18:41:03Z"
updated: "2026-12-26T18:41:03Z"
fingerprint: "sha256:e5b855b1d3d3b438f68eece1322064d5afd804d3814c86fc49d1a1f41391a0b6"
---

# Say in the JSON when no file was searched

## Description

<!-- task:description:start -->
With --at-least 0, a rewrite that searched no file reports the outcome already_applied, with --json and over MCP. A caller takes that for finished work. The text output says it right since bd7390e.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The outcome is nothing_searched when every file was skipped or there was none, and already_applied when at least one file was searched and nothing matched. json-schema.md and the changelog name it, as a breaking change.

## Removed criteria

## Notes

## History

- BW6NDZ21VTXV 2026-12-26T18:41:03Z claude: Created
