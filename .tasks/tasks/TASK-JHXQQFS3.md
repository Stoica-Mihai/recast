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
revision: "N2DV0Y78TKH1"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:18:19Z"
fingerprint: "sha256:09fe548464db15c0fec32d833f627ece0fa38c3d6ee2dde4a4b76cbcbde2c5f7"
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

- 2026-12-26T11:18:19Z claude: A preview of 1000 changed files was 10 MB of text, so the size limit matters. The diff is computed today and dropped at json.rs:115.

## History

- N2DV0Y78TKH1 2026-12-26T11:18:19Z claude: Added note
- F1VDYS91V75M 2026-12-26T11:08:12Z claude: Created
