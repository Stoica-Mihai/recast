---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-MY4Y1HVM
story: STORY-DJEMH89J
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "6NN84CR64K5A"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T12:17:53Z"
fingerprint: "sha256:61f5fabf65f2a306a183c5403359919ace44c7160a46b3fe3821305dd399ae20"
---

# Check growth and file type in structural mode

## Description

<!-- task:description:start -->
A structural rewrite that grows on every run is accepted, although the safety page promises the check. --lang rust also rewrites .txt and .go files.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A structural rewrite that would change its own output is refused, and --allow-non-convergent allows it, through the CLI and MCP.
- [ ] AC-2: --lang rust rewrites only Rust files by default. An option includes other files.
- [ ] AC-3: The structural_query message names no flag, and core_messages_never_name_a_front_end_flag fails for it before the fix. Today the message says --ast, so MCP callers see it too.

## Removed criteria

## Notes

## History

- 6NN84CR64K5A 2026-12-26T12:17:53Z claude: Added AC-3
- 8DWCPW8Y37VE 2026-12-26T11:08:12Z claude: Created
