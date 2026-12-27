---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5QC3YYDX
story: STORY-RPETQ6CQ
sprint: null
status: done
priority: P2
assignee: claude
blocked_by: [TASK-NJQSAN2M, TASK-JHXQQFS3]
tags: []
waiting_on: null
commits: []
revision: "PTM8V5XC9GX9"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:17:23Z"
fingerprint: "sha256:868845694e3536c0c6a249f8cce944e17c68366c1d65d1ce118b7d3af67d6d93"
---

# Compare agents with and without recast

## Description

<!-- task:description:start -->
Use is proven and benefit is not. The owner made recast after seeing agents write Python scripts for larger or more complicated replacements, which wastes tokens. So the question is whether recast replaces those scripts, and at what cost. Session logs up to 2026-12-26 hold 1757 MCP calls: 1680 applies, 69 previews and no structural call. Of 1601 successful applies, 1410 wrote one file and 40 wrote ten or more. The rules on that machine steer agents towards recast, so this shows use and not a free choice. The result decides how much of this story to build.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The same 10 to 20 refactoring tasks are run with recast and with ordinary edit tools, several times each. They include edits of a single file, where recast is least likely to help.
  - Evidence: claude 2026-12-27T09:17:11Z
<!-- task:evidence:start -->
2026-12-27, Claude Opus 5.6: 12 edits in the source of 0.3.0, 3 runs for each side, 72 runs. 5 edits of one file (1 to 12 places), 3 of three to five files (3 to 18 places), 4 of 11 to 18 files (48 to 129 places). The recast side had the server from 032f851, where an approved apply repeats no diff.
<!-- task:evidence:end -->
- [x] AC-2: For each side the result states correctness, tool calls and tokens, with the number of runs and the spread. Correctness is decided by a check written before the runs.
  - Evidence: claude 2026-12-27T09:17:11Z
<!-- task:evidence:start -->
Right: 36 of 36 on both sides, by an answer key written before the runs and seen to refuse the unchanged code and a planted slip in each of the 12 edits. Means per edit, plain and recast. List price: 0.190 and 0.222 dollars, +17 percent; by round +11, +25, +15. Eight edits of one to five files: +1 percent. Four edits of 11 to 18 files: +50 percent; by round +60, +51, +41. Tool calls: 4.8 and 5.9. Best edit for recast: a field rename with exceptions in five files, -17 percent. Worst: exit codes moved up by one in 11 files, +103 percent.
<!-- task:evidence:end -->
- [x] AC-3: The side without recast may write and run scripts, in Python or a shell, and no rule or hook steers either side. At least half of the tasks are ones where that side does write a script. For each run the result states which way was taken: an edit tool, a script or recast.
  - Evidence: claude 2026-12-27T09:17:12Z
<!-- task:evidence:start -->
No rules, hooks or hints on either side. Ways taken by the 36 plain runs: edit tool 15, sed or perl 12, Python 7, Python with sed or perl 1, a patch file 1. A script was written in at least one run of 8 of the 12 edits. The 36 recast runs: recast 18, edit tool 16, Python 1, sed or perl 1. recast was used in all runs of the four edits of many files and in none of 5 of the 8 others.
<!-- task:evidence:end -->
- [x] AC-4: Tokens are counted as written and as read, apart from each other, over the whole task: scripts, failed tries and repairs, and the descriptions of the recast tools, which every session pays for. The result says from how many replacements in a session on recast costs less than a script.
  - Evidence: claude 2026-12-27T09:17:12Z
<!-- task:evidence:start -->
Whole session, failed tries and tool descriptions included. Written, mean per edit: 1554 plain and 1696 recast, +9 percent; +6 percent over many files. Read: 88856 and 118468, +33 percent; +66 percent over many files. Having the server connected adds about 800 tokens to the first turn, before its tools are loaded. No number of replacements was found from which recast costs less: it cost more in all four edits of 48 to 129 places. Not tested: several edits in one session, other models, and an edit that goes wrong with a script.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-27T09:00:51Z claude: Trial on 2026-12-27 with Opus 5.6 and no rules for either side: three edits in the source of 0.2.0, each once with and once without recast. All six results were right. Without recast the agent wrote one-line sed or perl commands and no Python. In the one-file edit the side with recast loaded its tools and then used sed. Tokens written, without and with: 1136 and 935, 1116 and 1075, 1371 and 1545. Tokens read: 70898 and 79573, 76221 and 110859, 108670 and 202306. List price for all six: 1.62 dollars. One run each, so small differences say nothing. The largest one has a known cause: recast_apply returned the same 33,882 characters of report that recast_preview had returned.
- 2026-12-27T09:17:13Z claude: The owner set the rule before the runs: keep recast if it gets clearly more edits right, or as many for at least 20 percent less on the complex edits; a tie retires it. It got as many right and cost more, so recast is retired, with a notice in README.md.

## History

- PTM8V5XC9GX9 2026-12-27T09:17:23Z claude: Moved review -> done: Accepted: 72 runs, judged by the rule set before them. recast is retired.
- 9323FE6SP3WY 2026-12-27T09:17:22Z claude: Moved in_progress -> review
- TWRFSKGGVMGP 2026-12-27T09:17:18Z claude: Moved todo -> in_progress
- YCYSA8AK3083 2026-12-27T09:17:13Z claude: Added note
- 5MRSD381XJX0 2026-12-27T09:17:12Z claude: Checked AC-4
- WGVNZX7FF5T6 2026-12-27T09:17:12Z claude: Checked AC-3
- 60AF0QYKFAND 2026-12-27T09:17:11Z claude: Checked AC-2
- ATRB3KPHNPBK 2026-12-27T09:17:11Z claude: Checked AC-1
- 7WJJSZMV2TZQ 2026-12-27T09:00:51Z claude: Added note
- VD1VHR5231Y3 2026-12-26T16:53:38Z claude: Added AC-4
- 416PS6B12GE3 2026-12-26T16:53:26Z claude: Added AC-3
- GRBJJHJD9FMK 2026-12-26T16:53:19Z claude: Edited description
- XDDYAWF057G2 2026-12-26T11:18:16Z claude: Created
