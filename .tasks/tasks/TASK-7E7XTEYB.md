---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-7E7XTEYB
story: STORY-DJEMH89J
sprint: null
status: in_progress
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "17S4NXYTX2FY"
created: "2026-12-26T15:50:14Z"
updated: "2026-12-26T18:07:17Z"
fingerprint: "sha256:e2f30f19283a0505d3c9d13619ece51c88610a40de3dd95f25e3dd732a12aba9"
---

# Keep doc comments that a blank line sets apart

## Description

<!-- task:description:start -->
--include-leading-attrs deletes text without a word. A /// or //! comment before one blank line goes with the item, although structural-mode.md says that a blank line ends the run. The node of a line comment for docs includes its line end, so extend_start_over_attrs counts one line end too few. A //! comment is about the module and never about the item, and is deleted as well. Found by the builder, reproduced with the release build of 2f9e518.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A ///, //!, /** */ or attribute before a blank line stays, with one blank line and with two, and with CR LF line ends. The same without a blank line goes with the item, apart from //! and /*! */, which always stay.
- [ ] AC-2: structural-mode.md, the help and the MCP description say what is taken, and the changelog names the lost text.

## Removed criteria

## Notes

- 2026-12-26T15:50:28Z claude: structural-mode.md says today that //! and /*! */ are taken when no blank line is between. That they always stay is asked of the owner and waits for the answer. The blank line does not.
- 2026-12-26T16:34:09Z claude: The owner decided on 2026-12-26: //! and /*! */ always stay, also without a blank line. Nothing in this task waits any more. structural-mode.md says the opposite today and changes with it, and the changelog marks the change.

## History

- 17S4NXYTX2FY 2026-12-26T18:07:17Z recast-build: Moved todo -> in_progress
- DA2C0QHXG7AH 2026-12-26T16:34:09Z claude: Added note
- EPGY88NVZZ9V 2026-12-26T15:50:28Z claude: Added note
- DGW6RMSDMVJ8 2026-12-26T15:50:14Z claude: Created
