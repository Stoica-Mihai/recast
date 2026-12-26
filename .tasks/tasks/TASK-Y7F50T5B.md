---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-Y7F50T5B
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "WJ9CQT8X0BAW"
created: "2026-12-26T14:00:32Z"
updated: "2026-12-26T14:00:32Z"
fingerprint: "sha256:6a5de9db36b8a8937f26963c9531007bfd6c48622a7782dd4aadd00ceae9b05b"
---

# Leave out files that hold NUL bytes

## Description

<!-- task:description:start -->
A tar of plain text files is valid UTF-8 with NUL bytes in it, so it counts as text. Observed on 2026-12-26: --apply Foo Barbar over a folder with such a tar changed the archive, and tar then failed on it and lost the second file. Open question to the owner: skip every file with a NUL byte as binary, or only known archive formats? Do not start before the answer is recorded here.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: An apply over a folder with an uncompressed tar of text files leaves the archive byte for byte as it was, and the report counts it as skipped.

## Removed criteria

## Notes

## History

- WJ9CQT8X0BAW 2026-12-26T14:00:32Z claude: Created
