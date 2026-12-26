---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-Y7F50T5B
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "TA716PKWBX2T"
created: "2026-12-26T14:00:32Z"
updated: "2026-12-26T15:35:05Z"
fingerprint: "sha256:e80c38dceca9507690af84057f8ee86f4ab3ecac851a5104ed605b3591792cd7"
---

# Leave out files that hold NUL bytes

## Description

<!-- task:description:start -->
A tar of plain text files is valid UTF-8 with NUL bytes in it, so it counts as text. Observed on 2026-12-26: --apply Foo Barbar over a folder with such a tar changed the archive, and tar then failed on it and lost the second file. The owner decided on 2026-12-26: a file that holds a NUL byte is skipped as binary, in every mode. It is counted and not listed, as other binary files are.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: An apply over a folder with an uncompressed tar of text files leaves the archive byte for byte as it was, and the report counts it as skipped.
  - Evidence: recast-build 2026-12-26T15:33:14Z
<!-- task:evidence:start -->
Commit 220f305. an_archive_of_text_files_is_left_as_it_is in crates/recast/tests/files.rs makes an archive with tar, applies a pattern, --rename, --script, --batch and --lang over its folder, and compares the archive byte for byte after each. skipped.binary is 1 and the list is empty. tar -tf then still lists both files. Seen failing before the change: 3 files written instead of 2. just check on 3e5f960: exit 0, 538 tests passed.
<!-- task:evidence:end -->
- [x] AC-2: A NUL byte anywhere makes a file binary: as its first byte, as its last, and past the first 8 KiB. The same file without it is rewritten. UTF-16 and UTF-32 text is still reported as another encoding, not as binary.
  - Evidence: recast-build 2026-12-26T15:33:14Z
<!-- task:evidence:start -->
Commit 220f305. no_text_with_a_nul_byte_in_it_passes_for_text: a NUL as the first byte, as the last, inside, at 8 KiB and one byte to either side, and at the end of a text of about 120 KB. a_nul_byte_anywhere_leaves_a_file_out_and_without_it_the_file_is_rewritten does it with the program, beside the same file without the NUL. utf16_and_utf32_are_named_with_their_byte_order: with and without a mark, both byte orders. UTF-32 without a mark passed for UTF-8 text before and is recognized now. All three were seen failing before the change.
<!-- task:evidence:end -->
- [x] AC-3: The changelog marks the change as breaking, and cli-reference.md says that a text file with a NUL byte in it is skipped too.
  - Evidence: recast-build 2026-12-26T15:33:15Z
<!-- task:evidence:start -->
Commit 220f305. CHANGELOG.md has it under Changed as Breaking. cli-reference.md, Skipped files, says that a text file with a NUL byte in it is skipped too. By reading, documents have no tests here.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T15:33:15Z recast-build: Mutation testing over encoding.rs, on the code of 220f305: 59 mutants, 52 caught, 3 missed, 4 did not build. The missed ones change the size of the sample (2) and count U+0080 as ASCII (1). --stdin still rewrites text with NUL bytes: text_from_stdin_may_hold_nul_bytes.

## History

- TA716PKWBX2T 2026-12-26T15:35:05Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence. Tried beyond it with the release build of 3e5f960: recast_search, recast_apply and recast_rename over MCP leave two tar files as they were and count both as binary.
- 61H1Q9PE4GKF 2026-12-26T15:33:15Z recast-build: Moved in_progress -> review
- T8GVT8Y0CE7N 2026-12-26T15:33:15Z recast-build: Added note
- WVVP90PB88AH 2026-12-26T15:33:15Z recast-build: Checked AC-3
- VA9NH9TXMQHG 2026-12-26T15:33:14Z recast-build: Checked AC-2
- FG780PSZN1JS 2026-12-26T15:33:14Z recast-build: Checked AC-1
- Q9DHXCRNXT2A 2026-12-26T15:20:57Z recast-build: Moved todo -> in_progress
- 50D5B18B9XF8 2026-12-26T14:26:35Z claude: Added AC-3
- AVT507NA06XY 2026-12-26T14:26:35Z claude: Added AC-2
- JMA05PBZJ6E2 2026-12-26T14:26:35Z claude: Edited description
- WJ9CQT8X0BAW 2026-12-26T14:00:32Z claude: Created
