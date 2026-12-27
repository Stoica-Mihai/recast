---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-BX9WH1RS
story: STORY-RPETQ6CQ
sprint: null
status: cancelled
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "SXJGAG37094D"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:24:51Z"
fingerprint: "sha256:5d37b465ae96d7cac25a239c6d43503723e359aa23a19d56b24841154c3a7050"
---

# Rename the other spellings and the file name

## Description

<!-- task:description:start -->
Renaming UserAccount leaves user_account, UserAccountId and the file user_account.rs as they are. The owner decided on 2026-12-26: a longer name such as UserAccountId is never renamed along. The report lists the longer names it saw, so that the caller can add them.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: An option renames the snake, camel, pascal and upper case spellings in one pass. Two names that would end up the same are refused.
- [ ] AC-2: An option renames matching files under the same rollback. A target that already exists is refused, also when it differs only in case.
- [ ] AC-3: Renaming UserAccount never changes UserAccountId or user_account_id, also with the other spellings on. The report lists such longer names, with a limit on how many.

## Removed criteria

## Notes

## History

- SXJGAG37094D 2026-12-27T09:24:51Z claude: Moved todo -> cancelled: recast is retired, see TASK-5QC3YYDX. The owner cancelled the open tasks on 2026-12-27.
- ZC7GZECM642M 2026-12-26T20:14:42Z claude: Added AC-3
- 9Z5D1Z1TWKSC 2026-12-26T20:14:40Z claude: Edited description
- J83537NCFXJB 2026-12-26T18:01:37Z claude: Edited blockers
- 3DPH592ZN0B1 2026-12-26T11:18:16Z claude: Created
