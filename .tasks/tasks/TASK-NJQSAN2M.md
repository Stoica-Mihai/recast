---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NJQSAN2M
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P0
assignee: null
blocked_by: [TASK-75R9AM0A]
tags: []
waiting_on: null
commits: []
revision: "86WP402EX034"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:04d8377bac1c383a5901df029233dda5758b0c412d2ae934759791611b5f91fd"
---

# Refuse a replacement that names a group the pattern does not have

## Description

<!-- task:description:start -->
The regex crate reads $1_new as a group named 1_new and expands it to nothing, so the matched text is deleted with exit 0. The convergence probe reads the same template another way.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: $1_new, $1mod, $name and $9 are refused before any write when the pattern has no such group. The message names the reference, and for $1_new it suggests ${1}_new.
- [ ] AC-2: Expansion and the convergence probe use one parsed template. ${1}_new, a named group and $$ keep working.
- [ ] AC-3: The refusal has its own error type in JSON and over MCP.

## Removed criteria

## Notes

## History

- 86WP402EX034 2026-12-26T11:08:12Z claude: Created
