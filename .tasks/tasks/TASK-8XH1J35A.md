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
revision: "0HC3N3V09HG2"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T11:08:12Z"
fingerprint: "sha256:34439191593fc3caa45b440d6c730bd471490cfb8a670580f47224e719501163"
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

## History

- 0HC3N3V09HG2 2026-12-26T11:08:12Z claude: Created
