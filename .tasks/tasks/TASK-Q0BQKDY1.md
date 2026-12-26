---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-Q0BQKDY1
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "E4KHDZSR4041"
created: "2026-12-26T14:00:32Z"
updated: "2026-12-26T14:00:32Z"
fingerprint: "sha256:48d578c82117b00bbf6d5b1899508c53164b5919b8cd13e9b7f2ef3033d7c5d2"
---

# Apply --glob to every path, not only the first

## Description

<!-- task:description:start -->
A glob that holds a slash is matched from the first path only. With a/sub/f.txt and b/sub/f.txt, -g '!sub/*.txt' over the paths a b leaves out only the first, so an apply changes a file that was excluded. An include glob misses the second without a word. cli-reference.md says a glob is relative to each path argument, and that is what is meant.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Over the paths a b, -g 'sub/*.txt' finds the file in both and -g '!sub/*.txt' in neither, in every order of the paths, in the CLI, in a batch and over MCP. A path that is a glob or a single file is covered as well.
- [ ] AC-2: The help and cli-reference.md say the same thing about where a glob starts.

## Removed criteria

## Notes

## History

- E4KHDZSR4041 2026-12-26T14:00:32Z claude: Created
