---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2SWSV4QE
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-ZEQ4MQY3]
tags: []
waiting_on: null
commits: []
revision: "RDZM154SNMV1"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T18:41:03Z"
fingerprint: "sha256:0035e7a18a4abf79c8aa28f2854f613a52e8bba0be8b893ace6653986c0bc0e5"
---

# Shorten the MCP tool descriptions

## Description

<!-- task:description:start -->
The tool list is about 25 KB, which every session pays for. recast_preview and recast_apply account for 11.7 KB and repeat each other.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The tool list is at most 12,000 bytes, and a test holds the limit on the real tools/list. A client can load one tool alone, so the rules that prevent a wrong call with a tool are in the text of that tool, each once.

## Removed criteria

## Notes

- 2026-12-26T18:41:03Z claude: Settled before the start: the list measured 32,063 bytes, 9,474 of them schema. The schemas lose what says nothing to a caller. The server instructions, which every session pays for, are cut from 3,234 characters to about 2,200.

## History

- RDZM154SNMV1 2026-12-26T18:41:03Z claude: Added note
- NNQMZ9B5NZD1 2026-12-26T18:41:03Z claude: Edited AC-1
- 4D9J0YVWF30T 2026-12-26T11:18:16Z claude: Created
