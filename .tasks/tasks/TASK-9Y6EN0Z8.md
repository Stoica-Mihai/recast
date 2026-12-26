---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-9Y6EN0Z8
story: STORY-5P1FX6K7
sprint: null
status: todo
priority: P2
assignee: null
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "9ZZMTEJXAJ53"
created: "2026-12-26T14:29:26Z"
updated: "2026-12-26T14:29:26Z"
fingerprint: "sha256:3b840f718344646a02b88da6daf2660969ea3c99982a4709d4ea2131d3fe16a3"
---

# Upgrade rmcp to 3.x

## Description

<!-- task:description:start -->
rmcp 1.7.0 has RUSTSEC-2026-0462, fixed from 3.9.0. It is only in the Streamable HTTP clients, which are not built, so deny.toml ignores it and forbids their two features.
<!-- task:description:end -->

## Acceptance criteria

- [ ] AC-1: The latest 3.x release at that time is used, and the ignore entry in deny.toml is gone.
- [ ] AC-2: The stdio tests pass with no change to what a client sees, or each difference is named in the changelog, including the protocol version we announce.

## Removed criteria

## Notes

## History

- 9ZZMTEJXAJ53 2026-12-26T14:29:26Z recast-build: Created
