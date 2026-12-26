---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-63ZTNK4K
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "GPGB6YMRDS7J"
created: "2026-12-26T18:53:49Z"
updated: "2026-12-26T18:53:49Z"
fingerprint: "sha256:0e10b15551f63b52264d74fdb61853ade3ccabf66a9f26a11539f732455db45c"
---

# Name the rule or the name that matched nothing

## Description

<!-- task:description:start -->
A batch whose second rule has a typo exits 0 when the first one matches, and so does a rename of several names. Only the total is checked. A batch rule names its folders and has to match there. A rename map can be wide on purpose, so it gets a note.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A batch rule that matches nothing ends the run before any write, and the error names the rule. at_least 0 allows it.
- [ ] AC-2: A rename that applied says which of its names matched nothing, in the text output, with --json and over MCP.

## Removed criteria

## Notes

## History

- GPGB6YMRDS7J 2026-12-26T18:53:49Z claude: Created
