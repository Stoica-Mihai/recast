---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-ZEQ4MQY3
story: STORY-B31KS26R
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: [TASK-JHXQQFS3, TASK-1JWN9DH6, TASK-4YG7KP4Q]
tags: []
waiting_on: null
commits: []
revision: "XCFQVEVMXXVR"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:27:20Z"
fingerprint: "sha256:498ec142ac8be780091c2565f81467ba02022dad74cc9d9345996bc2f5b3c7d1"
---

# Make the built-in examples work and keep them working

## Description

<!-- task:description:start -->
Three examples in the MCP tool descriptions fail as written, the note about newlines in JSON is wrong, and several pages describe behaviour the code does not have.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Every example in an MCP tool description is run by a test against a fixture and gives the result its text promises.
- [ ] AC-2: Corrected: the newline note, sequential scripts (script-mode.md), --max-bytes skipping files (regex-mode.md), the cleanup order (safety.md), the error and report types missing from json-schema.md and PLAN.md, recast_batch missing from the MCP README, the test count and property-test claim (README.md), --allow-idempotent (PLAN.md), and the languages in the --lang help.
- [ ] AC-3: json-schema.md shows the fields in the order the program prints them. Today it puts digest before files_scanned, and the program prints it after total_matches.

## Removed criteria

## Notes

## History

- XCFQVEVMXXVR 2026-12-26T11:27:20Z claude: Added AC-3
- 9EPA04VFS4GV 2026-12-26T11:08:12Z claude: Created
