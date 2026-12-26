---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-WCT6KJ68
story: STORY-TRZS02RT
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-5REN2DVQ]
tags: []
waiting_on: null
commits: []
revision: "A9PW244CK16S"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:09:11Z"
fingerprint: "sha256:30dae587f087e89a6e3b2760bd105e3c772ade75f2f906dc42cef47a9c86f17d"
---

# Keep code to ASCII

## Description

<!-- task:description:start -->
25 Rust files hold other characters, mostly dashes and arrows in comments. Text the program shows and test data may need them.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The full check fails on a character outside ASCII in code and names the file and line. Each exception is listed with its reason.

## Removed criteria

## Notes

## History

- A9PW244CK16S 2026-12-26T11:09:11Z claude: Created
