---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-FFGDTF5W
story: STORY-TRZS02RT
sprint: null
status: done
priority: P3
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "YJ743JFPXK7T"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T20:56:00Z"
fingerprint: "sha256:e3defd954f8fb6c0b27f453374f102e4b5c996fe77eba293c2593d9dea16898d"
---

# Silence lints with expect and a reason

## Description

<!-- task:description:start -->
24 allow attributes silence lints, most of them for unwrap in tests.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: No allow attribute is left. Each expect gives its reason, or the lint setting for tests makes it unnecessary. A lint refuses a new allow.
  - Evidence: recast-build 2026-12-26T20:55:33Z
<!-- task:evidence:start -->
Commit 4631494. No allow attribute is left: 20 of 21 are an expect with a reason, and the code that needed the last lint is rewritten. clippy::allow_attributes and allow_attributes_without_reason refuse a new one: a planted #[allow(..., reason)] on an item gave exit 101. A planted #![allow(..., reason)] for a file passed clippy 1.101.0, so scripts/text-rules.sh refuses that form: exit 1 with file and line. Plants removed. Full check on b604108: just check exit 0 in 2m22s, 582 tests passed and 0 failed with every feature, and the feature sets passed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- YJ743JFPXK7T 2026-12-26T20:56:00Z claude: Moved review -> done: Accepted: read the whole change, tried structural mode and the MCP errors on a release build, and the recorded full check passed on the last code commit
- NMMAZH56E7ME 2026-12-26T20:55:33Z recast-build: Moved in_progress -> review
- N26RTTBZ6V1W 2026-12-26T20:55:33Z recast-build: Checked AC-1
- BWS3CCBKM9TX 2026-12-26T20:55:33Z recast-build: Moved todo -> in_progress
- GKMGK9AXT6BH 2026-12-26T11:09:11Z claude: Created
