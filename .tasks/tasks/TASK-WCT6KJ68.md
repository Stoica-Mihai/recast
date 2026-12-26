---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-WCT6KJ68
story: STORY-TRZS02RT
sprint: null
status: done
priority: P3
assignee: recast-build
blocked_by: [TASK-5REN2DVQ]
tags: []
waiting_on: null
commits: []
revision: "N4CRY55EK1TR"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T20:56:00Z"
fingerprint: "sha256:d8b9193201f065b711f1d922280b104e7897f12a4092bdc9606980e030dab08d"
---

# Keep code to ASCII

## Description

<!-- task:description:start -->
25 Rust files hold other characters, mostly dashes and arrows in comments. Text the program shows and test data may need them.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The full check fails on a character outside ASCII in code and names the file and line. Each exception is listed with its reason.
  - Evidence: recast-build 2026-12-26T20:55:33Z
<!-- task:evidence:start -->
Commit b604108. just text, a step of just check and a job in CI, runs scripts/text-rules.sh. Planted files with an accented letter and a dash, and with a byte that is not UTF-8, each gave exit 1 with file and line; the second was missed in a UTF-8 locale until the script set LC_ALL=C. Plants removed. One exception, with its reason in the script: the file that proptest writes. Markdown and the board are not code. The CI job has not run yet: it needs a push. Full check on b604108: just check exit 0 in 2m22s, 582 tests passed and 0 failed with every feature, and the feature sets passed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- N4CRY55EK1TR 2026-12-26T20:56:00Z claude: Moved review -> done: Accepted: read the whole change, tried structural mode and the MCP errors on a release build, and the recorded full check passed on the last code commit
- H1JT6K0158FV 2026-12-26T20:55:33Z recast-build: Moved in_progress -> review
- 0Q5C6PF60XX5 2026-12-26T20:55:33Z recast-build: Checked AC-1
- ECTDQYRQKK3Z 2026-12-26T20:55:33Z recast-build: Moved todo -> in_progress
- A9PW244CK16S 2026-12-26T11:09:11Z claude: Created
