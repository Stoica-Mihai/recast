---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-7ZSSPQWF
story: STORY-5P1FX6K7
sprint: null
status: review
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "VT69ZQ6PA3XV"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T12:17:05Z"
fingerprint: "sha256:e9da328683928694db699eab0381ec8c600c8c5d80158de6e33b898051e6ea79"
---

# Mark which MCP tools only read

## Description

<!-- task:description:start -->
No tool carries annotations, so a client cannot treat recast_preview and recast_search differently from the tools that write.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: tools/list marks recast_preview and recast_search as read-only and every other tool as one that can write, also those that write only with apply set. A gate fails for a tool without annotations.
  - Evidence: recast-build 2026-12-26T12:17:02Z
<!-- task:evidence:start -->
3ef762b. every_mcp_tool_says_whether_it_can_write reads tools/list from the real server: readOnlyHint true for recast_preview and recast_search, false with destructiveHint true for the other five. It failed before the change on a tool without annotations. rmcp-macros 1.7.0 src/tool.rs:91 takes the attribute, and :244 leaves the annotations out when it is absent.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T12:17:05Z recast-build: `just check` on 3ef762b, the last commit of the group: exit 0, 407 tests passed, 0 failed. Mutation testing of json.rs and failure.rs with all tests: 46 mutants, 34 caught, 12 unviable, 0 missed. Not checked: macOS.

## History

- VT69ZQ6PA3XV 2026-12-26T12:17:05Z recast-build: Moved in_progress -> review
- NGE4WMYKY8E5 2026-12-26T12:17:05Z recast-build: Added note
- 73VN8FM1QYSW 2026-12-26T12:17:02Z recast-build: Checked AC-1
- JDCAX7Z89VRE 2026-12-26T12:12:02Z recast-build: Moved todo -> in_progress
- DVC7BGSXRW2F 2026-12-26T11:52:58Z recast-build: Assigned to recast-build
- V8MEFN69557X 2026-12-26T11:18:16Z claude: Created
