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
revision: "VD1VHR5231Y3"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T16:53:38Z"
fingerprint: "sha256:9c49b9b99a0b26545d77fe9d1c437dabac9cd428aa6fce5439ede1dba8177da7"
---

# Compare agents with and without recast

## Description

<!-- task:description:start -->
Use is proven and benefit is not. The owner made recast after seeing agents write Python scripts for larger or more complicated replacements, which wastes tokens. So the question is whether recast replaces those scripts, and at what cost. Session logs up to 2026-12-26 hold 1757 MCP calls: 1680 applies, 69 previews and no structural call. Of 1601 successful applies, 1410 wrote one file and 40 wrote ten or more. The rules on that machine steer agents towards recast, so this shows use and not a free choice. The result decides how much of this story to build.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The same 10 to 20 refactoring tasks are run with recast and with ordinary edit tools, several times each. They include edits of a single file, where recast is least likely to help.
- [ ] AC-2: For each side the result states correctness, tool calls and tokens, with the number of runs and the spread. Correctness is decided by a check written before the runs.
- [ ] AC-3: The side without recast may write and run scripts, in Python or a shell, and no rule or hook steers either side. At least half of the tasks are ones where that side does write a script. For each run the result states which way was taken: an edit tool, a script or recast.
- [ ] AC-4: Tokens are counted as written and as read, apart from each other, over the whole task: scripts, failed tries and repairs, and the descriptions of the recast tools, which every session pays for. The result says from how many replacements in a session on recast costs less than a script.

## Removed criteria

## Notes

## History

- VD1VHR5231Y3 2026-12-26T16:53:38Z claude: Added AC-4
- 416PS6B12GE3 2026-12-26T16:53:26Z claude: Added AC-3
- GRBJJHJD9FMK 2026-12-26T16:53:19Z claude: Edited description
- XDDYAWF057G2 2026-12-26T11:18:16Z claude: Created
