---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-DCHNWC8Q
story: STORY-YMT98SAZ
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "W123WP7Q1YC6"
created: "2026-12-26T20:56:10Z"
updated: "2026-12-26T20:59:50Z"
fingerprint: "sha256:b15c86e997df7663c56f30bf4dafc5004d1b01de3da21bf828668cbd550840b0"
---

# Leave hidden files out with --type

## Description

<!-- task:description:start -->
recast --search foo --type rust . finds .h.rs beside a.rs without --hidden, and so do a rewrite and types over MCP. A hidden folder is not entered. The owner decided on 2026-12-26 that hidden files are left out unless asked for. An include glob that names a hidden file still brings it in, as cli-reference.md says.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: With --type rust and without --hidden, .h.rs is neither found nor rewritten, and a.rs is, through the command and over MCP. With --hidden both are. A hidden file that is itself a path is still taken.
  - Evidence: recast-build 2026-12-26T20:59:27Z
<!-- task:evidence:start -->
Commit 97ff3ac. Seen failing first: a_file_type_leaves_hidden_files_out_unless_they_are_asked_for (command, search and apply) and types_leave_hidden_files_out_unless_they_are_asked_for (stdio, recast_apply). They cover --type rust, --type-not txt, --hidden, a hidden file named as a path, and an include glob that names hidden files. Full check on 97ff3ac: just check exit 0, 585 tests passed and 0 failed with every feature, and the feature sets passed.
<!-- task:evidence:end -->
- [x] AC-2: When nothing matches, the matches in such files are counted in in_hidden_files.
  - Evidence: recast-build 2026-12-26T20:59:27Z
<!-- task:evidence:start -->
Commit 97ff3ac. a_file_type_that_finds_nothing_counts_the_matches_in_hidden_files failed first, because the run found the matches. Now near_misses is in_hidden_files 2 and the remedy is hidden; a hidden file of another type is not counted.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- W123WP7Q1YC6 2026-12-26T20:59:50Z claude: Moved review -> done: Accepted: read the change and tried --type with and without --hidden, a named file and an include glob on a release build
- R9MFGJD5E92Q 2026-12-26T20:59:27Z recast-build: Moved in_progress -> review
- D89QYMAB0AZH 2026-12-26T20:59:27Z recast-build: Checked AC-2
- HKBZQX33CVD1 2026-12-26T20:59:27Z recast-build: Checked AC-1
- 720772JT2HYQ 2026-12-26T20:56:41Z recast-build: Moved todo -> in_progress
- YRZZ767JW4N5 2026-12-26T20:56:10Z claude: Created
