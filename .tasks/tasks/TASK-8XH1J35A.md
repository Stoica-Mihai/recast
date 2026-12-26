---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-8XH1J35A
story: STORY-B31KS26R
sprint: null
status: todo
priority: P1
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "H98XENJ1289W"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:18:19Z"
fingerprint: "sha256:05e50a7335fd3cc8600f219feb1d1b18ddcb1d708102d535ec94005f979cedbc"
---

# Make every documented feature set compile

## Description

<!-- task:description:start -->
The install command in the README, --no-default-features --features lang-rust, does not compile. script alone and script with lang-go fail too.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: lang-rust, script, script with lang-go, and no features at all each compile and pass their tests.
- [ ] AC-2: CI builds these sets, and is shown failing when an import loses its feature gate.

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: tempfile and globset are normal dependencies of recast-core. tempfile is used only in tests and benches, globset only for the InvalidGlob error variant. Move or remove them with the feature work.

## History

- H98XENJ1289W 2026-12-26T11:18:19Z claude: Added note
- 0HC3N3V09HG2 2026-12-26T11:08:12Z claude: Created
