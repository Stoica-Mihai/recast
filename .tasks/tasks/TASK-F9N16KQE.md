---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-F9N16KQE
story: STORY-5P1FX6K7
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "4ZXJ7EZSVWDR"
created: "2026-12-26T18:53:49Z"
updated: "2026-12-26T19:00:53Z"
fingerprint: "sha256:2ad4eaaa4f9c956ec2ba5cd8875c45c99e04e19d1b96a4aed46afa2ce2665b54"
---

# Refuse an MCP call with a missing or misspelled argument

## Description

<!-- task:description:start -->
recast_apply without replacement deletes every match and reports success, and so does one with the name misspelled, such as replcement. An argument that no tool has is ignored without a word. Run with the release build of 9a05ddc and one from before it.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: recast_preview and recast_apply without replacement and without a script are refused, and nothing is written. An empty replacement that is given still deletes.
  - Evidence: recast-build 2026-12-26T18:59:09Z
<!-- task:evidence:start -->
Commit 11f3f63. a_replacement_that_is_not_given_is_refused_and_an_empty_one_deletes: recast_preview and recast_apply without replacement, and with null, are refused and the file keeps its text; an empty one deletes. It failed first: the call succeeded.
<!-- task:evidence:end -->
- [x] AC-2: An argument that the tool does not have is refused and named, in every tool and inside a rule of a batch. A misspelled replacement and a misspelled paths are tried.
  - Evidence: recast-build 2026-12-26T18:59:09Z
<!-- task:evidence:start -->
Commit 11f3f63. every_mcp_tool_refuses_and_names_an_argument_it_does_not_have takes its tools from the real tools/list, and tries replcement and pahts on each, and pahts inside a batch rule. It failed first: the misspelled replacement was ignored. Four older tests sent a wrong call themselves and are corrected.
<!-- task:evidence:end -->
- [x] AC-3: These errors, and those for arguments that exclude each other, have the kind invalid_arguments and remedies like every other.
  - Evidence: recast-build 2026-12-26T18:59:10Z
<!-- task:evidence:start -->
Commit 11f3f63. every_call_with_arguments_that_do_not_fit_together_is_invalid_arguments: 8 calls with a missing, conflicting or wrongly typed argument have the kind invalid_arguments and an empty remedies. It failed first: no data at all. A bad map in a batch rule has the kind rename_map_diverges, as in recast_rename. Tool list 12,095 bytes, limit 12,200. just check on 11f3f63: exit 0, 3077 passed, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 4ZXJ7EZSVWDR 2026-12-26T19:00:53Z claude: Moved review -> done: Accepted: read the whole change, and nine calls to the real server over stdio were refused or run as the criteria say, with the file unchanged after each refusal
- 5CBGXYR7HSM1 2026-12-26T18:59:10Z recast-build: Moved in_progress -> review
- FHS1C3AZH0QP 2026-12-26T18:59:10Z recast-build: Checked AC-3
- 9PNPY00CS278 2026-12-26T18:59:09Z recast-build: Checked AC-2
- 8H876EJ9RZFC 2026-12-26T18:59:09Z recast-build: Checked AC-1
- AYDHETQ1Y9DS 2026-12-26T18:54:11Z recast-build: Moved todo -> in_progress
- 10XVZ4PWA5QT 2026-12-26T18:53:49Z claude: Created
