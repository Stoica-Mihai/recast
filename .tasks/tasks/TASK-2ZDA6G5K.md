---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2ZDA6G5K
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "DBD6R9AYRF14"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:52:32Z"
fingerprint: "sha256:5b66bcf8c4ac5ba2ba3b978ba080591c1de42c543177d591fa157e4d2bdd6cef"
---

# Handle a file once when paths overlap

## Description

<!-- task:description:start -->
Files are told apart by how their path is spelled. Scanning both . and src rewrites a file twice and doubles the match count. In a batch, two rules that disagree about one file are not reported, and the second overwrites the first with exit 0.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Roots . and src, src twice, and src with an absolute path to it each count a file and its matches once.
  - Evidence: recast-build 2026-12-26T11:49:50Z
<!-- task:evidence:start -->
64d4944. overlapping_paths_count_each_file_and_match_once covers [. src], [src .], [src src], src with its absolute path in both orders, [src/../src src] and [src/a.txt ./src]; overlapping_paths_count_a_file_once_through_the_transport covers recast_rename over MCP. Both failed before the fix. Release program before: `. src` counted 4 files for 3, `src src` 2 for 1; after: 3 and 1. paths_are_resolved_once_per_root_not_once_per_file counts the cost: 1 root 1 call, 2 roots 2 calls, 100 files with links followed 100 calls. Preview of 1000 files, median of 25 runs, before and after: one root 6.1 and 6.8 ms, 40 roots 6.7 and 7.0 ms, src with . 8.2 and 7.2 ms.
<!-- task:evidence:end -->
- [x] AC-2: A batch whose scopes are . and src, with different new names for one identifier, is refused as batch_conflict and writes nothing. The same renames deduplicate.
  - Evidence: recast-build 2026-12-26T11:49:50Z
<!-- task:evidence:start -->
64d4944. overlapping_batch_scopes_that_disagree_write_nothing_however_they_are_spelled runs --apply with [. src], [src .], [src ./src] and [src src/../src]: exit 3, batch_conflict, file unchanged. overlapping_batch_scopes_that_disagree_are_refused_over_the_wire does it through recast_batch. overlapping_batch_scopes_that_agree_count_a_match_once: 1 file, 1 match. All failed before the fix. Release program before: exit 0 and the second rule won.
<!-- task:evidence:end -->
- [x] AC-3: recast --rename Foo=Bar a b . scans the whole folder. Today a typed . after two paths is dropped, so other files are missed with exit 0. Without any path the default is still the current folder.
  - Evidence: recast-build 2026-12-26T11:49:51Z
<!-- task:evidence:start -->
105f97c. a_typed_dot_after_other_paths_scans_the_whole_folder runs --rename and --search with [a b .], [a b ./], [a .], [.] and no path: 3 files each; the opposite [a b] gives 2 and [a] gives 1. Failed before the fix, where --rename with `src b .` scanned 2 files.
<!-- task:evidence:end -->
- [x] AC-4: When two batch rules claim partly overlapping text, such as a-b and b-c in a-b-c, the error names both rules, numbered from 1. Today it says rule 0.
  - Evidence: recast-build 2026-12-26T11:49:51Z
<!-- task:evidence:start -->
64d4944. a_partly_overlapping_claim_names_both_rules_and_what_each_would_write: `a-b-c` would become `X-c` under rule 3 and `a-Y` under rule 2, exit 3. Failed before the fix, which said rule 0.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:49:51Z recast-build: `just check` on 105f97c: exit 0, 392 tests passed, 0 failed. `just test` on 64d4944 alone: exit 0, 391 passed. Mutation testing of walker.rs and batch.rs, with the tests of recast-core: 45 mutants, 30 caught, 10 unviable, 5 missed. One miss changes nothing (a file compared with itself); four are the hidden, .ignore, global ignore and exclude filters, which this task did not change. Not checked: macOS, bind mounts, disks that ignore case, time with links followed.
- 2026-12-26T11:52:32Z claude: Reviewed at 105f97c in a separate checkout. just check exits 0, 392 tests. Old and new release builds compared by hand: ten overlapping spellings, linked folder and file, hard links, a b ., six batches, --recover over overlapping paths and --expect all behave as the criteria and the docs say. Mutation run repeated: 45 mutants, 30 caught, 10 unviable, 5 missed, one of them equivalent and four in older lines of build_walker, now a criterion of TASK-4YG7KP4Q. The added cost is real and small: --search over 20000 files took 58 to 63 ms at the median, against 46 to 51.

## History

- DBD6R9AYRF14 2026-12-26T11:52:32Z claude: Moved review -> done: Accepted: all four criteria hold, compared by hand with the installed build
- F5PFMKWE9Y62 2026-12-26T11:52:32Z claude: Added note
- K23HCE2JMQKZ 2026-12-26T11:49:51Z recast-build: Moved in_progress -> review
- MHR1XA2YN61F 2026-12-26T11:49:51Z recast-build: Added note
- KH2F7VD4XC5R 2026-12-26T11:49:51Z recast-build: Checked AC-4
- TNQJWRRWSPP6 2026-12-26T11:49:51Z recast-build: Checked AC-3
- R6KQE46G4T3S 2026-12-26T11:49:50Z recast-build: Checked AC-2
- J0R0180XCNFV 2026-12-26T11:49:50Z recast-build: Checked AC-1
- 0KX4AM7TJNZ5 2026-12-26T11:37:47Z recast-build: Moved todo -> in_progress
- YX1SZ5V14RV7 2026-12-26T11:37:47Z recast-build: Assigned to recast-build
- 5JJCVH0QVQG7 2026-12-26T11:18:19Z claude: Added AC-4
- MWYW6Y9W0S32 2026-12-26T11:18:19Z claude: Added AC-3
- KMRZX1CN6P96 2026-12-26T11:08:12Z claude: Created
