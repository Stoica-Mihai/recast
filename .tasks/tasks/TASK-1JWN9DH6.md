---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-1JWN9DH6
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "3GANC7PYDYX5"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:6d15d73dd5c12414bf00a4d0d20c6a85a3fbfc27cf1c1e257f1da8fb289698dc"
---

# Say why nothing matched

## Description

<!-- task:description:start -->
The only remedy offered for zero matches is at_least, which switches the guard off, and the MCP server tells agents to act on remedies. A match with other capitals or in an ignored file is not mentioned.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: With zero matches, the error says how many there would be ignoring case, without --word, and in ignored or hidden files. Counts of zero are left out.
- [ ] AC-2: at_least is no longer offered as a remedy for zero matches. The documentation still explains --at-least 0 for a deliberate no-op.
- [ ] AC-3: The extra scan runs only when nothing matched.

## Removed criteria

## Notes

## History

- 3GANC7PYDYX5 2026-12-26T11:08:12Z claude: Created
