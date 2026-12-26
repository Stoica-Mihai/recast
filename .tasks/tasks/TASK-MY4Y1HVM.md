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
revision: "8DWCPW8Y37VE"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:ee1b60c03e3e96901be33e527816a0a02fa3d11cfd7fc7ece93c8bc61f9dd9fc"
---

# Check growth and file type in structural mode

## Description

<!-- task:description:start -->
A structural rewrite that grows on every run is accepted, although the safety page promises the check. --lang rust also rewrites .txt and .go files.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A structural rewrite that would change its own output is refused, and --allow-non-convergent allows it, through the CLI and MCP.
- [ ] AC-2: --lang rust rewrites only Rust files by default. An option includes other files.

## Removed criteria

## Notes

## History

- 8DWCPW8Y37VE 2026-12-26T11:08:12Z claude: Created
