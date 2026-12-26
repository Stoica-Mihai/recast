---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-Q0BQKDY1
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "WT78B9C4H2WT"
created: "2026-12-26T14:00:32Z"
updated: "2026-12-26T15:23:28Z"
fingerprint: "sha256:a1a3369e1619a0997c8857182b0144e1a6614d939255344eb9e4e49acefbb975"
---

# Apply --glob to every path, not only the first

## Description

<!-- task:description:start -->
A glob that holds a slash is matched from the first path only. With a/sub/f.txt and b/sub/f.txt, -g '!sub/*.txt' over the paths a b leaves out only the first, so an apply changes a file that was excluded. An include glob misses the second without a word. cli-reference.md says a glob is relative to each path argument, and that is what is meant.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Over the paths a b, -g 'sub/*.txt' finds the file in both and -g '!sub/*.txt' in neither, in every order of the paths, in the CLI, in a batch and over MCP. A path that is a glob or a single file is covered as well.
  - Evidence: recast-build 2026-12-26T15:20:36Z
<!-- task:evidence:start -->
Commit a35df51. crates/recast/tests/glob_filter.rs: a_glob_starts_at_every_path_in_any_order (both orders, a leading slash, include and exclude together), a_file_among_the_paths_does_not_move_the_start_of_a_glob (a single file), a_glob_filter_starts_in_front_of_a_glob_path (a glob), a_file_is_left_out_only_if_every_path_to_it_leaves_it_out (a and a/sub), an_excluded_file_is_not_written_below_any_path (an apply, a rename, a batch rule with two paths), a_glob_starts_at_every_path_for_near_misses_too. 5 of the 6 were seen failing before the fix. Over MCP: every_mcp_tool_that_reads_files_starts_a_glob_at_each_path in stdio.rs, for each tool that rewrites and for recast_search, in both orders. just check on d33b4c6: exit 0, 534 tests passed, none failed.
<!-- task:evidence:end -->
- [x] AC-2: The help and cli-reference.md say the same thing about where a glob starts.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit a35df51. The help of --glob and the table in cli-reference.md both say: matched relative to each path argument, not to the working directory. The globs argument over MCP says: relative to each of paths. Read, not tested, because documents have no tests here.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- WT78B9C4H2WT 2026-12-26T15:23:28Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, no fault found that needs a change first
- QWP5H8E646JQ 2026-12-26T15:20:37Z recast-build: Moved in_progress -> review
- M4TFCW0G276B 2026-12-26T15:20:37Z recast-build: Checked AC-2
- 7GMVA6Y5BHKQ 2026-12-26T15:20:36Z recast-build: Checked AC-1
- 7M4ASJ53M331 2026-12-26T14:02:44Z recast-build: Moved todo -> in_progress
- E4KHDZSR4041 2026-12-26T14:00:32Z claude: Created
