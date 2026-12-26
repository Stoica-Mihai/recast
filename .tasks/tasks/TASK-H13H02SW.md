---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-H13H02SW
story: STORY-B31KS26R
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: [TASK-2ZDA6G5K]
tags: []
waiting_on: null
commits: []
revision: "KXBEQZMJFP6T"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T14:19:23Z"
fingerprint: "sha256:d7b580848f9be9a0ca18560cb09a8760451af7ed64c0482420ec2de4d932852a"
---

# Accept a quoted glob as a path

## Description

<!-- task:description:start -->
The help and the MCP schema say paths or globs, but a quoted src/**/*.rs fails with No such file or directory. An MCP caller has no shell to expand it.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: src/**/*.rs works as a path in the CLI and MCP. A glob that finds no file is an error that names it. A real file whose name holds a bracket still works.
  - Evidence: recast-build 2026-12-26T13:59:38Z
<!-- task:evidence:start -->
7bafb15. crates/recast/tests/path_globs.rs, 13 tests: a_glob_is_a_path_in_every_mode, a_glob_that_finds_no_file_is_an_error_that_names_it, a_real_name_wins_over_the_glob_it_looks_like, what_each_glob_and_path_finds_is_put_together and others. Over MCP: every_mcp_tool_that_reads_files_takes_a_glob_as_a_path. Lock: a_glob_locks_the_checkout_around_the_folder_in_front_of_it.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T13:59:38Z recast-build: Commit 7bafb15. A glob leaves out hidden and ignored files as a folder does. --recover takes no glob. The same 2000 files cost 38.9 ms through a glob and 36.5 ms through their folder, median of 15.
- 2026-12-26T14:19:22Z claude: Reviewed on dca4fec: just check exit 0, 486 tests. 165 mutants in walker, candidate, scan, left_out and lockfile: 117 caught, 37 unviable, 11 missed, all equivalent or older than this work. By hand: **, braces, spaces, a real [id] folder, absolute paths and ../ paths, --rename, --search, and recast_search over MCP.

## History

- KXBEQZMJFP6T 2026-12-26T14:19:23Z claude: Moved review -> done: Accepted: every criterion holds, checked by hand and with planted faults
- H5BMJFE2VWND 2026-12-26T14:19:22Z claude: Added note
- FC9JJ7NJPG1T 2026-12-26T13:59:38Z recast-build: Moved in_progress -> review
- ZZ03X3DG044M 2026-12-26T13:59:38Z recast-build: Added note
- BFR34X0PZH4N 2026-12-26T13:59:38Z recast-build: Checked AC-1
- 4KRZCD037RY2 2026-12-26T12:51:49Z recast-build: Moved todo -> in_progress
- 2KF3BE8S811Q 2026-12-26T12:17:54Z recast-build: Assigned to recast-build
- CBEMWN8ZQ468 2026-12-26T11:08:12Z claude: Created
