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
revision: "5JJCVH0QVQG7"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:18:19Z"
fingerprint: "sha256:4064b53845c613ffb824c8a03900a0ae16b5807ecdd558659983066b2f831755"
---

# Handle a file once when paths overlap

## Description

<!-- task:description:start -->
Files are told apart by how their path is spelled. Scanning both . and src rewrites a file twice and doubles the match count. In a batch, two rules that disagree about one file are not reported, and the second overwrites the first with exit 0.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Roots . and src, src twice, and src with an absolute path to it each count a file and its matches once.
- [ ] AC-2: A batch whose scopes are . and src, with different new names for one identifier, is refused as batch_conflict and writes nothing. The same renames deduplicate.
- [ ] AC-3: recast --rename Foo=Bar a b . scans the whole folder. Today a typed . after two paths is dropped, so other files are missed with exit 0. Without any path the default is still the current folder.
- [ ] AC-4: When two batch rules claim partly overlapping text, such as a-b and b-c in a-b-c, the error names both rules, numbered from 1. Today it says rule 0.

## Removed criteria

## Notes

## History

- 5JJCVH0QVQG7 2026-12-26T11:18:19Z claude: Added AC-4
- MWYW6Y9W0S32 2026-12-26T11:18:19Z claude: Added AC-3
- KMRZX1CN6P96 2026-12-26T11:08:12Z claude: Created
