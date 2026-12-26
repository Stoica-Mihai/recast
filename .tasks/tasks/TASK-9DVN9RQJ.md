---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-9DVN9RQJ
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "AGYEG9069ZY9"
created: "2026-12-26T20:37:24Z"
updated: "2026-12-26T20:56:00Z"
fingerprint: "sha256:2d25dc688af49d37a9730b766a0093f4769b5324144d10440a29508c91009524"
---

# Show an agent the type of an error

## Description

<!-- task:description:start -->
The kind and the remedies of an MCP error are in its data field. Claude Code passes only the message on to the model: of 206 recast errors in session logs up to 2026-12-26, none showed a kind. The server's instructions tell the agent what to do for each kind, so it has to guess which one it has.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The message of every MCP error starts with its kind, such as recast: locked: ..., also for wrong arguments. The data field stays as it is, and the messages of the command do not change.
  - Evidence: recast-build 2026-12-26T20:55:28Z
<!-- task:evidence:start -->
Commit 56a0364. mcp_error in server.rs builds every error of the tools, the wrong arguments too. error_of in stdio.rs now requires each message to start with "recast: <type>: " and the data to be as before; 25 tests failed on it before the fix. An unknown tool or method is refused by rmcp and has no type of ours. Code +19 -4. Full check on b604108: just check exit 0 in 2m22s, 582 tests passed and 0 failed with every feature, and the feature sets passed.
<!-- task:evidence:end -->
- [x] AC-2: The instructions say that an error starts with its kind, and name no field that only the data has: near_misses, not_restored, backup and remedies are described as the message words them.
  - Evidence: recast-build 2026-12-26T20:55:28Z
<!-- task:evidence:start -->
Commit 56a0364. the_instructions_name_only_what_a_message_shows_and_take_at_most_2048_bytes failed before the change (2170 bytes, and the fields were named) and passes now. Measured on the running server: instructions 2028 bytes, tool list 13389 of 13400 after the next task. The limit of 2048 is my choice; why a client would cut there is not checked.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- AGYEG9069ZY9 2026-12-26T20:56:00Z claude: Moved review -> done: Accepted: read the whole change, tried structural mode and the MCP errors on a release build, and the recorded full check passed on the last code commit
- E8PGXWH4VV53 2026-12-26T20:55:29Z recast-build: Moved in_progress -> review
- 8SRC6NGPMJVE 2026-12-26T20:55:28Z recast-build: Checked AC-2
- 9PJ6C24S1PKE 2026-12-26T20:55:28Z recast-build: Checked AC-1
- RYRMBW45A0VP 2026-12-26T20:37:55Z recast-build: Moved todo -> in_progress
- AJVC3765HCP6 2026-12-26T20:37:24Z claude: Created
