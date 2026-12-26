---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-6T8D4Z98
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "WT5RBXBRX1XW"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:6d5ed6077c1d602cf293b3f68d76f8d2ddf7ddb9923474c9cc0e76af0a12017f"
---

# Limit a rename to code, comments or strings

## Description

<!-- task:description:start -->
--rename UserAccount=Member also changes comments and strings, with no way to turn that off.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A filter limits matches to code, to comments or to strings, using the bundled grammars. A name inside an interpolated string expression counts as code.
- [ ] AC-2: With the filter on, a file in a language without a grammar is reported as skipped and not rewritten.

## Removed criteria

## Notes

## History

- WT5RBXBRX1XW 2026-12-26T11:18:16Z claude: Created
