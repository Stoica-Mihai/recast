---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-21CA2PJT
story: STORY-ATQG10EF
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "FJVKP1ZR7TAR"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T15:23:28Z"
fingerprint: "sha256:e4e31e0478bc81957fd69e1eafdad714390c01fa50e0345461a2608fd18523fc"
---

# Close the small gaps in the commit phase

## Description

<!-- task:description:start -->
Found by reading commit.rs, not by running it. A file changed after planning is overwritten, a failed rollback is reported as an ordinary failure, a temp file stays after a failed write, and a private file's new content is readable by others until its mode is set.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: A file that changed between planning and its rename stops the apply, which rolls back.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit 2b9c010. commit_tests.rs: a_file_that_changed_after_it_was_read_ends_the_apply (text, same length, deleted, replaced by a folder, replaced by a rename as editors do, another mode), a_file_that_changed_before_the_apply_began_ends_it_too, a_file_with_the_same_text_is_still_the_one_that_was_read. Each checks that every other file has its original text. Planted: the text not compared, the mode not compared; both noticed. just check on d33b4c6: exit 0, 534 tests passed, none failed.
<!-- task:evidence:end -->
- [x] AC-2: A rollback that fails names every file it could not restore.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commit 2b9c010. a_failed_rollback_names_every_file_that_is_not_restored (two files at once, with the backup of each), a_rollback_keeps_what_was_written_after_the_apply, a_temp_file_that_cannot_be_deleted_is_named, json a_failed_rollback_lists_every_file_that_is_not_as_it_was, and the same over MCP in server_tests.rs. Planted: a failed restore not named; noticed. Commit 6c7148b: a temp file that was never written is no longer named as one that could not be deleted, a_file_that_cannot_be_looked_at_is_not_reported_as_deleted, seen failing before.
<!-- task:evidence:end -->
- [x] AC-3: A failed write or sync leaves no temp file, and a temp file is never more readable than its original.
  - Evidence: recast-build 2026-12-26T15:20:37Z
<!-- task:evidence:start -->
Commits 2b9c010, 07d4597, 450615c. With the real program: a_failed_write_changes_no_file_and_leaves_no_temp_file (a file size limit makes the write fail), a_folder_that_takes_no_temp_file_ends_the_apply_before_any_change. no_stand_in_can_be_read_by_others_before_its_text_is_complete looks at the mode before the text is written, for 0600 and seven other modes. no_stand_in_takes_an_access_list_from_its_folder. a_file_that_loses_its_owner_or_group_opens_to_nobody_else: 604 without its group became 644, now 600, seen failing before. strace of an apply before and after: the temp file was created with 0666 and changed later, now with 0600.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T15:23:28Z claude: Review of d33b4c6 with the release build on btrfs, faults forced with strace: a rename that fails, a sync of a temp file and of the folder that fails, and a file edited or deleted during the renames all end with every other file as it was and no leftover. Renames that go on failing name both files and their backups. Killed at the 4th rename, --recover left no temp file or backup. The test runs are the builder's and were not repeated.

## History

- FJVKP1ZR7TAR 2026-12-26T15:23:28Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, no fault found that needs a change first
- RSWCVA8CT9FM 2026-12-26T15:23:28Z claude: Added note
- BTG1QJKM0CPY 2026-12-26T15:20:37Z recast-build: Moved in_progress -> review
- HS18K0KFJHT1 2026-12-26T15:20:37Z recast-build: Checked AC-3
- 6JEEJG12DXK4 2026-12-26T15:20:37Z recast-build: Checked AC-2
- 2K2NFAY80NNV 2026-12-26T15:20:37Z recast-build: Checked AC-1
- CBHMEK7NC19H 2026-12-26T14:12:57Z recast-build: Moved todo -> in_progress
- 2HMCJJCM555M 2026-12-26T11:08:12Z claude: Created
