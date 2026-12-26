---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-AX3GXGSK
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P3
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "MJWVMDT5G1WR"
created: "2026-12-26T18:41:03Z"
updated: "2026-12-26T18:53:49Z"
fingerprint: "sha256:69d9e64be361ed8c4f66ffa058cd89a76ac069dd5743a66c2f369404ddf0b2a1"
---

# Say in the JSON when no file was searched

## Description

<!-- task:description:start -->
With --at-least 0, a rewrite that searched no file reports the outcome already_applied, with --json and over MCP. A caller takes that for finished work. The text output says it right since bd7390e.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The outcome is nothing_searched when every file was skipped or there was none, and already_applied when at least one file was searched and nothing matched. json-schema.md and the changelog name it, as a breaking change.
  - Evidence: recast-build 2026-12-26T18:51:31Z
<!-- task:evidence:start -->
Commit eede729. a_run_that_searched_no_file_says_so_and_not_that_it_is_done (command, --json) and a_call_that_searched_no_file_says_so_over_the_wire (MCP) failed first with already_applied. json-schema.md, PLAN.md and the changelog name nothing_searched, the changelog as breaking. just check on 9a05ddc: exit 0, 3074 passed, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- MJWVMDT5G1WR 2026-12-26T18:53:49Z claude: Moved review -> done: Accepted: the whole change was read, the criteria have evidence. With the release build over the wire: the list is 11,992 bytes, the instructions 1,876 characters, a preview and an apply with its digest work, and nothing_searched is reported.
- 31AZF3VZ7J7Q 2026-12-26T18:51:35Z recast-build: Moved in_progress -> review
- KKNMTJD310KW 2026-12-26T18:51:31Z recast-build: Checked AC-1
- XN84DV6WY3TF 2026-12-26T18:42:38Z recast-build: Moved todo -> in_progress
- BW6NDZ21VTXV 2026-12-26T18:41:03Z claude: Created
