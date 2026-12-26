---
# CLI-MANAGED FILE — DO NOT EDIT DIRECTLY.
# Use the task CLI for all modifications.
# Report discrepancies instead of correcting this file.
format_version: 2
id: TASK-5REN2DVQ
story: STORY-TRZS02RT
sprint: null
status: review
priority: P1
assignee: recast-build
blocked_by: []
tags: []
waiting_on: null
commits: []
revision: "ZBFS7HJ2NXXF"
created: "2026-12-26T11:09:11Z"
updated: "2026-12-26T11:37:20Z"
fingerprint: "sha256:101f107b454213bd98830a4fbe649a10edafc02d99c926838967e1ffd77d34df"
---

# Give the full check one command with a time limit

## Description

<!-- task:description:start -->
The full check is five separate cargo commands, none has a time limit, and the toolchain is not pinned. CI spells the same commands out a second time.
<!-- task:description:end -->

## Acceptance criteria

- [x] AC-1: just check runs formatting, clippy, every test, the docs and cargo deny, and stops itself at a time limit. just test-only FILTER does the same for some of the tests. A planted hanging test is stopped.
  - Evidence: recast-build 2026-12-26T11:34:08Z
<!-- task:evidence:start -->
Commit b323a6c. just check runs fmt, clippy, test, doc and deny, each under scripts/time-limit.sh (1200 seconds; just test-only 300). just check on b323a6c: exit 0, 375 tests passed, 0 failed; the tree was clean except for the untracked fuzz/Cargo.lock. A planted test that starts sleep 4243 and waits for it: just limit=20 check gave exit 124 after 20s with "time limit: stopped after 20 seconds: cargo test --workspace --all-features --no-fail-fast", just test_only_limit=15 test-only planted_hang gave exit 124 after 15s with the same kind of message, and ps showed no test process and no sleep left either time. The plant is removed. A command that ignores TERM is killed after 5 more seconds, and Ctrl-C and TERM stop the group too. The same trials, except Ctrl-C, passed on bash 3.2.57 in a container. Filters "a b", "it's", "say \"x\"" and "$HOME *" reach cargo unchanged.
<!-- task:evidence:end -->
- [x] AC-2: CI runs the same recipes, and rust-toolchain.toml pins the toolchain for both.
  - Evidence: recast-build 2026-12-26T11:34:08Z
<!-- task:evidence:start -->
Commit b323a6c. ci.yml runs just fmt, clippy, test, doc and deny; the deny job moved there from audit.yml. rust-toolchain.toml pins 1.101.0, which curl https://static.rust-lang.org/dist/channel-rust-stable.toml gives as the version of pkg.rust, dated 2026-12-24. rustup show active-toolchain names the file as the reason, and it wins over rustup default. In fuzz/, cargo --version gives 1.101.0, and nightly with RUSTUP_TOOLCHAIN=nightly, which fuzz.yml now sets. actionlint reports only one quoting hint, in a line of fuzz.yml this did not change. The workflows themselves have not run yet: they need a push.
<!-- task:evidence:end -->

## Removed criteria

## Notes

- 2026-12-26T11:34:08Z recast-build: AGENTS.md is not changed yet: it is the rules file for agents, so its owner is asked first. It still lists the five commands and names this task under "Where the shared rules do not hold".
- 2026-12-26T11:37:20Z claude: Code reviewed at b323a6c in a separate checkout. just check exits 0 in 25 s with 375 tests. Planted one at a time or together: bad formatting, a clippy lint, an unused variable in a test and a broken doc link each fail their step; a hanging test is stopped at the limit with exit 124 and no process is left. Open: the first CI run, macOS above all, and AGENTS.md, which waits for the owner.

## History

- ZBFS7HJ2NXXF 2026-12-26T11:37:20Z claude: Added note
- A7BY2ZHT51X4 2026-12-26T11:34:08Z recast-build: Moved in_progress -> review
- DCP52NY540JC 2026-12-26T11:34:08Z recast-build: Added note
- WHZF8NBR5118 2026-12-26T11:34:08Z recast-build: Checked AC-2
- EH8DJ3827YDH 2026-12-26T11:34:08Z recast-build: Checked AC-1
- 5RP084S7CFRZ 2026-12-26T11:28:03Z recast-build: Moved todo -> in_progress
- FH6BS997HCPF 2026-12-26T11:28:03Z recast-build: Assigned to recast-build
- KCBVA49982CT 2026-12-26T11:09:11Z claude: Created
