---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-BA4GD1G8
story: STORY-5P1FX6K7
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "QAG738TRRFAX"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T20:37:24Z"
fingerprint: "sha256:2e04f5fd0a3e914008406dbb022f3b042efd5eb9f29be0c8c8b147cd210464e3"
---

# Limit the MCP server to a folder

## Description

<!-- task:description:start -->
The server changed a file outside its working directory when given an absolute path. Without the new setting the behaviour stays as it is.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: With an allowed root set, every tool refuses a path outside it before reading. This covers an absolute path, one with .., a symlink that leads out, a batch scope and a script file.
  - Evidence: recast-build 2026-12-26T20:35:21Z
<!-- task:evidence:start -->
78f48db. Over stdio: every_mcp_tool_refuses_a_path_that_leads_out_of_its_roots tries the six tools with an absolute path, .., a folder whose name starts like the root, a link to a file and to a folder, globs, and links found with follow_symlinks. every_mcp_tool_refuses_its_default_path_in_a_folder_outside_its_roots, a_batch_with_one_rule_outside_the_roots_writes_nothing, a_script_file_outside_the_roots_is_not_read, a_server_with_a_wrong_argument_does_not_start: all seen failing before the code. a_link_from_one_root_to_another_is_followed: seen failing with only the first root counted. Followed links and an empty list of paths were also seen failing with their check taken out. just check on 78f48db: exit 0, 577 tests passed with all features, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- QAG738TRRFAX 2026-12-26T20:37:24Z claude: Moved review -> done: Accepted: read the whole change, and 20 calls with links, globs, several roots and wrong roots did as the criteria say, with nothing outside changed
- CTW1DSNTSK7Y 2026-12-26T20:35:22Z recast-build: Moved in_progress -> review
- 83G8XMVN2RKW 2026-12-26T20:35:21Z recast-build: Checked AC-1
- X4Y71YPGX78R 2026-12-26T20:16:19Z recast-build: Moved todo -> in_progress
- 5QP6X08JS3ZM 2026-12-26T18:01:40Z claude: Edited AC-1
- Y4X2EFPERJAD 2026-12-26T11:18:16Z claude: Created
