---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-63ZTNK4K
story: STORY-V9G6WWPB
sprint: null
status: review
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "2GB8BF8YV81X"
created: "2026-12-26T18:53:49Z"
updated: "2026-12-26T19:26:39Z"
fingerprint: "sha256:86e576cf91cfd45f805ab25ede11dcab46fa1e557d8e3000cecd7ce88db94160"
---

# Name the rule or the name that matched nothing

## Description

<!-- task:description:start -->
A batch whose second rule has a typo exits 0 when the first one matches, and so does a rename of several names. Only the total is checked. A batch rule names its folders and has to match there. A rename map can be wide on purpose, so it gets a note.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A batch rule that matches nothing ends the run before any write, and the error names the rule. at_least 0 allows it.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
6234b81. a_batch_rule_that_matches_nothing_is_named_and_nothing_is_written (command line) and a_rule_or_a_name_that_matched_nothing_is_named_over_the_wire (MCP), both seen failing first: the run succeeded where a refusal was expected. at_least 0 is tried in the first one. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-2: A rename that applied says which of its names matched nothing, in the text output, with --json and over MCP.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
6234b81. a_rename_says_which_of_its_names_matched_nothing covers the text output and unmatched_names in --json, a_rule_or_a_name_that_matched_nothing_is_named_over_the_wire covers MCP. Both seen failing first. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-3: A --batch file with a key that a rule does not have is refused, and the error names the key and the rule.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
6234b81. a_key_that_a_batch_rule_does_not_have_is_named_with_its_rule, seen failing first: the file was accepted. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 2GB8BF8YV81X 2026-12-26T19:26:39Z recast-build: Moved in_progress -> review
- C894J1NK34JD 2026-12-26T19:26:39Z recast-build: Checked AC-3
- ZZ01KHCGPD5E 2026-12-26T19:26:39Z recast-build: Checked AC-2
- VMT61NHK66T6 2026-12-26T19:26:39Z recast-build: Checked AC-1
- 70Q00RCPCP3Z 2026-12-26T19:10:22Z recast-build: Moved todo -> in_progress
- E8M3FC2B9EW2 2026-12-26T19:08:01Z claude: Added AC-3
- GPGB6YMRDS7J 2026-12-26T18:53:49Z claude: Created
