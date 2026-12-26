---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-9Y6EN0Z8
story: STORY-5P1FX6K7
sprint: null
status: review
priority: P2
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "QXN4VCC3JR57"
created: "2026-12-26T14:29:26Z"
updated: "2026-12-26T20:35:21Z"
fingerprint: "sha256:110fff769d5d11005cdfb4eed234069303c8e3baa2f683ed36d295fea1cf6d5a"
---

# Upgrade rmcp to 3.x

## Description

<!-- task:description:start -->
rmcp 1.7.0 has RUSTSEC-2026-0462, fixed from 3.9.0. It is only in the Streamable HTTP clients, which are not built, so deny.toml ignores it and forbids their two features.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: The latest 3.x release at that time is used, and the ignore entry in deny.toml is gone.
  - Evidence: recast-build 2026-12-26T20:35:21Z
<!-- task:evidence:start -->
e7dd94e. Cargo.lock holds rmcp and rmcp-macros 3.17.0, the latest release on 2026-12-26. The ignore entry and the bans.features block for the two client features are gone from deny.toml, and cargo deny check prints advisories ok, bans ok, licenses ok, sources ok. rmcp 3.17.0 asks for Rust 1.88, so rust-version stays 1.89. just check on 78f48db: exit 0, 577 tests passed with all features, 0 failed.
<!-- task:evidence:end -->
- [x] AC-2: The stdio tests pass with no change to what a client sees, or each difference is named in the changelog, including the protocol version we announce.
  - Evidence: recast-build 2026-12-26T20:35:21Z
<!-- task:evidence:start -->
e7dd94e. The answers of the old and the new server were compared for initialize with six versions, tools/list, a good call, refused calls, an unknown tool and method, and a first message without a handshake. The changelog names each difference: the protocol version, clients on 2026-07-28, resources/list and prompts/list, the title of the schemas, the first message. New tests, seen failing with the version pinned to 2025-03-26: a_client_gets_the_protocol_version_it_asks_for_or_the_newest_with_a_handshake, a_client_without_a_handshake_can_call_a_tool. No older stdio test changed what it expects. just check on 78f48db: exit 0, 577 tests passed with all features, 0 failed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

## History

- QXN4VCC3JR57 2026-12-26T20:35:21Z recast-build: Moved in_progress -> review
- Z3X55E1FAB9S 2026-12-26T20:35:21Z recast-build: Checked AC-2
- TMQ73P0ZE1T7 2026-12-26T20:35:21Z recast-build: Checked AC-1
- WN50BGQ30085 2026-12-26T20:13:08Z recast-build: Moved todo -> in_progress
- 9ZZMTEJXAJ53 2026-12-26T14:29:26Z recast-build: Created
