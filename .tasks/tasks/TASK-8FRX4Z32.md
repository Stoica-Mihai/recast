---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-8FRX4Z32
story: STORY-TRZS02RT
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "0W08VNCMNXCJ"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T15:23:28Z"
fingerprint: "sha256:82939547d17c46cb611f1cd58accf779fb478daee825a1a1ef87cb3e97687742"
---

# Give every ignored error a reason or handle it

## Description

<!-- task:description:start -->
About twenty places throw an error away with let _ or .ok(), eight of them in commit.rs where a failed rename or sync matters.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Each remaining place says why the error does not matter. The rest report it.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit d9a19a0. The clippy lints let_underscore_must_use and unused_result_ok are on for the workspace and flagged 14 places. Each now reports the error, or has an expect with its reason. The lints fail the check for a new one. AGENTS.md is not changed. just check on d33b4c6: exit 0, 534 tests passed, none failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 0W08VNCMNXCJ 2026-12-26T15:23:28Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, no fault found that needs a change first
- 5Q0J67CAG8AP 2026-12-26T15:20:37Z recast-build: Moved in_progress -> review
- EZSRZKZ5DYAT 2026-12-26T15:20:37Z recast-build: Checked AC-1
- HD8ATC26RQYQ 2026-12-26T14:23:47Z recast-build: Moved todo -> in_progress
- WMT547BEYS6M 2026-12-26T14:00:38Z claude: Edited blockers
- 5AKH3V38S1XQ 2026-12-26T11:09:11Z claude: Created
