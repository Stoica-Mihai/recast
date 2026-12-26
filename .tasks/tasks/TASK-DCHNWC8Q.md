---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-DCHNWC8Q
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "YRZZ767JW4N5"
created: "2026-12-26T20:56:10Z"
updated: "2026-12-26T20:56:10Z"
fingerprint: "sha256:b536d9b84de21d8e9bcd4a9cba8585fb84278227cdc9e870ef6bd8389ee39642"
---

# Leave hidden files out with --type

## Description

<!-- task:description:start -->
recast --search foo --type rust . finds .h.rs beside a.rs without --hidden, and so do a rewrite and types over MCP. A hidden folder is not entered. The owner decided on 2026-12-26 that hidden files are left out unless asked for. An include glob that names a hidden file still brings it in, as cli-reference.md says.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: With --type rust and without --hidden, .h.rs is neither found nor rewritten, and a.rs is, through the command and over MCP. With --hidden both are. A hidden file that is itself a path is still taken.
- [ ] AC-2: When nothing matches, the matches in such files are counted in in_hidden_files.

## Removed criteria

## Notes

## History

- YRZZ767JW4N5 2026-12-26T20:56:10Z claude: Created
