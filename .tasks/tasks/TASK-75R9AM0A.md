---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-75R9AM0A
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P0
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "2RJ7HTGPX9AS"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:6caf3a54a1e94abe890f1c2224e2286af396e71d79896dc884f4316cc6a378f0"
---

# Keep dollar signs in a --literal replacement

## Description

<!-- task:description:start -->
rewrite_text always expands the replacement as a template, so with --literal a replacement of $100 or ${panel.id}-icon loses text and still exits 0. The MCP literal argument has the same fault. It has already damaged real edits.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: With --literal, the replacements $100, $HOME/bin, ${panel.id}-icon and $$ are written unchanged, through the CLI, --stdin and recast_apply.
- [ ] AC-2: A property test shows that any literal replacement appears verbatim in the output, and it fails on the code before the fix.

## Removed criteria

## Notes

## History

- 2RJ7HTGPX9AS 2026-12-26T11:08:12Z claude: Created
