---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NF38H3EG
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-NMTA2RQE]
tags: []
waiting_on: null
commits: []
revision: "M3VBE5QV4BXQ"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-26T11:18:16Z"
fingerprint: "sha256:5a0ba9988cc9959bcb48fcb8e3dbe02550ce9569461b3ba1ff0dec4f29b9192f"
---

# Take back the last apply

## Description

<!-- task:description:start -->
Backups are deleted after a successful apply, and git checkout would also discard other unsaved work in the same files. Before building, ask the owner whether this fits the non-goal in PLAN.md that atomicity is per invocation and not across time.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Undo restores every file of the last apply byte for byte. It refuses and writes nothing if one of them has changed since.
- [ ] AC-2: What is kept for undo has a stated place and a limit, and is not in the working tree.

## Removed criteria

## Notes

## History

- M3VBE5QV4BXQ 2026-12-26T11:18:16Z claude: Created
