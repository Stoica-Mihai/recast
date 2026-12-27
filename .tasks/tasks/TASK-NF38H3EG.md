---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NF38H3EG
story: STORY-RPETQ6CQ
sprint: null
status: cancelled
priority: P3
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "B8YBNM89S5CE"
created: "2026-12-26T11:18:16Z"
updated: "2026-12-27T09:24:51Z"
fingerprint: "sha256:b30e16b70575fa3a35c5567255593c4b80ddae7d72ff35ca104bc1c6e29888c4"
---

# Take back the last apply

## Description

<!-- task:description:start -->
Backups are deleted after a successful apply, and git checkout would also discard other unsaved work in the same files. The owner decided on 2026-12-26: undo covers the last run only, and refuses if a file has changed since. It is one step back and not a history, so it stays within the non-goal in PLAN.md.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Undo restores every file of the last apply byte for byte. It refuses and writes nothing if one of them has changed since.
- [ ] AC-2: What is kept for undo has a stated place and a limit, and is not in the working tree.
- [ ] AC-3: Only the last apply can be undone. A second undo in a row, and an undo with nothing to take back, are errors that say so.
- [ ] AC-4: The non-goal in PLAN.md names this one step as the exception.

## Removed criteria

## Notes

- 2026-12-26T11:22:02Z claude: Prior art, read in the source on 2026-12-26: repren undoes text edits from .orig files beside each changed file, and compares only timestamps, so by its code an edit made after the run is overwritten. Compare content hashes instead. rnr and f2 undo file renames only. No undo was found in sd, fastmod, ast-grep, comby, ruplacer, amber, sad, scooter or nomino.

## History

- B8YBNM89S5CE 2026-12-27T09:24:51Z claude: Moved todo -> cancelled: recast is retired, see TASK-5QC3YYDX. The owner cancelled the open tasks on 2026-12-27.
- XRA99GZFND39 2026-12-26T18:01:37Z claude: Edited blockers
- X3STPW321YZ5 2026-12-26T11:22:02Z claude: Added note
- 5QP2RT1YY3KM 2026-12-26T11:22:02Z claude: Added AC-4
- A16WKT8VQGXF 2026-12-26T11:22:02Z claude: Added AC-3
- ZHSWHCW6SHHY 2026-12-26T11:22:02Z claude: Edited description
- M3VBE5QV4BXQ 2026-12-26T11:18:16Z claude: Created
