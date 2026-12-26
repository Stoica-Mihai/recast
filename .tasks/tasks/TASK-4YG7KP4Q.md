---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-4YG7KP4Q
story: STORY-YMT98SAZ
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "BW26RZYXHEDZ"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T14:19:23Z"
fingerprint: "sha256:fbd7ba44413f3f3586e1c49c6be1a7600e8d1e1e8b8b7908e8b482fd643efd10"
---

# Report skipped files instead of hiding them or stopping

## Description

<!-- task:description:start -->
Files that are not UTF-8 are skipped in silence, so a rename can look complete when it is not. One binary over 10 MiB, one unreadable folder, or more than 1000 scanned files stops the whole run.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Latin-1, UTF-16, oversized and unreadable entries are listed as skipped, each with a reason, in text and JSON. The rest of the run goes on.
  - Evidence: recast-build 2026-12-26T13:59:28Z
<!-- task:evidence:start -->
fe77d9c. crates/recast/tests/files.rs: a_skipped_file_is_listed_with_its_reason_and_the_run_goes_on, a_text_run_names_the_skipped_files_on_stderr, many_binaries_do_not_hide_the_one_text_file_that_was_skipped, a_large_file_is_too_large_only_if_it_could_hold_text. Over MCP: every_mcp_tool_that_reads_files_lists_the_skipped_ones_and_can_be_strict in stdio.rs. All pass in just check on d1c81a4.
<!-- task:evidence:end -->
- [x] AC-2: A strict option stops on a skipped file, as today.
  - Evidence: recast-build 2026-12-26T13:59:30Z
<!-- task:evidence:start -->
fe77d9c. files.rs: strict_stops_on_each_sort_of_skipped_file_but_not_on_a_binary, and the same stdio.rs test for the MCP argument strict. A binary file does not stop a strict run.
<!-- task:evidence:end -->
- [x] AC-3: --max-files limits the files that would change. Scanning 1001 files with one match works.
  - Evidence: recast-build 2026-12-26T13:59:31Z
<!-- task:evidence:start -->
fe77d9c. files.rs: max_files_limits_the_files_that_would_change_and_not_the_scan (1001 files, one match), max_scan_limits_the_files_that_are_read.
<!-- task:evidence:end -->
- [x] AC-4: Tests show that hidden files and files named in .ignore, in .git/info/exclude and in the global gitignore are left out by default, and that --hidden and --no-ignore bring them back. Today, switching any of these four off in build_walker fails no test.
  - Evidence: recast-build 2026-12-26T13:59:31Z
<!-- task:evidence:start -->
fe77d9c. files.rs: hidden_and_ignored_files_are_left_out_until_they_are_asked_for. Mutation testing over the group: every break of a switch in Walk::filtered, which replaces build_walker, was caught.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T13:59:32Z recast-build: Commits 5d1ac67 (test only) and fe77d9c. just check passes on d1c81a4, the last commit of the group: 486 tests. Choices: a text run is silent when only binaries were skipped; an oversized file enters a digest by its size; --max-scan is 100000 by default.
- 2026-12-26T14:19:22Z claude: Reviewed on dca4fec: just check exit 0, 486 tests. 165 mutants in walker, candidate, scan, left_out and lockfile: 117 caught, 37 unviable, 11 missed, all equivalent or older than this work. By hand: Latin-1, UTF-16, an oversized file, a closed folder and a FIFO in one run; --strict stops with exit 3; an approval is refused after the closed folder was opened.

## History

- BW26RZYXHEDZ 2026-12-26T14:19:23Z claude: Moved review -> done: Accepted: every criterion holds, checked by hand and with planted faults
- SH5BHGJP2DY5 2026-12-26T14:19:22Z claude: Added note
- MXA8D2JY0FEX 2026-12-26T13:59:32Z recast-build: Moved in_progress -> review
- 43H3EG8EP996 2026-12-26T13:59:32Z recast-build: Added note
- 36VM4QA5N9M4 2026-12-26T13:59:31Z recast-build: Checked AC-4
- E99S67C7DSD8 2026-12-26T13:59:31Z recast-build: Checked AC-3
- BQT52GXPSRJ0 2026-12-26T13:59:30Z recast-build: Checked AC-2
- 7S9Q8CPZDMBG 2026-12-26T13:59:28Z recast-build: Checked AC-1
- TA6VF85A0HHF 2026-12-26T12:17:55Z recast-build: Moved todo -> in_progress
- CXEFQW939MSD 2026-12-26T12:17:53Z recast-build: Assigned to recast-build
- WY65DSDZJJE4 2026-12-26T11:52:32Z claude: Added AC-4
- FC5HW4MD4E5K 2026-12-26T11:08:12Z claude: Created
