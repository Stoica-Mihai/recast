---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-8FRX4Z32
story: STORY-TRZS02RT
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "WMT547BEYS6M"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T14:00:38Z"
fingerprint: "sha256:d88e82163b3d56be5255dd62963f30285f56007edc92a72ef35c2e212d89b1c4"
---

# Give every ignored error a reason or handle it

## Description

<!-- task:description:start -->
About twenty places throw an error away with let _ or .ok(), eight of them in commit.rs where a failed rename or sync matters.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Each remaining place says why the error does not matter. The rest report it.

## Removed criteria

## Notes

## History

- WMT547BEYS6M 2026-12-26T14:00:38Z claude: Edited blockers
- 5AKH3V38S1XQ 2026-12-26T11:09:11Z claude: Created
