---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-BX9WH1RS
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-NMTA2RQE]
tags: []
waiting_on: null
commits: []
revision: "3DPH592ZN0B1"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:5a69500cd43fc01fbaa694b0f526c250e1b6798e558be423b8c6162b8dafa396"
---

# Rename the other spellings and the file name

## Description

<!-- task:description:start -->
Renaming UserAccount leaves user_account, UserAccountId and the file user_account.rs as they are. Whether a longer name such as UserAccountId belongs in this is a question for the owner.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: An option renames the snake, camel, pascal and upper case spellings in one pass. Two names that would end up the same are refused.
- [ ] AC-2: An option renames matching files under the same rollback. A target that already exists is refused, also when it differs only in case.

## Removed criteria

## Notes

## History

- 3DPH592ZN0B1 2026-12-26T11:18:16Z claude: Created
