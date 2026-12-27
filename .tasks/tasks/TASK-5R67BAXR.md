---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5R67BAXR
story: STORY-RPETQ6CQ
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "F3SGNY2X06TC"
created: "2026-12-27T09:02:09Z"
updated: "2026-12-27T09:11:30Z"
fingerprint: "sha256:6b78b2c799868581d1ff1a79308c15c715dec843ed3dcb8fd49c4d44626cf654"
---

# Do not repeat a diff that was approved

## Description

<!-- task:description:start -->
recast_apply returns the diff that recast_preview has returned before. In a trial on 2026-12-27 that was 33,882 characters twice in one session, and every later turn reads both again. An apply with expect has the digest of a plan whose report the caller has had. An apply without expect may be the first sight of the change, so it keeps its diffs. The owner asked for this on 2026-12-27.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: An apply with a matching expect lists each file with its path and match count and without diff, in every MCP tool that applies and with --json --apply --expect. An apply without expect, and every preview, are as before.
  - Evidence: recast-build 2026-12-27T09:11:12Z
<!-- task:evidence:start -->
Commit 032f851. MCP over stdio: every_mcp_write_mode_repeats_no_diff_of_an_approved_plan, all four writing tools, the preview has a diff and the apply entries are exactly path and matches, diffs_truncated false. Command: an_apply_of_an_approved_plan_lists_each_file_without_its_diff (regex mode only; main.rs builds the apply report in one place). Both seen failing on the old code. Apply without expect and preview keep their diffs: existing every_mcp_write_mode_answers_with_the_diff_of_each_file and the --apply test in tests/json.rs. just check on 032f851: exit 0, 590 passed, 0 failed with every feature.
<!-- task:evidence:end -->
- [x] AC-2: A limit for the diffs that the caller sets, max_diff_bytes or --max-diff-bytes, brings them back in an apply with expect. diffs_truncated is true only if a limit cut a diff.
  - Evidence: recast-build 2026-12-27T09:11:12Z
<!-- task:evidence:start -->
a_diff_limit_of_the_caller_brings_the_diffs_of_an_approved_apply_back: the default given by hand (all diffs, not truncated), one byte under all three diffs (truncated), 0 and --quiet (no diff, truncated). The MCP write mode test asks with 1000 and finds the diff in all four tools. Both seen failing with apply_diff_limit made to ignore a given limit when approved. A diff not shown is not built: without_a_limit_to_cut_at_no_diff_is_built_and_none_counts_as_cut, seen failing with list_changes made to build for no limit.
<!-- task:evidence:end -->
- [x] AC-3: json-schema.md and the changelog say when diff is absent, and the report of an apply with expect over 90 changed lines is under 4 KB over MCP.
  - Evidence: recast-build 2026-12-27T09:11:12Z
<!-- task:evidence:start -->
docs/src/json-schema.md, apply section, and CHANGELOG.md [Unreleased] Changed say when diff is absent. an_approved_apply_of_90_changed_lines_answers_in_under_4096_bytes, seen failing on the old code at 4332 bytes. Measured over the real server, 90 lines in 9 files: preview report 4331 bytes, approved apply 597.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- F3SGNY2X06TC 2026-12-27T09:11:30Z claude: Moved review -> done: Accepted: read the whole change; on the release build a 12-file apply with expect answers in about 900 characters instead of 5,500, a wrong digest is refused, an apply without expect keeps its diffs, and a set limit brings them back.
- VQS4B9NHF7Y6 2026-12-27T09:11:12Z recast-build: Moved in_progress -> review
- 7P5VAZ40D3EJ 2026-12-27T09:11:12Z recast-build: Checked AC-3
- QGHYJVP4HE0D 2026-12-27T09:11:12Z recast-build: Checked AC-2
- 08XYCRS741GE 2026-12-27T09:11:12Z recast-build: Checked AC-1
- Z5QDQ8VGR71Z 2026-12-27T09:11:12Z recast-build: Moved todo -> in_progress
- FVPDZH5VNEDX 2026-12-27T09:02:09Z claude: Created
