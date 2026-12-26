---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-JHXQQFS3
story: STORY-YMT98SAZ
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "XCJKKS7NQV2P"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T12:21:54Z"
fingerprint: "sha256:fdd3e0f416f94544c3a2e8c98f453e5114dd6417bb9e6502f5d9ff16aaca26a6"
---

# Return the diff from previews and applies

## Description

<!-- task:description:start -->
recast_preview promises unified diffs but returns only paths and match counts, and --json has the same gap. recast_apply returns only a file count. Agents rarely preview, so the apply response matters most.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The preview and apply responses of every MCP rewrite tool, and --json, list each file with its matches and its diff.
  - Evidence: recast-build 2026-12-26T12:17:00Z
<!-- task:evidence:start -->
716118a. a_preview_and_an_apply_list_each_file_with_its_matches_and_its_diff compares the whole list for a plain file, a CR LF file, a file without a final newline and a file without a match, for --json preview and apply. every_mcp_write_mode_answers_with_the_diff_of_each_file does it over stdio for recast_preview with recast_apply, recast_rename, recast_structural and recast_batch. a_run_that_changes_nothing_lists_no_files covers zero changes. a_file_name_that_is_not_utf8_is_reported_after_the_apply covers a name that JSON cannot hold. All failed before the change.
<!-- task:evidence:end -->
- [x] AC-2: Output has a size limit. Past it the response says that it is truncated and still lists every file. A test covers just under the limit and at it.
  - Evidence: recast-build 2026-12-26T12:17:00Z
<!-- task:evidence:start -->
716118a. Limit 32768 bytes of diff for one report. diffs_are_cut_one_byte_past_the_limit_and_every_file_stays_listed runs one byte over, at, and one byte under the total size, and 0. a_diff_is_cut_after_its_last_whole_line covers two-byte characters at every offset and a line longer than the limit. the_default_limit_holds_for_one_large_file_and_for_many_files covers one file whose diff alone is over it, and 300 files. diffs_are_built_only_until_the_limit_is_reached counts the diffs built: at most one past the limit, none for limit 0.
<!-- task:evidence:end -->
- [x] AC-3: The descriptions, both READMEs and the JSON schema page match the response.
  - Evidence: recast-build 2026-12-26T12:17:01Z
<!-- task:evidence:start -->
716118a. The five descriptions of tools that rewrite, README.md, the MCP README, json-schema.md, cli-reference.md and PLAN.md state the fields and the limit. The README example was compared with a real run. The four changed snapshots add diffs_truncated and changes or diff, and rename or move nothing.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: A preview of 1000 changed files was 10 MB of text, so the size limit matters. The diff is computed today and dropped at json.rs:115.
- 2026-12-26T12:17:01Z recast-build: Preview and apply of 1000 files, median of 60 alternating runs on a busy machine, before and after. 2 changed lines in each file: apply 30.6 and 33.2 ms, apply --json 31.2 and 35.8 ms, --json preview 13.1 and 17.2 ms, check 14.3 and 17.6 ms, text preview 11.7 and 15.6 ms. All 200 lines changed: apply 86.2 and 54.9 ms, apply --json 53.4 and 33.4 ms, --json preview 54.4 and 26.4 ms, check 45.6 and 21.4 ms, text preview 50.7 and 66.9 ms. The added time on light runs is memory: the original text is kept, about 8 MiB here. One file with 40000 changed lines: check 10.6 s and 7 ms, apply 11.9 s and 7 ms, apply --json 9.4 and 6.6 s.
- 2026-12-26T12:17:02Z recast-build: `just check` on 3ef762b, the last commit of the group: exit 0, 407 tests passed, 0 failed. Mutation testing of json.rs and failure.rs with all tests: 46 mutants, 34 caught, 12 unviable, 0 missed. Not checked: macOS.
- 2026-12-26T12:21:53Z claude: Reviewed at 3ef762b in a separate checkout. just check exits 0, 407 tests. Mutation run over json.rs and failure.rs repeated: 46 mutants, 34 caught, 12 unviable, 0 missed. By hand: recast_apply over stdio returns each file with its diff, a file without a final newline and a file that ends up empty are right, and the text preview is the same as in the installed build. --json preview of 1000 small files: 13 ms at the median against 9. One file with 20000 changed lines: 1.8 s against 2.6.

## History

- XCJKKS7NQV2P 2026-12-26T12:21:54Z claude: Moved review -> done: Accepted: every criterion holds, checked by hand on the release build
- S1KASPC49J28 2026-12-26T12:21:53Z claude: Added note
- Z5YCJ8N9NYZV 2026-12-26T12:17:03Z recast-build: Moved in_progress -> review
- MZQVQ2D4XWA6 2026-12-26T12:17:02Z recast-build: Added note
- 5JXNJ1GYS3Z3 2026-12-26T12:17:01Z recast-build: Added note
- 7FVT3NFK1MPQ 2026-12-26T12:17:01Z recast-build: Checked AC-3
- DNKVEEFKPHE6 2026-12-26T12:17:00Z recast-build: Checked AC-2
- 8T2XPB0NA3KV 2026-12-26T12:17:00Z recast-build: Checked AC-1
- ZT19038EJ3N5 2026-12-26T11:52:58Z recast-build: Moved todo -> in_progress
- 887JQCWYMV16 2026-12-26T11:52:58Z recast-build: Assigned to recast-build
- N2DV0Y78TKH1 2026-12-26T11:18:19Z claude: Added note
- F1VDYS91V75M 2026-12-26T11:08:12Z claude: Created
