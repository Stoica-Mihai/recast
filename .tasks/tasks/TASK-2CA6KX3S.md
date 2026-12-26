---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2CA6KX3S
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "MW83HQGJBTA8"
created: "2026-12-26T15:37:33Z"
updated: "2026-12-26T18:13:50Z"
fingerprint: "sha256:08768a73dc06bedcae43d15cb45f4832e7037b21b3d5de3e6ea0d869deaa1307"
---

# Say so when a named file is skipped as binary

## Description

<!-- task:description:start -->
recast Foo Bar notes.txt, where notes.txt holds a NUL byte, says found 0, and with --at-least 0 it says already applied. Neither says that the file was never searched. The owner decided on 2026-12-26 that it is said for a file that is itself a path, and not for files below a folder.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A binary file named as a path is named in the text output of a rewrite and a search, with a match elsewhere, without one, and with --at-least 0. The words already applied are not used when no file was searched.
  - Evidence: recast-build 2026-12-26T18:12:52Z
<!-- task:evidence:start -->
Commit bd7390e. a_binary_file_that_is_itself_a_path_is_named_in_the_text, seen failing before the change: a preview, an apply and a search, each with a match elsewhere, without one, with --at-least 0, and with --at-least 0 beside a file that was searched. Only the last says already applied; without a searched file it is: no file was searched, so nothing changes. Also tried with the built program. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->
- [x] AC-2: A binary file below a named folder is only counted, as today. Over MCP and with --json a named one is told apart from those.
  - Evidence: recast-build 2026-12-26T18:12:52Z
<!-- task:evidence:start -->
Commit bd7390e. a_binary_file_that_is_itself_a_path_is_told_apart_in_the_json: listed in skipped.files with the reason binary when named, also when a folder in the same run holds it and after 51 other skipped files; below a folder only counted. Over MCP: every_mcp_tool_that_reads_files_lists_the_skipped_ones_and_can_be_strict. Both seen failing before the change. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- MW83HQGJBTA8 2026-12-26T18:13:50Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, and the release build was tried once on each.
- AZTTGQQ5DEQR 2026-12-26T18:12:52Z recast-build: Moved in_progress -> review
- YYJCV5TX7TFJ 2026-12-26T18:12:52Z recast-build: Checked AC-2
- BDQ8ZQSJ94NZ 2026-12-26T18:12:52Z recast-build: Checked AC-1
- NQNCVDH5QM32 2026-12-26T18:08:53Z recast-build: Moved todo -> in_progress
- NS82MR7RJ9RQ 2026-12-26T15:37:33Z claude: Created
