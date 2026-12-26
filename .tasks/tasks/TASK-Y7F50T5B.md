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
revision: "50D5B18B9XF8"
created: "2026-12-26T14:00:32Z"
updated: "2026-12-26T14:26:35Z"
fingerprint: "sha256:c508f7b4d3feba84e814e15a9ba472d02bb01c6bc991e66653327cdfba770dec"
---

# Leave out files that hold NUL bytes

## Description

<!-- task:description:start -->
A tar of plain text files is valid UTF-8 with NUL bytes in it, so it counts as text. Observed on 2026-12-26: --apply Foo Barbar over a folder with such a tar changed the archive, and tar then failed on it and lost the second file. The owner decided on 2026-12-26: a file that holds a NUL byte is skipped as binary, in every mode. It is counted and not listed, as other binary files are.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: An apply over a folder with an uncompressed tar of text files leaves the archive byte for byte as it was, and the report counts it as skipped.
- [ ] AC-2: A NUL byte anywhere makes a file binary: as its first byte, as its last, and past the first 8 KiB. The same file without it is rewritten. UTF-16 and UTF-32 text is still reported as another encoding, not as binary.
- [ ] AC-3: The changelog marks the change as breaking, and cli-reference.md says that a text file with a NUL byte in it is skipped too.

## Removed criteria

## Notes

## History

- 50D5B18B9XF8 2026-12-26T14:26:35Z claude: Added AC-3
- AVT507NA06XY 2026-12-26T14:26:35Z claude: Added AC-2
- JMA05PBZJ6E2 2026-12-26T14:26:35Z claude: Edited description
- WJ9CQT8X0BAW 2026-12-26T14:00:32Z claude: Created
