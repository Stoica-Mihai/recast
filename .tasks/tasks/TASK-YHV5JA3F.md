---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-YHV5JA3F
story: STORY-B31KS26R
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "ESTEAC87YXVR"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:0b3d0a61898714f0cbe7d58a708abc8c8fd11ee7a5fac4b6a8e619df35cde198"
---

# Make the audit and fuzz jobs worth reading

## Description

<!-- task:description:start -->
The audit job fails because it may not open an issue, so one unmaintained dependency turns it red. The last fuzz run ran out of memory in compile_friendly_query. GitHub has disabled both schedules.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The audit job fails for a vulnerability and passes with a visible warning for an unmaintained dependency.
- [ ] AC-2: The cause of the memory growth is found and stated, and a five minute fuzz run stays within the limit.
- [ ] AC-3: The rmcp advisory RUSTSEC-2026-0462 is resolved by an upgrade, or recorded as not applying with the reason.

## Removed criteria

## Notes

## History

- ESTEAC87YXVR 2026-12-26T11:08:12Z claude: Created
