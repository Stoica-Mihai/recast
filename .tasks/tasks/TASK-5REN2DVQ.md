---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5REN2DVQ
story: STORY-TRZS02RT
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "KCBVA49982CT"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:09:11Z"
fingerprint: "sha256:f58ac49c0c6e7f7d31eab6bbb496751e7be7fe53319ad934ab22a29faed9e405"
---

# Give the full check one command with a time limit

## Description

<!-- task:description:start -->
The full check is five separate cargo commands, none has a time limit, and the toolchain is not pinned. CI spells the same commands out a second time.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: just check runs formatting, clippy, every test, the docs and cargo deny, and stops itself at a time limit. just test-only FILTER does the same for some of the tests. A planted hanging test is stopped.
- [ ] AC-2: CI runs the same recipes, and rust-toolchain.toml pins the toolchain for both.

## Removed criteria

## Notes

## History

- KCBVA49982CT 2026-12-26T11:09:11Z claude: Created
