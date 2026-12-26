---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-7E7XTEYB
story: STORY-DJEMH89J
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "SS08VG8WHXE8"
created: "2026-12-26T15:50:14Z"
updated: "2026-12-26T18:13:50Z"
fingerprint: "sha256:34d5d19c3f59c30d132c586e5374abcbf6074ac0ec35f25596baa94b40f412cf"
---

# Keep doc comments that a blank line sets apart

## Description

<!-- task:description:start -->
--include-leading-attrs deletes text without a word. A /// or //! comment before one blank line goes with the item, although structural-mode.md says that a blank line ends the run. The node of a line comment for docs includes its line end, so extend_start_over_attrs counts one line end too few. A //! comment is about the module and never about the item, and is deleted as well. Found by the builder, reproduced with the release build of 2f9e518.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A ///, //!, /** */ or attribute before a blank line stays, with one blank line and with two, and with CR LF line ends. The same without a blank line goes with the item, apart from //! and /*! */, which always stay.
  - Evidence: recast-build 2026-12-26T18:12:51Z
<!-- task:evidence:start -->
Commit 91b8e76. a_doc_comment_or_an_attribute_goes_with_the_item_unless_a_blank_line_is_between: ///, /** */ on one line and on three, and an attribute, with none, one and two blank lines, empty or with spaces, with LF and CR LF. a_comment_that_is_no_doc_comment_of_the_item_stays: //!, /*! */, //, /* */, //// and /***. Both failed with the old behaviour put back and pass with the fix. e3418b2 raises the version in the digest, so an approval from an older build is refused. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->
- [x] AC-2: structural-mode.md, the help and the MCP description say what is taken, and the changelog names the lost text.
  - Evidence: recast-build 2026-12-26T18:12:51Z
<!-- task:evidence:start -->
Commit 91b8e76: structural-mode.md, cli-reference.md, the help of --include-leading-attrs, the description of recast_structural and its argument. The changelog names the lost comments under Fixed, and //! and /*! */ as breaking under Changed. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T15:50:28Z claude: structural-mode.md says today that //! and /*! */ are taken when no blank line is between. That they always stay is asked of the owner and waits for the answer. The blank line does not.
- 2026-12-26T16:34:09Z claude: The owner decided on 2026-12-26: //! and /*! */ always stay, also without a blank line. Nothing in this task waits any more. structural-mode.md says the opposite today and changes with it, and the changelog marks the change.

## History

- SS08VG8WHXE8 2026-12-26T18:13:50Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, and the release build was tried once on each.
- XTRZZFB2AB7E 2026-12-26T18:12:51Z recast-build: Moved in_progress -> review
- V8J5D6MQVEQX 2026-12-26T18:12:51Z recast-build: Checked AC-2
- TX3QKRY24QMS 2026-12-26T18:12:51Z recast-build: Checked AC-1
- 17S4NXYTX2FY 2026-12-26T18:07:17Z recast-build: Moved todo -> in_progress
- DA2C0QHXG7AH 2026-12-26T16:34:09Z claude: Added note
- EPGY88NVZZ9V 2026-12-26T15:50:28Z claude: Added note
- DGW6RMSDMVJ8 2026-12-26T15:50:14Z claude: Created
