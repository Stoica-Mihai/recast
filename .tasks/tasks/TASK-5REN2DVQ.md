---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5REN2DVQ
story: STORY-TRZS02RT
sprint: null
status: in_progress
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "5RP084S7CFRZ"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:28:03Z"
fingerprint: "sha256:f462396b780af603705c37d506aa74e028a13fb5c06b779d74cc222fb413c3d6"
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

- 5RP084S7CFRZ 2026-12-26T11:28:03Z recast-build: Moved todo -> in_progress
- FH6BS997HCPF 2026-12-26T11:28:03Z recast-build: Assigned to recast-build
- KCBVA49982CT 2026-12-26T11:09:11Z claude: Created
