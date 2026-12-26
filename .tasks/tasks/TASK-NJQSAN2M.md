---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-NJQSAN2M
story: STORY-V9G6WWPB
sprint: null
status: done
priority: P0
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "53NYABBY24SS"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:28:46Z"
fingerprint: "sha256:750f252932202eee24e2f5c8ab2c0116607555a8dfd098ba5f93abe6af0a325d"
---

# Refuse a replacement that names a group the pattern does not have

## Description

<!-- task:description:start -->
The regex crate reads $1_new as a group named 1_new and expands it to nothing, so the matched text is deleted with exit 0. The convergence probe reads the same template another way.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: $1_new, $1mod, $name and $9 are refused before any write when the pattern has no such group. The message names the reference, and for $1_new it suggests ${1}_new.
  - Evidence: recast-build 2026-12-26T11:21:40Z
<!-- task:evidence:start -->
Commit c815acc. CLI test a_reference_to_a_missing_group_is_refused_before_any_write runs --apply over several files with $1_new, $1mod, $name and $9, checks exit 3, the message and that the files are unchanged; before the fix it failed with "Unexpected return code, failed var == 3". Message for $1_new: "the replacement refers to `$1_new`, but the pattern has no such group; write `${1}_new` for a group followed by text, or `$$` for a dollar sign". Unit tests: a_reference_to_a_group_the_pattern_does_not_have_is_refused, the_refusal_suggests_braces_where_a_group_runs_into_text. Full check on c815acc: fmt, clippy, test, doc and deny all exit 0, 375 tests passed, 0 failed; the tree was clean except for the untracked fuzz/Cargo.lock.
<!-- task:evidence:end -->
- [x] AC-2: Expansion and the convergence probe use one parsed template. ${1}_new, a named group and $$ keep working.
  - Evidence: recast-build 2026-12-26T11:21:40Z
<!-- task:evidence:start -->
Commit c815acc. replacement.rs parses once; expand and is_convergent both read the result, and replacement_probe is gone. Property test a_template_expands_as_the_regex_crate_expands_it compares with regex 1.12.3 replace_all. dollar_signs_in_a_template_are_read_as_the_regex_crate_documents covers ${1}_new, a named group and $$. a_named_reference_does_not_count_as_text_in_the_convergence_probe failed before the fix. Eight deliberate breaks of replacement.rs each failed at least one test; the unchanged control passed. One million matches on --stdin, median of 7: template 309 ms before, 307 ms after; same output.
<!-- task:evidence:end -->
- [x] AC-3: The refusal has its own error type in JSON and over MCP.
  - Evidence: recast-build 2026-12-26T11:21:40Z
<!-- task:evidence:start -->
Commit c815acc. Error type unknown_group with empty remedies. Tests error_json_unknown_group (whole JSON line), a_reference_to_a_missing_group_has_its_own_json_error (CLI --json) and a_reference_to_a_missing_group_is_refused_over_the_wire (recast_preview and recast_apply over stdio, files unchanged, then ${1}_new applies). The last two failed before the fix.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:12:15Z claude: Handed out as one group with TASK-75R9AM0A, which is built first.
- 2026-12-26T11:26:59Z claude: Reviewed at c815acc. Behaviour accepted. Mutation run over replacement.rs, pattern.rs and rewrite.rs: 54 mutants, 44 caught, 6 did not compile, 1 looped until the memory limit stopped it, 3 missed. Two of the missed are CompiledPattern::replacement(), which nothing calls. The third is the trailing newline in unified_diff, which this task did not touch.
- 2026-12-26T11:28:00Z recast-build: Review points done in c496982: CompiledPattern::replacement(), Replacement::source() and its field are removed, the changelog names the removal, and replacement_tests.rs uses expect with a reason. Full check on c496982: fmt, clippy, test, doc and deny all exit 0, 375 tests passed, 0 failed; the tree was clean except for the untracked fuzz/Cargo.lock.
- 2026-12-26T11:28:41Z claude: Reviewed again at c496982 in a separate checkout: fmt, clippy, test, doc and deny exit 0, 375 tests passed. The change is only the two points asked for.

## History

- 53NYABBY24SS 2026-12-26T11:28:46Z claude: Moved review -> done: Accepted: all three criteria hold and both review points are done
- FJDGF9NQGX0K 2026-12-26T11:28:41Z claude: Added note
- PFD8R5V2V7BE 2026-12-26T11:28:03Z recast-build: Moved in_progress -> review
- CJWA1F2WJSNJ 2026-12-26T11:28:00Z recast-build: Added note
- 4FBAFEV5F2FS 2026-12-26T11:26:59Z claude: Moved review -> in_progress: Sent back for two points: remove CompiledPattern::replacement() and the source it keeps, and use expect with a reason in replacement_tests.rs
- 62JGVYMWVDNY 2026-12-26T11:26:59Z claude: Added note
- QP82ZGMZYJZ7 2026-12-26T11:21:40Z recast-build: Moved in_progress -> review
- A1P4J8YYT5FQ 2026-12-26T11:21:40Z recast-build: Checked AC-3
- QE2MES5CNWZC 2026-12-26T11:21:40Z recast-build: Checked AC-2
- PYGJNVYM0B5Y 2026-12-26T11:21:40Z recast-build: Checked AC-1
- 31CTRAQX6096 2026-12-26T11:15:51Z recast-build: Moved todo -> in_progress
- M3KE6R9F2JGZ 2026-12-26T11:15:50Z recast-build: Assigned to recast-build
- 7WWD0FR1XPE1 2026-12-26T11:12:15Z claude: Added note
- G0E8BB3X3EHG 2026-12-26T11:12:15Z claude: Edited blockers
- 86WP402EX034 2026-12-26T11:08:12Z claude: Created
