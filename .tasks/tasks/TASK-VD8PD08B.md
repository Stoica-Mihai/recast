---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-VD8PD08B
story: STORY-ATQG10EF
sprint: null
status: in_progress
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "876MSM6D6DTG"
created: "2026-12-26T18:01:37Z"
updated: "2026-12-26T18:03:53Z"
fingerprint: "sha256:175c836ca438d8e9749b25af57a874708b991442adfb95d7dee80fcdc389700c"
---

# Remove --recover

## Description

<!-- task:description:start -->
The owner decided on 2026-12-26: recovery goes, in the CLI, the MCP server and the engine. An apply that fails still undoes itself. One that is killed leaves the originals beside their files as .NAME.recast.bak.NUMBER, and a person moves them back. No other command deletes them.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: --recover, recast_recover and recover_sweep are gone from the code, the help, the docs and the MCP instructions, and the changelog marks it as breaking.
- [ ] AC-2: safety.md says in a few lines what a killed apply leaves and how to put a file back by hand. The messages that pointed to recovery say that instead.

## Removed criteria

## Notes

## History

- 876MSM6D6DTG 2026-12-26T18:03:53Z recast-build: Moved todo -> in_progress
- N326TNSNP2SX 2026-12-26T18:01:37Z claude: Created
