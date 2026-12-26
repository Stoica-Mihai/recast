---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NETH0ZEP
story: STORY-RPETQ6CQ
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: [TASK-2ZDA6G5K]
tags: []
waiting_on: null
commits: []
revision: "1WJ4DKAJ9F4M"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T19:26:56Z"
fingerprint: "sha256:6701d27d3063cb13b6409019987afa2006a17dc058712aa6f2147e16e577c95b"
---

# Several edits in one call

## Description

<!-- task:description:start -->
An agent with several different text edits makes one call for each, or writes a script that picks between them. Session logs up to 2026-12-26 hold about 1,315 applies made in a row on the same path, and 96 inline scripts that only pick one of several edits. The owner decided on 2026-12-26 to build this for plain text and regex edits. Scripts and structural patterns stay separate calls.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: recast_preview and recast_apply take a list of edits, each with a pattern and a replacement and its own literal, word, ignore_case, at_least and allow_non_convergent. One preview, one digest and one apply cover the list, and an apply writes all of it or nothing. A list beside a top-level pattern, replacement or script is refused, and so is an empty list.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
0c83807. several_edits_read_the_original_text_each_with_its_own_options and edits_beside_an_argument_they_replace_and_wrong_edits_are_refused, both against the real server and seen failing first: the tool had no argument edits. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-2: Each edit reads the original text, so the order does not matter: swapping a and b in one call works. Two edits that claim overlapping text are refused, the error names both and the file, and nothing is written. Edits that touch without overlapping both apply.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
0c83807. several_edits_read_the_original_text_each_with_its_own_options swaps two names in one call, edits_that_overlap_are_refused_and_edits_that_touch_are_made tries both sides. Both seen failing first. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-3: An edit that matches nothing ends the run before any write, and the error names the edit. Its own at_least 0 allows it.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
0c83807. an_edit_that_cannot_be_made_is_named_with_its_reason, seen failing first. An edit with at_least 0 that matches nothing is in several_edits_read_the_original_text_each_with_its_own_options. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-4: On the command line, a rule in the --batch file holds the same edits, and gives the same result as the MCP call. The new forms are in the documentation and the changelog.
  - Evidence: recast-build 2026-12-26T19:26:39Z
<!-- task:evidence:start -->
0c83807. a_batch_rule_with_edits_makes_them_as_the_mcp_server_does and a_batch_rule_with_wrong_edits_is_refused_and_named, both seen failing first: unknown field edits. Documented in batch-mode.md, cli-reference.md, agent-rules.md, json-schema.md, both READMEs, PLAN.md and CHANGELOG.md. just check on 0c83807: exit 0, 565 tests passed with all features, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 1WJ4DKAJ9F4M 2026-12-26T19:26:56Z claude: Moved review -> done: Accepted: read the whole change, and 27 calls on a release build did as the criteria say, with the files unchanged after each refusal
- HCDAMVD0SYC9 2026-12-26T19:26:39Z recast-build: Moved in_progress -> review
- 0SQTYWMKP5SF 2026-12-26T19:26:39Z recast-build: Checked AC-4
- 3SCHN08WRWCD 2026-12-26T19:26:39Z recast-build: Checked AC-3
- 4TEXXHDYV0RD 2026-12-26T19:26:39Z recast-build: Checked AC-2
- 5FHK1H4EJ062 2026-12-26T19:26:39Z recast-build: Checked AC-1
- 2NG740YTDRM0 2026-12-26T19:10:23Z recast-build: Moved todo -> in_progress
- 4GXD5V9BMWZ1 2026-12-26T19:08:01Z claude: Added AC-4
- Y21CXRFMSBMV 2026-12-26T19:08:01Z claude: Added AC-3
- P8A10FEF6NNC 2026-12-26T19:08:01Z claude: Added AC-2
- WBNJ47T0YXKT 2026-12-26T19:08:01Z claude: Edited AC-1
- T7HXJ9VZEC0V 2026-12-26T19:08:01Z claude: Set priority to P1
- 4N11PCHTTTN7 2026-12-26T19:08:01Z claude: Edited description
- 557EVEW8HR9Y 2026-12-26T19:08:01Z claude: Renamed task to: Several edits in one call
- CC823G4N146N 2026-12-26T11:18:25Z claude: Renamed task to: Mix types of rule in one batch
- R1EJZ5GRVWMC 2026-12-26T11:18:16Z claude: Created
