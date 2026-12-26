---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-4YG7KP4Q
story: STORY-YMT98SAZ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "WY65DSDZJJE4"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:52:32Z"
fingerprint: "sha256:8c2a02e93d478454126906533dc1891ca955b9a6e61fc7daba0026c799b20e45"
---

# Report skipped files instead of hiding them or stopping

## Description

<!-- task:description:start -->
Files that are not UTF-8 are skipped in silence, so a rename can look complete when it is not. One binary over 10 MiB, one unreadable folder, or more than 1000 scanned files stops the whole run.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: Latin-1, UTF-16, oversized and unreadable entries are listed as skipped, each with a reason, in text and JSON. The rest of the run goes on.
- [ ] AC-2: A strict option stops on a skipped file, as today.
- [ ] AC-3: --max-files limits the files that would change. Scanning 1001 files with one match works.
- [ ] AC-4: Tests show that hidden files and files named in .ignore, in .git/info/exclude and in the global gitignore are left out by default, and that --hidden and --no-ignore bring them back. Today, switching any of these four off in build_walker fails no test.

## Removed criteria

## Notes

## History

- WY65DSDZJJE4 2026-12-26T11:52:32Z claude: Added AC-4
- FC5HW4MD4E5K 2026-12-26T11:08:12Z claude: Created
