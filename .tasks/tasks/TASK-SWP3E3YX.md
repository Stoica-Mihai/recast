---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-SWP3E3YX
story: STORY-ATQG10EF
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "Z1NAHPFX0TS4"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T15:23:28Z"
fingerprint: "sha256:7ae287943e882dea3666d85a40c01abb2f235ecfa410f9b9d2b09c397d2fddf6"
---

# Keep links and attributes when a file is replaced

## Description

<!-- task:description:start -->
An apply on a symlink named on the command line replaces the link with a file and leaves its target unchanged. A hard link is split into two different files. Extended attributes are lost.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A named symlink is resolved, so its target is rewritten and the link stays a link, or it is refused with a message that names it.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit 07d4597. crates/recast/tests/links.rs: a_named_link_stays_a_link_and_its_target_is_rewritten (also a link to a link), a_link_and_its_target_in_one_run_are_written_once, a_link_below_a_folder_is_passed_over (and a named link that leads outside), a_named_link_without_a_target_is_an_error_that_names_it, an_approval_does_not_hold_for_a_link_that_leads_elsewhere. commit_tests.rs: an_apply_to_a_link_writes_beside_its_target, a_link_that_leads_elsewhere_after_it_was_read_ends_the_apply. MCP: every_mcp_write_mode_keeps_links_and_splits_hard_links_only_when_asked. Planted: the target not carried (noticed by the command and over MCP), a link turned elsewhere not noticed by the apply, and not by the approval; all noticed. just check on d33b4c6: exit 0, 534 tests passed, none failed.
<!-- task:evidence:end -->
- [x] AC-2: A file with more than one hard link is refused unless the caller allows it.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit 07d4597. Refused with hard_linked and the remedy split_hard_links in a preview, --check and an apply, with one or both links in the run: a_file_with_other_hard_links_is_refused_before_any_write. Allowed with --split-hard-links or split_hard_links: hard_links_are_split_only_when_asked. a_hard_link_that_would_not_change_stops_nothing, also for a search. The same in all four write modes over MCP. Planted: split in silence, refused also when allowed, a single link refused, the option left out of the digest; all noticed.
<!-- task:evidence:end -->
- [x] AC-3: Extended attributes survive an apply.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit 07d4597. stand_in_tests.rs: a_stand_in_has_the_attributes_of_the_original (also read-only, an empty value, bytes that are not text), a_stand_in_has_the_access_list_of_the_original, an_attribute_that_cannot_be_kept_is_named, a_file_system_without_attributes_has_none_to_copy. commit_tests.rs: an_apply_keeps_the_mode_and_the_attributes. With the real program: a user attribute and an access list were kept that an earlier build lost, and an apply on a ramfs, where setfattr is refused, worked. Planted: attributes lost, the access list lost, an inherited list kept; all noticed. Not checked: macOS.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T15:20:37Z recast-build: Mutation testing over the lines the group changed: 204 mutants, 144 caught, 16 missed, 44 did not build. After new tests, 47 mutants over the later lines and the earlier misses in commit.rs, sibling.rs and main.rs: 44 caught, 2 missed, 1 did not build. The two missed need a user who is in a second group. That case was run by hand in a user namespace: 5:6 2664 became 7:6 2664.
- 2026-12-26T15:23:28Z claude: Review of d33b4c6: a folder link as a path, with and without a slash, and follow_symlinks over MCP through a folder link with a link in it write the targets and keep every link. On btrfs a user attribute, the compression property and an access list are the same after an apply. Open: safety.md says that access lists are kept, and by reading the code that holds on Linux only.

## History

- Z1NAHPFX0TS4 2026-12-26T15:23:28Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, no fault found that needs a change first
- WTV8ME107DQS 2026-12-26T15:23:28Z claude: Added note
- F58M7C7W4TEP 2026-12-26T15:20:37Z recast-build: Moved in_progress -> review
- 3XGYV95AHTDD 2026-12-26T15:20:37Z recast-build: Added note
- S6SFYY74V16W 2026-12-26T15:20:37Z recast-build: Checked AC-3
- 20WDDEYGR56T 2026-12-26T15:20:37Z recast-build: Checked AC-2
- 18KYR5KR0Q1A 2026-12-26T15:20:37Z recast-build: Checked AC-1
- CZ2NCZ36AA82 2026-12-26T14:26:08Z recast-build: Moved todo -> in_progress
- 8T6Q2DN8FWGE 2026-12-26T11:08:12Z claude: Created
