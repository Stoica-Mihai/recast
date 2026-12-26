---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-1JWN9DH6
story: STORY-YMT98SAZ
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "1VZA4SXRGQPB"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T14:19:23Z"
fingerprint: "sha256:ddc94b23e6ff4329ec59366983e2689adbc7884037321dc465a7e4e105ea4b4b"
---

# Say why nothing matched

## Description

<!-- task:description:start -->
The only remedy offered for zero matches is at_least, which switches the guard off, and the MCP server tells agents to act on remedies. A match with other capitals or in an ignored file is not mentioned.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: With zero matches, the error says how many there would be ignoring case, without --word, and in ignored or hidden files. Counts of zero are left out.
  - Evidence: recast-build 2026-12-26T13:59:35Z
<!-- task:evidence:start -->
3012a24. crates/recast/tests/near_misses.rs: every_near_miss_is_counted_and_offered, a_near_miss_of_zero_is_left_out, what_is_already_switched_on_is_not_offered, a_rename_and_a_batch_count_what_they_have_no_option_for, the_search_of_a_large_ignored_folder_stops_and_says_so. Over MCP: every_mcp_tool_that_reads_files_says_why_nothing_matched. d1c81a4 fixes a search that was cut short and counted as complete: a_folder_that_is_not_read_to_its_end_is_an_incomplete_search, seen failing before the fix.
<!-- task:evidence:end -->
- [x] AC-2: at_least is no longer offered as a remedy for zero matches. The documentation still explains --at-least 0 for a deliberate no-op.
  - Evidence: recast-build 2026-12-26T13:59:36Z
<!-- task:evidence:start -->
3012a24. error_tests.rs: a_run_without_matches_offers_what_would_find_some_and_never_to_accept_zero, guard_violations_point_at_their_own_bound. --at-least 0 is explained in cli-reference.md (When nothing matches) and safety.md.
<!-- task:evidence:end -->
- [x] AC-3: The extra scan runs only when nothing matched.
  - Evidence: recast-build 2026-12-26T13:59:37Z
<!-- task:evidence:start -->
3012a24. error_tests.rs: only_a_run_without_matches_searches_for_near_misses, whose search panics if it is called for a run that found something. near_misses.rs: a_run_that_may_match_nothing_is_not_explained.
<!-- task:evidence:end -->
- [x] AC-4: A pattern such as end$ that finds nothing only because the lines end in CR LF gets an error that says so.
  - Evidence: recast-build 2026-12-26T13:59:38Z
<!-- task:evidence:start -->
3012a24. near_misses.rs: a_pattern_that_only_misses_the_line_ends_is_told_so, which also runs the advised pattern and finds both matches.
<!-- task:evidence:end -->
- [x] AC-5: The owner decided on 2026-12-26: no walk enters .git, .hg, .jj or .svn, also with --hidden and --no-ignore, unless a path in one is named directly. There is no option to turn this off. On a branch named Foo, --hidden --apply Foo Bar . leaves .git byte for byte as it was.
  - Evidence: recast-build 2026-12-26T13:59:38Z
<!-- task:evidence:start -->
6952b5a. files.rs: no_walk_enters_the_data_of_version_control, a_path_inside_the_data_of_version_control_can_be_named, a_recovery_leaves_the_data_of_version_control_alone_unless_it_is_named. By hand on a branch named Foo with a linked worktree: the program from before changed .git and broke the worktree, the new one left .git byte for byte the same.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T13:59:38Z recast-build: Commits 6952b5a, 3012a24, b18ec4f (agent wording, asked for in review) and d1c81a4. Cost with 2000 searched and 60000 ignored files, median of 25: a run without matches 12.5 ms before, 48.9 ms now; with --at-least 0 12.0 ms. With --no-ignore 210 ms before, 333 ms now. The search of hidden and ignored files stops at 10000 entries or 64 MiB. The second read of the files in scope has no limit of its own beyond --max-scan and --max-bytes.
- 2026-12-26T14:19:22Z claude: Reviewed on dca4fec: just check exit 0, 486 tests. 165 mutants in walker, candidate, scan, left_out and lockfile: 117 caught, 37 unviable, 11 missed, all equivalent or older than this work. By hand: on a branch named Foo with a linked worktree, --hidden --no-ignore --apply Foo Bar . left .git byte for byte as it was, where 4bc8667 changed it; the same over MCP. CR LF is named as the reason for end$.

## History

- 1VZA4SXRGQPB 2026-12-26T14:19:23Z claude: Moved review -> done: Accepted: every criterion holds, checked by hand and with planted faults
- X3MDNRTNZK7H 2026-12-26T14:19:22Z claude: Added note
- TFA3RAZ7W9TT 2026-12-26T13:59:38Z recast-build: Moved in_progress -> review
- ZPCY64639KRJ 2026-12-26T13:59:38Z recast-build: Added note
- S1B6K6V5N413 2026-12-26T13:59:38Z recast-build: Checked AC-5
- 4X9R7VYEXGSD 2026-12-26T13:59:38Z recast-build: Checked AC-4
- BCX7XZY5543R 2026-12-26T13:59:37Z recast-build: Checked AC-3
- 67ABVETAX030 2026-12-26T13:59:36Z recast-build: Checked AC-2
- 4TMXK12QTJ6C 2026-12-26T13:59:35Z recast-build: Checked AC-1
- 4BFG2R2J2RT4 2026-12-26T12:39:04Z recast-build: Moved todo -> in_progress
- R5HB5JV7M99W 2026-12-26T12:23:00Z claude: Added AC-5
- X39QX174R0RD 2026-12-26T12:17:54Z recast-build: Assigned to recast-build
- 7TXCD2HMRVN3 2026-12-26T11:18:19Z claude: Added AC-4
- 3GANC7PYDYX5 2026-12-26T11:08:12Z claude: Created
