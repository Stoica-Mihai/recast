---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NMTA2RQE
story: STORY-ATQG10EF
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "7MX1VRY1DN0Q"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:9b8914cbcfe0dbe6029a87daa5bef71531abeb801a640c11a51c0fefb48c0452"
---

# Recover the whole apply, not one file at a time

## Description

<!-- task:description:start -->
After a crash between two files, --recover keeps the new first file and the old second file, deletes the first backup and exits 0. The tree is then neither the old nor the new one.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: After a crash at every step between staging and cleanup, --recover ends with every file old or every file new, and says which.
- [ ] AC-2: A backup is never deleted while another file of the same apply is unfinished.
- [ ] AC-3: Leftovers without a journal, from an older version, are reported and their backups are kept.

## Removed criteria

## Notes

## History

- 7MX1VRY1DN0Q 2026-12-26T11:08:12Z claude: Created
