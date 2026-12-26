---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-8XH1J35A
story: STORY-B31KS26R
sprint: null
status: done
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "9XGTP0SAKYSZ"
created: "2026-12-26T11:08:12Z"
updated: "2026-12-26T15:50:15Z"
fingerprint: "sha256:eccba4ac57eaf3069ce3da3a4a40f9dbf815142e97e7c740d83de77e1a829c58"
---

# Make every documented feature set compile

## Description

<!-- task:description:start -->
The install command in the README, --no-default-features --features lang-rust, does not compile. script alone and script with lang-go fail too.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: lang-rust, script, script with lang-go, and no features at all each compile and pass their tests.
  - Evidence: recast-build 2026-12-26T15:49:42Z
<!-- task:evidence:start -->
Commit c1f3810. just features tests recast-core and recast-cli with no feature, lang-rust, script, script with lang-go, lang-python with lang-ts, and script with lang-rust and lang-ts, warnings denied, and compiles each lang-* alone with its tests. It is a step of just check: exit 0 on c1f3810, 78 s, 540 tests with every feature and 2486 over these sets. Before: lang-rust and script with lang-go did not compile, script with lang-js did. The install from the README, cargo install with lang-rust only, was run into a scratch folder and the program used: a structural rename works, --script says which feature is missing. Tests for that: a_build_without_scripts_says_what_it_lacks, a_build_without_languages_says_what_it_lacks.
<!-- task:evidence:end -->
- [x] AC-2: CI builds these sets, and is shown failing when an import loses its feature gate.
  - Evidence: recast-build 2026-12-26T15:49:42Z
<!-- task:evidence:start -->
Commit c1f3810. The job features in ci.yml runs just features. The recipe was run on copies with a planted fault, and failed on each of 7: an import of the engine without its gate, one of the command, the languages listed by hand without go, the syntax guard without go, a module that only leaves unused functions, a test of lang-md without its gate, a test of the command without its gate. It passed on the copy without a fault. Not run: the job itself on GitHub, because nothing is pushed.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:18:19Z claude: tempfile and globset are normal dependencies of recast-core. tempfile is used only in tests and benches, globset only for the InvalidGlob error variant. Move or remove them with the feature work.
- 2026-12-26T15:49:42Z recast-build: tempfile was already a dev-dependency only. globset is used by the paths that are globs, so it stays. Found on the way: a build of recast-core with only lang-bash, lang-go, lang-json or lang-md had no syntax guard; every_language_in_the_build_has_the_syntax_guard holds it now.

## History

- 9XGTP0SAKYSZ 2026-12-26T15:50:15Z claude: Moved review -> done: Accepted: the whole change was read, both criteria have evidence, no fault found. The features job in CI is seen for the first time after the push.
- 74BRK9059K6R 2026-12-26T15:49:42Z recast-build: Moved in_progress -> review
- 7271EGNBQ6WZ 2026-12-26T15:49:42Z recast-build: Added note
- HSWVGESX16K6 2026-12-26T15:49:42Z recast-build: Checked AC-2
- EHJGFX5T9HD2 2026-12-26T15:49:42Z recast-build: Checked AC-1
- TZ4DZH35S57H 2026-12-26T15:49:42Z recast-build: Moved todo -> in_progress
- H98XENJ1289W 2026-12-26T11:18:19Z claude: Added note
- 0HC3N3V09HG2 2026-12-26T11:08:12Z claude: Created
