---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2E19T80M
story: STORY-B31KS26R
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "D6C4XY8EBK9S"
created: "2026-12-26T19:40:10Z"
updated: "2026-12-26T19:46:45Z"
fingerprint: "sha256:ab3739cb15a605e1f0a8e9bc116ca192c276dedc272ab0c4082ded39ebc1f215"
---

# Skip just check on code that already passed

## Description

<!-- task:description:start -->
The builder and the reviewer have both run the full check again on code that had passed. A rule and a note did not stop it. The owner asked for this on 2026-12-26. The result is kept in the common git folder, which every worktree shares and which is never pushed.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: After just check passed, a second run on the same code runs no step, says that it already passed on this code and when, and exits 0. This also holds in another worktree of the repository, and after a commit that changes only documents or the board.
  - Evidence: recast-build 2026-12-26T19:46:27Z
<!-- task:evidence:start -->
acf8875. a_check_that_passed_is_skipped_on_the_same_code: the same code, a commit that changes only documents and the board, and a second worktree. Seen failing before the script existed: every step ran again. just check on acf8875: exit 0 in 2m22s, 569 tests passed with all features, 0 failed. A second just check on it ran no step, exit 0 in 0.03s: already passed on this code on 2026-12-26 at 21:46.
<!-- task:evidence:end -->
- [x] AC-2: A changed, added or deleted file that is code runs every step, also when it is not committed or not tracked yet. Files that are compiled in, such as the MCP descriptions, snapshots, the justfile, the scripts, the manifests, the lock file and the toolchain file count as code. A run that failed or was stopped records nothing.
  - Evidence: recast-build 2026-12-26T19:46:27Z
<!-- task:evidence:start -->
acf8875. a_change_to_any_file_that_is_code_runs_every_step: eight changed files of the types named, one added and not tracked, one deleted. Seen failing with every *.md file left out: the MCP description ran nothing. a_check_that_did_not_pass_on_one_state_of_the_code_is_not_recorded: a failed step, a step stopped by the time limit, an edit during the run. Seen failing with the status of the steps ignored, and with the second hash left out. just check on acf8875: exit 0 in 2m22s, 569 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-3: just check --force runs every step. On GitHub nothing is skipped.
  - Evidence: recast-build 2026-12-26T19:46:27Z
<!-- task:evidence:start -->
acf8875. force_and_ci_run_every_step_on_code_that_passed. Seen failing before the script existed, with CI ignored, and with the old record kept when a forced run fails. The CI jobs call the single steps, which never skip. just check on acf8875: exit 0 in 2m22s, 569 tests passed with all features, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- D6C4XY8EBK9S 2026-12-26T19:46:45Z claude: Moved review -> done: Accepted: read the whole change, and just check in the review worktree skipped on the pass that the builder recorded in the main checkout
- XGQ7Z1GJF5NV 2026-12-26T19:46:27Z recast-build: Moved in_progress -> review
- TR5QWNYM9TJ9 2026-12-26T19:46:27Z recast-build: Checked AC-3
- SR424N8AFW9Q 2026-12-26T19:46:27Z recast-build: Checked AC-2
- 6SJJHB61T9WF 2026-12-26T19:46:27Z recast-build: Checked AC-1
- K5P4M782XWA2 2026-12-26T19:41:55Z recast-build: Moved todo -> in_progress
- ZQHV5ZRE4KJW 2026-12-26T19:40:10Z claude: Created
