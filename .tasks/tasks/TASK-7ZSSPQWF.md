---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-7ZSSPQWF
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "V8MEFN69557X"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:5449f848d12f895664e99fbf3fa2c8e275ff3178299f215d728ff0c5652bbc67"
---

# Mark which MCP tools only read

## Description

<!-- task:description:start -->
No tool carries annotations, so a client cannot treat recast_preview and recast_search differently from the tools that write.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: tools/list marks recast_preview and recast_search as read-only and every other tool as one that can write, also those that write only with apply set. A gate fails for a tool without annotations.

## Removed criteria

## Notes

## History

- V8MEFN69557X 2026-12-26T11:18:16Z claude: Created
