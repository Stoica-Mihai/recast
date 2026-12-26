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
revision: "P9ZE3KKEW4XH"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T19:51:05Z"
fingerprint: "sha256:95fbe5fe3f4a5391e3aebc2de5f40f67714f4e612b868bd61566d6861db6e456"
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
- 2026-12-26T15:32:12Z claude: The audit job ran again on c0e48eb and failed: it reports RUSTSEC-2026-0462 in rmcp, which deny.toml ignores with a reason, because audit-check does not read deny.toml. For AC-1 the exceptions have to have one home that both checks read, or the job runs cargo deny instead.
- 2026-12-26T15:50:29Z claude: No other automated check reads security advisories: just deny runs cargo deny check bans licenses sources. So the ignore entry in deny.toml is read only when someone runs cargo deny check advisories by hand, and with the audit job red for a known entry, a new advisory goes unnoticed.
- 2026-12-26T19:51:05Z claude: fuzz/Cargo.lock is committed now, refreshed for 0.3.0. The fuzz targets were not run with it.

## History

- P9ZE3KKEW4XH 2026-12-26T19:51:05Z claude: Added note
- 60WJ5RRM5X3J 2026-12-26T15:50:29Z claude: Added note
- AGJ0S5YA3EGE 2026-12-26T15:32:12Z claude: Added note
- 09AG10VCSDSK 2026-12-26T11:30:58Z claude: Added note
- KW4K9TSTYHKJ 2026-12-26T11:18:19Z claude: Added note
- ESTEAC87YXVR 2026-12-26T11:08:12Z claude: Created
