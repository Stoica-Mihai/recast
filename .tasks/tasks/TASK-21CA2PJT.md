---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-21CA2PJT
story: STORY-ATQG10EF
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "2HMCJJCM555M"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:33fb158ffc09da9fef90608960dcece7ce4ede4540c394ca54b8c8013734c3f6"
---

# Close the small gaps in the commit phase

## Description

<!-- task:description:start -->
Found by reading commit.rs, not by running it. A file changed after planning is overwritten, a failed rollback is reported as an ordinary failure, a temp file stays after a failed write, and a private file's new content is readable by others until its mode is set.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A file that changed between planning and its rename stops the apply, which rolls back.
- [ ] AC-2: A rollback that fails names every file it could not restore.
- [ ] AC-3: A failed write or sync leaves no temp file, and a temp file is never more readable than its original.

## Removed criteria

## Notes

## History

- 2HMCJJCM555M 2026-12-26T11:08:12Z claude: Created
