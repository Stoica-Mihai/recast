---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-2ZDA6G5K
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "KMRZX1CN6P96"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:8fd22852fecb8071635966820faab2c06476881ea4e3c3f5b0b49be7a72589f4"
---

# Handle a file once when paths overlap

## Description

<!-- task:description:start -->
Files are told apart by how their path is spelled. Scanning both . and src rewrites a file twice and doubles the match count. In a batch, two rules that disagree about one file are not reported, and the second overwrites the first with exit 0.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Roots . and src, src twice, and src with an absolute path to it each count a file and its matches once.
- [ ] AC-2: A batch whose scopes are . and src, with different new names for one identifier, is refused as batch_conflict and writes nothing. The same renames deduplicate.

## Removed criteria

## Notes

## History

- KMRZX1CN6P96 2026-12-26T11:08:12Z claude: Created
