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
revision: "09AG10VCSDSK"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:30:58Z"
fingerprint: "sha256:179f9f153b16e4c655404d23fe9bc26a0dd0dfe99e7b79cf4d08a96c2c0223a3"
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

- 2026-12-26T11:18:19Z claude: Last fuzz run: out of memory after five million inputs, with one call site holding 96 percent of live memory over 8.8 million allocations. It looks like a leak; the cause was not isolated. fuzz/Cargo.lock exists untracked and belongs with this task.
- 2026-12-26T11:30:58Z claude: cargo install --locked warns that pin-project-lite 0.2.17 in Cargo.lock is yanked. Update it with this task.

## History

- 09AG10VCSDSK 2026-12-26T11:30:58Z claude: Added note
- KW4K9TSTYHKJ 2026-12-26T11:18:19Z claude: Added note
- ESTEAC87YXVR 2026-12-26T11:08:12Z claude: Created
