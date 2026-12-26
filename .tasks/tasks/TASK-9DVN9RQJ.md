---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-9DVN9RQJ
story: STORY-V9G6WWPB
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "AJVC3765HCP6"
created: "2026-12-26T20:37:24Z"
updated: "2026-12-26T20:37:24Z"
fingerprint: "sha256:ffc4d71553328b327ebcee64331bca086679a15b2df973a80c1614ea0409773a"
---

# Show an agent the type of an error

## Description

<!-- task:description:start -->
The kind and the remedies of an MCP error are in its data field. Claude Code passes only the message on to the model: of 206 recast errors in session logs up to 2026-12-26, none showed a kind. The server's instructions tell the agent what to do for each kind, so it has to guess which one it has.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The message of every MCP error starts with its kind, such as recast: locked: ..., also for wrong arguments. The data field stays as it is, and the messages of the command do not change.
- [ ] AC-2: The instructions say that an error starts with its kind, and name no field that only the data has: near_misses, not_restored, backup and remedies are described as the message words them.

## Removed criteria

## Notes

## History

- AJVC3765HCP6 2026-12-26T20:37:24Z claude: Created
