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
revision: "QYSC1W4AP4PB"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:90abb32a28ea3fde72474f98c6451d57a0f563140c324ff7d9378b2059f055d7"
---

# Support lookahead and lookbehind

## Description

<!-- task:description:start -->
Patterns such as (?<!Read)Outcome are refused today. Use fancy-regex only for a pattern that the regex crate cannot compile because of lookaround, so ordinary patterns keep their speed.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: (?<!Read)Outcome to ReadOutcome is accepted and finds nothing on a second run. (?<=\s)x(?=\s) rewrites all three neighbours in x x x.
- [ ] AC-2: Rewrite, --search, --stdin, --script and the MCP tools all accept lookaround.
- [ ] AC-3: A pattern that reaches the backtracking limit fails with its own error and writes nothing. It never counts as zero matches.
- [ ] AC-4: A test shows that a pattern without lookaround still uses the regex crate. The docs no longer promise linear time for every pattern.

## Removed criteria

## Notes

## History

- QYSC1W4AP4PB 2026-12-26T11:08:12Z claude: Created
