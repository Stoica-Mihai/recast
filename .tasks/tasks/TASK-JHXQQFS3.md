---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-JHXQQFS3
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "F1VDYS91V75M"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:7b8c12939ed39e8fb8b0744c41d91976a48833060709d9e3a7e7e18019bfec30"
---

# Return the diff from previews and applies

## Description

<!-- task:description:start -->
recast_preview promises unified diffs but returns only paths and match counts, and --json has the same gap. recast_apply returns only a file count. Agents rarely preview, so the apply response matters most.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The preview and apply responses of every MCP rewrite tool, and --json, list each file with its matches and its diff.
- [ ] AC-2: Output has a size limit. Past it the response says that it is truncated and still lists every file. A test covers just under the limit and at it.
- [ ] AC-3: The descriptions, both READMEs and the JSON schema page match the response.

## Removed criteria

## Notes

## History

- F1VDYS91V75M 2026-12-26T11:08:12Z claude: Created
