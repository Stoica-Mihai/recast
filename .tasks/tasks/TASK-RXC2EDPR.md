---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-RXC2EDPR
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "SFVB6KQX8KEC"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:69b03682a22de1626816f35d2730f07abdcd1c5510bd7769fdf0080a47ad7e8a"
---

# Print every --json error as JSON on stdout

## Description

<!-- task:description:start -->
A malformed batch file and an apply that fails in a read-only folder print plain text on stderr and nothing on stdout.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Both cases, a missing script file and a malformed --rename print one JSON error line on stdout and exit 3.

## Removed criteria

## Notes

## History

- SFVB6KQX8KEC 2026-12-26T11:08:12Z claude: Created
