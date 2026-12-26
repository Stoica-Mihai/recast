---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2SWSV4QE
story: STORY-5P1FX6K7
sprint: null
status: done
priority: P3
assignee: recast-build
blocked_by: [TASK-ZEQ4MQY3]
tags: []
waiting_on: null
commits: []
revision: "C2V0QK2HFW56"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T18:53:49Z"
fingerprint: "sha256:b8d7cb4f97b9672252bc5570ef3e53492d86fc7a6f2e074332ca54840fbe5edb"
---

# Shorten the MCP tool descriptions

## Description

<!-- task:description:start -->
The tool list is about 25 KB, which every session pays for. recast_preview and recast_apply account for 11.7 KB and repeat each other.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The tool list is at most 12,000 bytes, and a test holds the limit on the real tools/list. A client can load one tool alone, so the rules that prevent a wrong call with a tool are in the text of that tool, each once.
  - Evidence: recast-build 2026-12-26T18:51:34Z
<!-- task:evidence:start -->
Commits 0b9d6f7 and 9a05ddc. the_tool_list_takes_at_most_12000_bytes reads the real tools/list: 32,063 bytes before, 11,992 now. It failed first at 24,526. a_schema_leaves_out_what_says_nothing_and_keeps_types_and_defaults failed first on an empty default. Without texts and empty defaults the schemas are the same before and after, compared by script. The text of each tool names what a call with it can do wrong, once. The server instructions went from 3,234 to 1,876 characters. just check on 9a05ddc: exit 0, 3074 passed, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T18:41:03Z claude: Settled before the start: the list measured 32,063 bytes, 9,474 of them schema. The schemas lose what says nothing to a caller. The server instructions, which every session pays for, are cut from 3,234 characters to about 2,200.

## History

- C2V0QK2HFW56 2026-12-26T18:53:49Z claude: Moved review -> done: Accepted: the whole change was read, the criteria have evidence. With the release build over the wire: the list is 11,992 bytes, the instructions 1,876 characters, a preview and an apply with its digest work, and nothing_searched is reported.
- 5SKJN0E6P4K5 2026-12-26T18:51:35Z recast-build: Moved in_progress -> review
- 9K1QYWWQV84Q 2026-12-26T18:51:34Z recast-build: Checked AC-1
- MKZ8Q26JF37M 2026-12-26T18:42:38Z recast-build: Moved todo -> in_progress
- RDZM154SNMV1 2026-12-26T18:41:03Z claude: Added note
- NNQMZ9B5NZD1 2026-12-26T18:41:03Z claude: Edited AC-1
- 4D9J0YVWF30T 2026-12-26T11:18:16Z claude: Created
