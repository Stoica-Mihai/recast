---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-VD8PD08B
story: STORY-ATQG10EF
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "8V2HXV3FGQ4Y"
created: "2026-12-26T18:01:37Z"
updated: "2026-12-26T18:13:50Z"
fingerprint: "sha256:8423a454e533a44d417d080b4ac42f044198175820241f9c5f77043e24658c7f"
---

# Remove --recover

## Description

<!-- task:description:start -->
The owner decided on 2026-12-26: recovery goes, in the CLI, the MCP server and the engine. An apply that fails still undoes itself. One that is killed leaves the originals beside their files as .NAME.recast.bak.NUMBER, and a person moves them back. No other command deletes them.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: --recover, recast_recover and recover_sweep are gone from the code, the help, the docs and the MCP instructions, and the changelog marks it as breaking.
  - Evidence: recast-build 2026-12-26T18:12:50Z
<!-- task:evidence:start -->
Commit bd12024. Removed: the flag, the tool, recover_sweep, RecoverySummary, Remedy::Recover and their tests. The changelog has it under Removed as breaking. Seen failing before the change: every_error_is_one_json_line_with_json_and_plain_text_without (--recover is an unexpected argument, exit 2) and handshake_succeeds_and_every_tool_is_advertised (six tools). A search of the crates, docs/src, README and PLAN for recover finds only that test and one comment about agents. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->
- [x] AC-2: safety.md says in a few lines what a killed apply leaves and how to put a file back by hand. The messages that pointed to recovery say that instead.
  - Evidence: recast-build 2026-12-26T18:12:50Z
<!-- task:evidence:start -->
Commit bd12024, safety.md section 5. apply_leftover has no remedy and says for a backup: to put the original back, move it to a.txt; for a temp file: it can be deleted once no apply is running. Seen failing before the change: a_leftover_that_is_named_is_refused_and_says_what_to_do_with_it, a_name_that_only_looks_like_a_leftover_is_an_ordinary_file, every_mcp_tool_that_reads_files_passes_over_the_leftovers_of_an_apply. The find command on the page was run on a folder with a backup and a temp file and named both. Not run: an apply that is really killed. just check on 880aef1, clean tree: exit 0, 3005 passed and 0 failed over all its test runs.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- 8V2HXV3FGQ4Y 2026-12-26T18:13:50Z claude: Moved review -> done: Accepted: the whole change was read, every criterion has evidence, and the release build was tried once on each.
- PHSF2T67Z8ER 2026-12-26T18:12:51Z recast-build: Moved in_progress -> review
- 9A5H31MMD793 2026-12-26T18:12:50Z recast-build: Checked AC-2
- R6T5CV7FFZ3D 2026-12-26T18:12:50Z recast-build: Checked AC-1
- 876MSM6D6DTG 2026-12-26T18:03:53Z recast-build: Moved todo -> in_progress
- N326TNSNP2SX 2026-12-26T18:01:37Z claude: Created
