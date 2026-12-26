---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-MY4Y1HVM
story: STORY-DJEMH89J
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "EBR5CAA5YHA5"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T20:56:00Z"
fingerprint: "sha256:703dbd8c019300f0cd1f28ad26fff2ceaea6c608c3710d76e3fd327ed9fd86bc"
---

# Check growth and file type in structural mode

## Description

<!-- task:description:start -->
A structural rewrite that grows on every run is accepted, although the safety page promises the check. --lang rust also rewrites .txt and .go files.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A structural rewrite that would change its own output is refused, and --allow-non-convergent allows it, through the CLI and MCP.
  - Evidence: recast-build 2026-12-26T20:55:29Z
<!-- task:evidence:start -->
Commit 66e25d3. Seen failing first: a_structural_rewrite_that_grows_is_refused_unless_it_is_allowed (CLI) and a_structural_call_refuses_growth_and_takes_the_files_of_its_language (stdio). The rewrite is applied to its own result and refused with non_convergent_replacement when that changes it again. A result that still matches and stays the same passes, which the CLI test covers. --stdin is not checked, as documented. Full check on b604108: just check exit 0 in 2m22s, 582 tests passed and 0 failed with every feature, and the feature sets passed.
<!-- task:evidence:end -->
- [x] AC-2: --lang rust rewrites only Rust files by default. An option includes other files.
  - Evidence: recast-build 2026-12-26T20:55:29Z
<!-- task:evidence:start -->
Commit 66e25d3. Seen failing first: a_structural_run_takes_only_the_files_of_its_language, for a rewrite and a search, with no filter, --type txt, --type txt --type rust, --glob '*.txt', a named file and a glob as the path; and a_structural_run_without_a_file_of_its_language_says_that_others_were_left_out. Hidden files stay out: a_structural_run_counts_matches_in_the_files_it_left_out failed while the limit was a type of the ignore crate, which brings them in. 162 added lines of code without tests, comments and blank lines.
<!-- task:evidence:end -->
- [x] AC-3: The structural_query message names no flag, and core_messages_never_name_a_front_end_flag fails for it before the fix. Today the message says --ast, so MCP callers see it too.
  - Evidence: recast-build 2026-12-26T20:55:30Z
<!-- task:evidence:start -->
Commit 66e25d3. core_messages_never_name_a_front_end_flag now takes the real error of compile_friendly_query. It failed on "--ast" before the fix and passes now.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- EBR5CAA5YHA5 2026-12-26T20:56:00Z claude: Moved review -> done: Accepted: read the whole change, tried structural mode and the MCP errors on a release build, and the recorded full check passed on the last code commit
- QCYYWFGB2QA0 2026-12-26T20:55:30Z recast-build: Moved in_progress -> review
- RE6QMEZPGXTG 2026-12-26T20:55:30Z recast-build: Checked AC-3
- YSF857X8A3HE 2026-12-26T20:55:29Z recast-build: Checked AC-2
- CGC541FXQAGW 2026-12-26T20:55:29Z recast-build: Checked AC-1
- FE3W5MYG9RJP 2026-12-26T20:39:40Z recast-build: Moved todo -> in_progress
- 6NN84CR64K5A 2026-12-26T12:17:53Z claude: Added AC-3
- 8DWCPW8Y37VE 2026-12-26T11:08:12Z claude: Created
