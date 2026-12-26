---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2E19T80M
story: STORY-B31KS26R
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "ZQHV5ZRE4KJW"
created: "2026-12-26T19:40:10Z"
updated: "2026-12-26T19:40:10Z"
fingerprint: "sha256:fb5305f49c59bb3984db8c3257504e32bc11431d52a8184f769fe50a68839411"
---

# Skip just check on code that already passed

## Description

<!-- task:description:start -->
The builder and the reviewer have both run the full check again on code that had passed. A rule and a note did not stop it. The owner asked for this on 2026-12-26. The result is kept in the common git folder, which every worktree shares and which is never pushed.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: After just check passed, a second run on the same code runs no step, says that it already passed on this code and when, and exits 0. This also holds in another worktree of the repository, and after a commit that changes only documents or the board.
- [ ] AC-2: A changed, added or deleted file that is code runs every step, also when it is not committed or not tracked yet. Files that are compiled in, such as the MCP descriptions, snapshots, the justfile, the scripts, the manifests, the lock file and the toolchain file count as code. A run that failed or was stopped records nothing.
- [ ] AC-3: just check --force runs every step. On GitHub nothing is skipped.

## Removed criteria

## Notes

## History

- ZQHV5ZRE4KJW 2026-12-26T19:40:10Z claude: Created
