---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-ZEQ4MQY3
story: STORY-B31KS26R
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: [TASK-JHXQQFS3, TASK-1JWN9DH6, TASK-4YG7KP4Q]
tags: []
waiting_on: null
commits: []
revision: "GPDQ5MW1ASJS"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T18:39:00Z"
fingerprint: "sha256:46c2ad3adcb972b8201b7f549edd1570e928a631d6a4b6bd7f14a162a64b8cde"
---

# Make the built-in examples work and keep them working

## Description

<!-- task:description:start -->
Three examples in the MCP tool descriptions fail as written, the note about newlines in JSON is wrong, and several pages describe behaviour the code does not have.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Every example in an MCP tool description is run by a test against a fixture and gives the result its text promises.
  - Evidence: recast-build 2026-12-26T18:38:33Z
<!-- task:evidence:start -->
Commit 799bac8. every_example_in_a_tool_description_does_what_its_text_says runs all 10 examples through the real server in a folder of its own and compares the file, or the places found. It failed on the old descriptions, and again when one example was left out of the run on purpose. a_newline_in_a_json_replacement_is_a_newline_in_the_file passed from the start: it shows that the old note was wrong.
<!-- task:evidence:end -->
- [x] AC-2: Corrected: the newline note, sequential scripts (script-mode.md), --max-bytes skipping files (regex-mode.md), the cleanup order (safety.md), the error and report types missing from json-schema.md and PLAN.md, recast_batch missing from the MCP README, the test count and property-test claim (README.md), --allow-idempotent (PLAN.md), and the languages in the --lang help.
  - Evidence: recast-build 2026-12-26T18:38:33Z
<!-- task:evidence:start -->
Commits 799bac8 (newline note) and 6f2d917. Corrected: script-mode.md and PLAN.md on parallel scripts, recast_batch in the MCP README, the property-test claim in README.md, --allow-non-convergent in PLAN.md, search and skipped and digest in the reports of PLAN.md, the languages in the --lang help. Already right before this task: --max-bytes in regex-mode.md, the cleanup order in safety.md, the error types in json-schema.md and PLAN.md, and README.md has no test count.
<!-- task:evidence:end -->
- [x] AC-3: json-schema.md shows the fields in the order the program prints them. Today it puts digest before files_scanned, and the program prints it after total_matches.
  - Evidence: recast-build 2026-12-26T18:38:33Z
<!-- task:evidence:start -->
Commit 6f2d917. digest comes after total_matches in plan, apply and check of json-schema.md and PLAN.md, as JsonHeader in json.rs has it. The error of PLAN.md has message and exit_code before remedies. just check on 6f2d917: exit 0, 3064 passed, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- GPDQ5MW1ASJS 2026-12-26T18:39:00Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, and each example is run by a test that also fails for an example it does not know.
- W3B0PY9RYRBG 2026-12-26T18:38:33Z recast-build: Moved in_progress -> review
- XPR1CGVM96NT 2026-12-26T18:38:33Z recast-build: Checked AC-3
- KYV6SH2E5K8N 2026-12-26T18:38:33Z recast-build: Checked AC-2
- K139BGB30NA4 2026-12-26T18:38:33Z recast-build: Checked AC-1
- ZR71CKCYXXJ4 2026-12-26T18:37:01Z recast-build: Moved todo -> in_progress
- XCFQVEVMXXVR 2026-12-26T11:27:20Z claude: Added AC-3
- 9EPA04VFS4GV 2026-12-26T11:08:12Z claude: Created
