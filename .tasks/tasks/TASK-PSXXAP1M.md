---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-PSXXAP1M
story: STORY-DJEMH89J
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-MY4Y1HVM]
tags: []
waiting_on: null
commits: []
revision: "DYHXYDXJTPWW"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:5bc636f1b769aaf0979ab107b1e5adcf01f901a29dd511231c277f702d9d41fd"
---

# Match --ast patterns with ast-grep-core

## Description

<!-- task:description:start -->
The current matcher replaces whole JavaScript and Python files, drops pub, async and return types in Rust, and ignores operators. A prototype with ast-grep-core 0.51.4 in Cst mode fixed all three. It needs tree-sitter 0.27 and Rust 1.90. The session logs show no recast_structural calls, so this comes last.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: foo($A) changes only one-argument calls and never the rest of the file, $A + $B does not match a - b, and a function pattern without pub, async or a return type does not match a function that has them. Each is tested in every bundled language it applies to.
- [ ] AC-2: A pattern nested 8000 levels deep is refused and does not end the process.
- [ ] AC-3: --search and --include-leading-attrs work with --ast patterns, and the old matcher is gone.
- [ ] AC-4: The template change, where $$$ARGS leaves out the brackets, is in the changelog and the docs.

## Removed criteria

## Notes

## History

- DYHXYDXJTPWW 2026-12-26T11:08:12Z claude: Created
