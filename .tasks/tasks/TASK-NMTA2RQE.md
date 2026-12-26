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
revision: "PB9TD0VZ87RX"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T12:17:52Z"
fingerprint: "sha256:3480507ed81af0e0cb1fd0647b0897ab88100f2e9f8d6a34c2ad1f13515080ca"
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
- [ ] AC-4: recast --recover --json prints one JSON line on stdout for success as well. Today it prints text on stderr and nothing on stdout.

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: Proposed design: write a journal before the first rename that lists every target, temp file and backup. --verify and undo would build on it.

## History

- PB9TD0VZ87RX 2026-12-26T12:17:52Z claude: Added AC-4
- 25BQQ4G3XK2V 2026-12-26T11:18:19Z claude: Added note
- 7MX1VRY1DN0Q 2026-12-26T11:08:12Z claude: Created
