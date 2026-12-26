---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-PSXXAP1M
story: STORY-DJEMH89J
sprint: null
status: todo
priority: P3
assignee: null
blocked_by: [TASK-MY4Y1HVM]
tags: []
waiting_on: null
commits: []
revision: "3BHYR5VW5S8S"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:18:19Z"
fingerprint: "sha256:f23635049ccc9c1567c8cffb59427ef8ab53142e89f30ad25b3f85bd28e0842a"
---

# Match --ast patterns with ast-grep-core

## Description

<!-- task:description:start -->
The current matcher replaces whole JavaScript and Python files, drops pub, async and return types in Rust, and ignores operators. A prototype with ast-grep-core 0.51.4 in Cst mode fixed all three. It needs tree-sitter 0.27 and Rust 1.90. The session logs show no recast_structural calls, so this comes last.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: foo($A) changes only one-argument calls and never the rest of the file, $A + $B does not match a - b, and a function pattern without pub, async or a return type does not match a function that has them. Each is tested in every bundled language it applies to.
- [ ] AC-2: A pattern nested 8000 levels deep is refused and does not end the process.
- [ ] AC-3: --search and --include-leading-attrs work with --ast patterns, and the old matcher is gone.
- [ ] AC-4: The template change, where $$$ARGS leaves out the brackets, is in the changelog and the docs.

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: From the prototype with ast-grep-core and ast-grep-language 0.51.4: use Cst and not the default Smart, which matched an async JavaScript function with a plain pattern and dropped async, and dropped a comment inside a call. Cst skips harmless variants such as foo(4,), so report near misses.
- 2026-12-26T11:18:19Z claude: From the prototype: the tree-sitter 0.27 upgrade changed seven lines in structural.rs and all 350 tests passed before the matcher was swapped. Nesting of 2000 worked and 4000 overflowed the stack. Placeholder names must be uppercase. The binary grew from 13.3 to 13.4 MB. Bash, JSON and Markdown were not tried, and there is no full pass count after the swap.

## History

- 3BHYR5VW5S8S 2026-12-26T11:18:19Z claude: Added note
- 7EC0XFDXT8Y0 2026-12-26T11:18:19Z claude: Added note
- DYHXYDXJTPWW 2026-12-26T11:08:12Z claude: Created
