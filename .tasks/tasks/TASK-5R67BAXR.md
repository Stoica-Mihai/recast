---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5R67BAXR
story: STORY-RPETQ6CQ
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "FVPDZH5VNEDX"
created: "2026-12-27T09:02:09Z"
updated: "2026-12-27T09:02:09Z"
fingerprint: "sha256:6f80bf862cb2be06ac2ce0b761d4f32ad284e8f9e0f7251205835e00e6f1909f"
---

# Do not repeat a diff that was approved

## Description

<!-- task:description:start -->
recast_apply returns the diff that recast_preview has returned before. In a trial on 2026-12-27 that was 33,882 characters twice in one session, and every later turn reads both again. An apply with expect has the digest of a plan whose report the caller has had. An apply without expect may be the first sight of the change, so it keeps its diffs. The owner asked for this on 2026-12-27.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: An apply with a matching expect lists each file with its path and match count and without diff, in every MCP tool that applies and with --json --apply --expect. An apply without expect, and every preview, are as before.
- [ ] AC-2: A limit for the diffs that the caller sets, max_diff_bytes or --max-diff-bytes, brings them back in an apply with expect. diffs_truncated is true only if a limit cut a diff.
- [ ] AC-3: json-schema.md and the changelog say when diff is absent, and the report of an apply with expect over 90 changed lines is under 4 KB over MCP.

## Removed criteria

## Notes

## History

- FVPDZH5VNEDX 2026-12-27T09:02:09Z claude: Created
