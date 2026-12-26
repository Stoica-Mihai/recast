---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-FFGDTF5W
story: STORY-TRZS02RT
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "GKMGK9AXT6BH"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:09:11Z"
fingerprint: "sha256:41a71bbe46a5275bc132446877c40143cbf1f1bdcdf7435c483994f257542d1b"
---

# Silence lints with expect and a reason

## Description

<!-- task:description:start -->
24 allow attributes silence lints, most of them for unwrap in tests.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: No allow attribute is left. Each expect gives its reason, or the lint setting for tests makes it unnecessary. A lint refuses a new allow.

## Removed criteria

## Notes

## History

- GKMGK9AXT6BH 2026-12-26T11:09:11Z claude: Created
