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
revision: "7WJJSZMV2TZQ"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:00:51Z"
fingerprint: "sha256:e9a96a1df9f8361fa5cd158bb63eee03d6ed32660746644135e3002be084eda0"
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

- 2026-12-27T09:00:51Z claude: Trial on 2026-12-27 with Opus 5.6 and no rules for either side: three edits in the source of 0.2.0, each once with and once without recast. All six results were right. Without recast the agent wrote one-line sed or perl commands and no Python. In the one-file edit the side with recast loaded its tools and then used sed. Tokens written, without and with: 1136 and 935, 1116 and 1075, 1371 and 1545. Tokens read: 70898 and 79573, 76221 and 110859, 108670 and 202306. List price for all six: 1.62 dollars. One run each, so small differences say nothing. The largest one has a known cause: recast_apply returned the same 33,882 characters of report that recast_preview had returned.

## History

- 7WJJSZMV2TZQ 2026-12-27T09:00:51Z claude: Added note
- VD1VHR5231Y3 2026-12-26T16:53:38Z claude: Added AC-4
- 416PS6B12GE3 2026-12-26T16:53:26Z claude: Added AC-3
- GRBJJHJD9FMK 2026-12-26T16:53:19Z claude: Edited description
- XDDYAWF057G2 2026-12-26T11:18:16Z claude: Created
