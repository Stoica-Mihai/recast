---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-SWP3E3YX
story: STORY-ATQG10EF
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "8T6Q2DN8FWGE"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:6b03f8d6831a84c8f2eb979e493943cf1b588f327a84df1ca6038df9f8f90b82"
---

# Keep links and attributes when a file is replaced

## Description

<!-- task:description:start -->
An apply on a symlink named on the command line replaces the link with a file and leaves its target unchanged. A hard link is split into two different files. Extended attributes are lost.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A named symlink is resolved, so its target is rewritten and the link stays a link, or it is refused with a message that names it.
- [ ] AC-2: A file with more than one hard link is refused unless the caller allows it.
- [ ] AC-3: Extended attributes survive an apply.

## Removed criteria

## Notes

## History

- 8T6Q2DN8FWGE 2026-12-26T11:08:12Z claude: Created
