---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-R4GZGNXV
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: [TASK-75R9AM0A, TASK-NJQSAN2M]
tags: []
waiting_on: null
commits: []
revision: "548VQ55SET9M"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T18:20:00Z"
fingerprint: "sha256:531500768e153d0d5ebfb3d2ea7bd45df22281281307c821335d169e3e8b3559"
---

# Support lookahead and lookbehind

## Description

<!-- task:description:start -->
Patterns such as (?<!Read)Outcome are refused today. Use fancy-regex only for a pattern that the regex crate cannot compile because of lookaround, so ordinary patterns keep their speed.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: (?<!Read)Outcome to ReadOutcome is accepted and finds nothing on a second run, also in a text of just over 1 MB. (?<=\s)x(?=\s) rewrites all three in " x x x ".
- [ ] AC-2: Rewrite, --search, --stdin, --script and the MCP tools all accept lookaround.
- [ ] AC-3: A pattern that reaches the step limit or the stack limit of the library fails with one error of its own and writes nothing. It never counts as zero matches.
- [ ] AC-4: A test shows that a pattern without lookaround still uses the regex crate. The docs no longer promise linear time for every pattern.

## Removed criteria

## Notes

- 2026-12-26T18:20:00Z claude: Size agreed before the start: about 180 lines of code, 120 of tests, 368 KB more in each program. fancy-regex 0.22 with a limit of 100,000,000 steps and without its seek shortcut, only for a pattern that the regex crate refuses because of lookaround. No feature flag.

## History

- 548VQ55SET9M 2026-12-26T18:20:00Z claude: Added note
- 13ZQGX9QT3TF 2026-12-26T18:20:00Z claude: Edited AC-3
- NGXDV5H999YV 2026-12-26T18:20:00Z claude: Edited AC-1
- QYSC1W4AP4PB 2026-12-26T11:08:12Z claude: Created
