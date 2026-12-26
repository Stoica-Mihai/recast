---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5QC3YYDX
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: [TASK-NJQSAN2M, TASK-JHXQQFS3]
tags: []
waiting_on: null
commits: []
revision: "XDDYAWF057G2"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:12a0eca842f347e5f91d6e6d435f06826e9e2ad85115de77026ec2a7a4a959fe"
---

# Compare agents with and without recast

## Description

<!-- task:description:start -->
Use is proven and benefit is not. Session logs up to 2026-12-26 hold 1757 MCP calls: 1680 applies, 69 previews and no structural call. Of 1601 successful applies, 1410 wrote one file and 40 wrote ten or more. The rules on that machine steer agents towards recast, so this shows use and not a free choice. The result decides how much of this story to build.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The same 10 to 20 refactoring tasks are run with recast and with ordinary edit tools, several times each. They include edits of a single file, where recast is least likely to help.
- [ ] AC-2: For each side the result states correctness, tool calls and tokens, with the number of runs and the spread. Correctness is decided by a check written before the runs.

## Removed criteria

## Notes

## History

- XDDYAWF057G2 2026-12-26T11:18:16Z claude: Created
