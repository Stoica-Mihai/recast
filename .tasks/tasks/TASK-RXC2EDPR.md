---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-RXC2EDPR
story: STORY-YMT98SAZ
sprint: null
status: done
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "N24HSKQ8AFN1"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T12:21:54Z"
fingerprint: "sha256:de5a823440c779e5cc91e951675b0611dc8a0063db94d5727b764fea837d3123"
---

# Print every --json error as JSON on stdout

## Description

<!-- task:description:start -->
A malformed batch file and an apply that fails in a read-only folder print plain text on stderr and nothing on stdout.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: Both cases, a missing script file and a malformed --rename print one JSON error line on stdout and exit 3.
  - Evidence: recast-build 2026-12-26T12:17:01Z
<!-- task:evidence:start -->
2d12ef9. every_error_is_one_json_line_with_json_and_plain_text_without runs 24 failing calls, the four of the criterion first, and asserts one JSON line, empty stderr, the error type, the exit code and the message; then the same calls without --json: text on stderr, empty stdout. It failed before the fix. The four exit 3. Text output of 24 failing calls was compared before and after: identical. clippy.toml refuses the untyped anyhow macros; putting one back made clippy fail.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T12:17:03Z recast-build: `just check` on 3ef762b, the last commit of the group: exit 0, 407 tests passed, 0 failed. Mutation testing of json.rs and failure.rs with all tests: 46 mutants, 34 caught, 12 unviable, 0 missed. Not checked: macOS.
- 2026-12-26T12:21:53Z claude: Reviewed at 3ef762b in a separate checkout. just check exits 0, 407 tests. Mutation run over json.rs and failure.rs repeated: 46 mutants, 34 caught, 12 unviable, 0 missed. By hand: nine failing --json calls each print one JSON line and nothing on stderr. An apply over a writable and a read-only folder fails, changes neither file and leaves no temp file.

## History

- N24HSKQ8AFN1 2026-12-26T12:21:54Z claude: Moved review -> done: Accepted: every criterion holds, checked by hand on the release build
- 05N8HEQ0D0WD 2026-12-26T12:21:53Z claude: Added note
- N9HYZ8W1WKK4 2026-12-26T12:17:04Z recast-build: Moved in_progress -> review
- 2V5HR3C6Z5G7 2026-12-26T12:17:03Z recast-build: Added note
- RSH7MZMCZ6TJ 2026-12-26T12:17:01Z recast-build: Checked AC-1
- PTTJEMVJD3S6 2026-12-26T12:08:49Z recast-build: Moved todo -> in_progress
- XFXPWRDD8JWW 2026-12-26T11:52:58Z recast-build: Assigned to recast-build
- SFVB6KQX8KEC 2026-12-26T11:08:12Z claude: Created
