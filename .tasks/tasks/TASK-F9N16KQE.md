---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-F9N16KQE
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "10XVZ4PWA5QT"
created: "2026-12-26T18:53:49Z"
updated: "2026-12-26T18:53:49Z"
fingerprint: "sha256:4c3f70163ede22e1961dccd24fa3560de29b765e738be27518dbcad866a893a7"
---

# Refuse an MCP call with a missing or misspelled argument

## Description

<!-- task:description:start -->
recast_apply without replacement deletes every match and reports success, and so does one with the name misspelled, such as replcement. An argument that no tool has is ignored without a word. Run with the release build of 9a05ddc and one from before it.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: recast_preview and recast_apply without replacement and without a script are refused, and nothing is written. An empty replacement that is given still deletes.
- [ ] AC-2: An argument that the tool does not have is refused and named, in every tool and inside a rule of a batch. A misspelled replacement and a misspelled paths are tried.
- [ ] AC-3: These errors, and those for arguments that exclude each other, have the kind invalid_arguments and remedies like every other.

## Removed criteria

## Notes

## History

- 10XVZ4PWA5QT 2026-12-26T18:53:49Z claude: Created
