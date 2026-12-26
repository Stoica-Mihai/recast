---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2CA6KX3S
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "NS82MR7RJ9RQ"
created: "2026-12-26T15:37:33Z"
updated: "2026-12-26T15:37:33Z"
fingerprint: "sha256:fa6ee58b58ea915ae114953016d39a7169c36dc56788b4fa42e01f99bba3f207"
---

# Say so when a named file is skipped as binary

## Description

<!-- task:description:start -->
recast Foo Bar notes.txt, where notes.txt holds a NUL byte, says found 0, and with --at-least 0 it says already applied. Neither says that the file was never searched. The owner decided on 2026-12-26 that it is said for a file that is itself a path, and not for files below a folder.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A binary file named as a path is named in the text output of a rewrite and a search, with a match elsewhere, without one, and with --at-least 0. The words already applied are not used when no file was searched.
- [ ] AC-2: A binary file below a named folder is only counted, as today. Over MCP and with --json a named one is told apart from those.

## Removed criteria

## Notes

## History

- NS82MR7RJ9RQ 2026-12-26T15:37:33Z claude: Created
