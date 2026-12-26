---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NMTA2RQE
story: STORY-ATQG10EF
sprint: null
status: cancelled
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "9FGBBT7EGAEA"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T18:01:36Z"
fingerprint: "sha256:1b780468a98a42a15061af9e75b8b16709a0dc1041bbd7a006395a7faf272147"
---

# Recover the whole apply, not one file at a time

## Description

<!-- task:description:start -->
After a crash between two files, --recover keeps the new first file and the old second file, deletes the first backup and exits 0. The tree is then neither the old nor the new one. The owner decided on 2026-12-26: recovery puts the old text back, and keeps the new text only when every file already had it. The journal is a hidden file .recast.journal.<number> in every folder in which the apply changes a file.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: After a crash at every step between staging and cleanup, --recover ends with every file old or every file new, and says which.
- [ ] AC-2: A backup is never deleted while another file of the same apply is unfinished.
- [ ] AC-3: Leftovers without a journal, from an older version, are reported and their backups are kept.
- [ ] AC-4: recast --recover --json prints one JSON line on stdout for success as well. Today it prints text on stderr and nothing on stdout.
- [ ] AC-5: Until a crashed apply is recovered, the next apply that meets its journal is refused with an error of its own that points to recovery, through the CLI and MCP. Previews and searches still run.
- [ ] AC-6: Recovery over one folder of the apply restores its files in every other folder too, also in a second checkout, and names each. A file edited after the crash is left alone and named with its backup, and the exit code is 3.
- [ ] AC-7: No walk lists a temp file, a backup or a journal as an ordinary file, also with --hidden, --no-ignore or a glob that matches it. Today an apply with --hidden after a crash rewrites the text in the backups. Named as a path by itself, such a file is refused.
- [ ] AC-8: An apply that works without a journal works with one: a top folder that may not be written, two folders with only / in common, and two checkouts in one run.

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: Proposed design: write a journal before the first rename that lists every target, temp file and backup. --verify and undo would build on it.

## History

- 9FGBBT7EGAEA 2026-12-26T18:01:36Z claude: Moved in_progress -> cancelled: The owner decided on 2026-12-26 to drop recovery from recast: more than 1600 applies in the session logs, and none was ever recovered. It costs too much for that. The journal was never on main.
- EHGWYMWKY7SN 2026-12-26T15:49:42Z recast-build: Moved todo -> in_progress
- V9JA8156ZVPP 2026-12-26T15:37:33Z claude: Added AC-8
- 6ZJJV004APFJ 2026-12-26T15:37:33Z claude: Added AC-7
- 3DVDVQ8AGHER 2026-12-26T15:37:33Z claude: Added AC-6
- K9HNF6SEBZY6 2026-12-26T15:37:33Z claude: Added AC-5
- 20QX3H6VAYTX 2026-12-26T15:37:33Z claude: Edited description
- PB9TD0VZ87RX 2026-12-26T12:17:52Z claude: Added AC-4
- 25BQQ4G3XK2V 2026-12-26T11:18:19Z claude: Added note
- 7MX1VRY1DN0Q 2026-12-26T11:08:12Z claude: Created
