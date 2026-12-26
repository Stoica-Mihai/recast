---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-R4GZGNXV
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: [TASK-75R9AM0A, TASK-NJQSAN2M]
tags: []
waiting_on: null
commits: []
revision: "D7DHY6Z3A0A2"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T18:31:51Z"
fingerprint: "sha256:407669c39ed2bf3e60d94f7e627efed6517af27aba789f431e24fd09de30393f"
---

# Support lookahead and lookbehind

## Description

<!-- task:description:start -->
Patterns such as (?<!Read)Outcome are refused today. Use fancy-regex only for a pattern that the regex crate cannot compile because of lookaround, so ordinary patterns keep their speed.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: (?<!Read)Outcome to ReadOutcome is accepted and finds nothing on a second run, also in a text of just over 1 MB. (?<=\s)x(?=\s) rewrites all three in " x x x ".
  - Evidence: recast-build 2026-12-26T18:30:46Z
<!-- task:evidence:start -->
Commit 6c96c93. a_rewrite_with_a_lookbehind_finds_nothing_on_a_second_run_in_a_small_and_a_large_file: one match, then exit 2 with 'found 0, required at least 1', alone and after 1,050,000 bytes of text. matches_that_share_what_is_between_them_are_all_rewritten: ' x x x ' becomes ' y y y '. Both failed with invalid_regex before the change.
<!-- task:evidence:end -->
- [x] AC-2: Rewrite, --search, --stdin, --script and the MCP tools all accept lookaround.
  - Evidence: recast-build 2026-12-26T18:30:46Z
<!-- task:evidence:start -->
Commit 6c96c93. a_search_a_script_and_text_from_stdin_take_lookaround_too (--search, --stdin, --script, also with --word and --ignore-case and with named groups) and lookaround_works_in_a_preview_an_apply_and_a_search_over_the_wire (recast_preview, recast_search, recast_apply through the real server). The first failed with invalid_regex before the change; the MCP test was written after the engine and was not seen failing.
<!-- task:evidence:end -->
- [x] AC-3: A pattern that reaches the step limit or the stack limit of the library fails with one error of its own and writes nothing. It never counts as zero matches.
  - Evidence: recast-build 2026-12-26T18:30:46Z
<!-- task:evidence:start -->
Commit 6c96c93. Stack limit: a_file_that_is_too_much_for_the_pattern_ends_the_run_and_nothing_is_written, a file of 1,100,000 letters with --at-least 0 in --apply, --check, --search and --stdin: exit 3, pattern_too_complex, no remedy, the file named, the other file unchanged. Step limit: a_search_that_passes_the_step_limit_is_an_error_and_never_no_match, with a limit of 100. With the error dropped on purpose in the loop that replaces, both failed (the first exited 0).
<!-- task:evidence:end -->
- [x] AC-4: A test shows that a pattern without lookaround still uses the regex crate. The docs no longer promise linear time for every pattern.
  - Evidence: recast-build 2026-12-26T18:30:46Z
<!-- task:evidence:start -->
Commit 6c96c93. only_a_pattern_with_lookaround_leaves_the_regex_crate failed when every pattern was sent to fancy-regex on purpose. what_else_the_regex_crate_refuses_stays_refused holds the rest. regex-mode.md promises linear time only without lookaround, and says what lookaround costs. just check on 6c96c93: exit 0, 3062 passed, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T18:20:00Z claude: Size agreed before the start: about 180 lines of code, 120 of tests, 368 KB more in each program. fancy-regex 0.22 with a limit of 100,000,000 steps and without its seek shortcut, only for a pattern that the regex crate refuses because of lookaround. No feature flag.

## History

- D7DHY6Z3A0A2 2026-12-26T18:31:51Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence. Tried with the release build of bec01ed: rewrite, second run, search, a named group and a costly pattern, and ordinary patterns took about the same time as before.
- 0853TQC1VF5V 2026-12-26T18:30:46Z recast-build: Moved in_progress -> review
- VFG6N9K7BQKA 2026-12-26T18:30:46Z recast-build: Checked AC-4
- N6Q93T67DNGK 2026-12-26T18:30:46Z recast-build: Checked AC-3
- E5YNMA5Z9P18 2026-12-26T18:30:46Z recast-build: Checked AC-2
- BMBHF4C5J4H4 2026-12-26T18:30:46Z recast-build: Checked AC-1
- 14PD7J3QSEBG 2026-12-26T18:20:12Z recast-build: Moved todo -> in_progress
- 548VQ55SET9M 2026-12-26T18:20:00Z claude: Added note
- 13ZQGX9QT3TF 2026-12-26T18:20:00Z claude: Edited AC-3
- NGXDV5H999YV 2026-12-26T18:20:00Z claude: Edited AC-1
- QYSC1W4AP4PB 2026-12-26T11:08:12Z claude: Created
