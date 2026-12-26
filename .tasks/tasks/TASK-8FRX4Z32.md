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
blocked_by: [TASK-21CA2PJT]
tags: []
waiting_on: null
commits: []
revision: "5AKH3V38S1XQ"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:09:11Z"
fingerprint: "sha256:7f5fd2b16e586a6f7e16d85615cd760e7a7f9f9cf2b3ab73b41f43704123be5d"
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

- 5AKH3V38S1XQ 2026-12-26T11:09:11Z claude: Created
