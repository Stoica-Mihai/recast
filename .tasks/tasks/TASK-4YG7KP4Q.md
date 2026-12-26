---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-4YG7KP4Q
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "FC5HW4MD4E5K"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:ac87e8485f3ce9e06c64dfca6eb12f428e8c25bc3fe9b3c1f565ea352ec0d2e6"
---

# Report skipped files instead of hiding them or stopping

## Description

<!-- task:description:start -->
Files that are not UTF-8 are skipped in silence, so a rename can look complete when it is not. One binary over 10 MiB, one unreadable folder, or more than 1000 scanned files stops the whole run.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Latin-1, UTF-16, oversized and unreadable entries are listed as skipped, each with a reason, in text and JSON. The rest of the run goes on.
- [ ] AC-2: A strict option stops on a skipped file, as today.
- [ ] AC-3: --max-files limits the files that would change. Scanning 1001 files with one match works.

## Removed criteria

## Notes

## History

- FC5HW4MD4E5K 2026-12-26T11:08:12Z claude: Created
