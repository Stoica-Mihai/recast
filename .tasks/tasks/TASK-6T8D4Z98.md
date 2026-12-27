---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-6T8D4Z98
story: STORY-RPETQ6CQ
sprint: null
status: cancelled
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "Q4ACXERWZAR5"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:24:53Z"
fingerprint: "sha256:8736f3c736e471b52c403909ab6d8e3c2c085bcbbdff7eba001f5d90b1fa8774"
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

- Q4ACXERWZAR5 2026-12-27T09:24:53Z claude: Moved todo -> cancelled: recast is retired, see TASK-5QC3YYDX. The owner cancelled the open tasks on 2026-12-27.
- WT5RBXBRX1XW 2026-12-26T11:18:16Z claude: Created
