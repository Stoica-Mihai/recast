---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NETH0ZEP
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: [TASK-2ZDA6G5K]
tags: []
waiting_on: null
commits: []
revision: "4GXD5V9BMWZ1"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T19:08:01Z"
fingerprint: "sha256:0b82d04b50fd9f9c417659218fb11634963af97af6babd65a191bf9cdb47c42b"
---

# Several edits in one call

## Description

<!-- task:description:start -->
An agent with several different text edits makes one call for each, or writes a script that picks between them. Session logs up to 2026-12-26 hold about 1,315 applies made in a row on the same path, and 96 inline scripts that only pick one of several edits. The owner decided on 2026-12-26 to build this for plain text and regex edits. Scripts and structural patterns stay separate calls.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: recast_preview and recast_apply take a list of edits, each with a pattern and a replacement and its own literal, word, ignore_case, at_least and allow_non_convergent. One preview, one digest and one apply cover the list, and an apply writes all of it or nothing. A list beside a top-level pattern, replacement or script is refused, and so is an empty list.
- [ ] AC-2: Each edit reads the original text, so the order does not matter: swapping a and b in one call works. Two edits that claim overlapping text are refused, the error names both and the file, and nothing is written. Edits that touch without overlapping both apply.
- [ ] AC-3: An edit that matches nothing ends the run before any write, and the error names the edit. Its own at_least 0 allows it.
- [ ] AC-4: On the command line, a rule in the --batch file holds the same edits, and gives the same result as the MCP call. The new forms are in the documentation and the changelog.

## Removed criteria

## Notes

## History

- 4GXD5V9BMWZ1 2026-12-26T19:08:01Z claude: Added AC-4
- Y21CXRFMSBMV 2026-12-26T19:08:01Z claude: Added AC-3
- P8A10FEF6NNC 2026-12-26T19:08:01Z claude: Added AC-2
- WBNJ47T0YXKT 2026-12-26T19:08:01Z claude: Edited AC-1
- T7HXJ9VZEC0V 2026-12-26T19:08:01Z claude: Set priority to P1
- 4N11PCHTTTN7 2026-12-26T19:08:01Z claude: Edited description
- 557EVEW8HR9Y 2026-12-26T19:08:01Z claude: Renamed task to: Several edits in one call
- CC823G4N146N 2026-12-26T11:18:25Z claude: Renamed task to: Mix types of rule in one batch
- R1EJZ5GRVWMC 2026-12-26T11:18:16Z claude: Created
