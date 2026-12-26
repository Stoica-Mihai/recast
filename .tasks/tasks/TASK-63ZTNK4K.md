---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-63ZTNK4K
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "E8M3FC2B9EW2"
created: "2026-12-26T18:53:49Z"
updated: "2026-12-26T19:08:01Z"
fingerprint: "sha256:1e6430c44835ed579a15b1f9d48bd431f3bb6d0ff5b3c98f55915055a1872fbc"
---

# Name the rule or the name that matched nothing

## Description

<!-- task:description:start -->
A batch whose second rule has a typo exits 0 when the first one matches, and so does a rename of several names. Only the total is checked. A batch rule names its folders and has to match there. A rename map can be wide on purpose, so it gets a note.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: A batch rule that matches nothing ends the run before any write, and the error names the rule. at_least 0 allows it.
- [ ] AC-2: A rename that applied says which of its names matched nothing, in the text output, with --json and over MCP.
- [ ] AC-3: A --batch file with a key that a rule does not have is refused, and the error names the key and the rule.

## Removed criteria

## Notes

## History

- E8M3FC2B9EW2 2026-12-26T19:08:01Z claude: Added AC-3
- GPGB6YMRDS7J 2026-12-26T18:53:49Z claude: Created
