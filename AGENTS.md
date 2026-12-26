# recast: how work is done here

A command, an MCP server and a library that rewrite text across many files safely, in Rust. Coding
agents use it for mechanical edits, and people can too. It is not a formatter, a linter or a
refactoring tool that understands types.

This file holds rules only. Anything ordinary work would make false does not belong here: a
file list, a count, a version, what is built so far. Read that from the code and the board.

<!-- shared-rules:start. Languages: rust. Change these in the template, not here. -->

## Work

1. **Test first.** Write the test, watch it fail for the right reason, then write the least code
   that passes, then tidy up with the tests green. Where the code already exists, break it on
   purpose, see the test fail, and restore it. A test never seen failing proves nothing.
2. **A bug gets its test before its fix.** Fix the cause, for every place it shows, not the one
   line that was reported.
3. **The full check passes on the commit you hand over**, on a clean tree. While working, run
   only the tests the change touches. Run those, the gates and the lint once more before the full
   check, and start it only when they pass.
4. **Every claim has output behind it:** the command, the test's name, what it printed. What you
   did not check is listed as not checked. "Cannot happen" is a claim too.
5. **A fault you see in code the task touches, and do not fix, is named in the hand-over:** what
   goes wrong and how to see it. "None seen" is a valid answer. A suggestion made up to have one
   is not.
6. **Small gaps are filled, not asked about.** Pick the plain option and name it in the
   hand-over. A choice that changes how something behaves, or that a specification leaves open,
   is asked, with the question printed in full.
7. **A change lands whole.** It removes what it replaces in the same task. No compatibility
   layer, no second copy left for later. Only a released file format or schema is migrated.

## Tests

- **Tests are for code.** Nothing in the full check tests a document.
- **The expected value comes from the design or the specification**, never from running our own
  code. Our output is what is being tested.
- **Anything with an opposite is tested both ways:** on and off, left and right, set and reset.
  Test each limit from just below and at it, and the empty and the missing value.
- **Test what a fresh install does.** A test does not switch on something a user would not have,
  unless that is what it is about.
- **A test waits for what it asserts, never for a time.** A time limit is only there to stop a
  hang. To show that something did not happen, wait for an event that comes after it would have.
- **Every test run has a time limit**, set on the command so the system stops it, not you. The
  project's own test command has one built in. A run that hits the limit has failed: find the
  test that hangs, do not run it again with a longer limit.
- **Errors are asserted by their words.**
- **Work on a hot path is counted.** Code that runs per frame, event, row or byte has a test that
  counts its work, so the cost follows what changed.
- **A test is named for the behaviour, as a sentence.** One whose name starts with "every", "no"
  or "only" is a gate: it stops a class of mistake, fails in both directions, and its comment
  records the bug that caused it. Read that before you change it.
- **Tests touch nothing of the user's.** They make their own temporary folders, ports and
  processes, and stop only the processes they started, never every process of the same name.
- **A test may repeat its steps and its expected values.** It reads from top to bottom without a
  search. A helper or a fixture that several tests need has one home.

## Code

- **Each fact has one home.** Before writing a rule, a constant or a helper, look for the one that
  exists. Code that looks alike but changes for different reasons stays apart.
- **One concern per file.** If its job does not fit one short sentence, split it. Past 500 to 800
  lines and still growing is a warning, not a limit. A split is its own step and changes no test.
- **Use what the language and its libraries give you.** Before you work around a library, read its
  source at the version in the lock file, and name the file and line, or the command that showed it.
- **A dependency is added through the package manager**, at its latest release. Never write a
  version from memory. Commit the lock file.
- **Bad input is an error to report, never a crash.**
- **No error is thrown away.** Ignoring one, or putting a default in its place, needs a reason,
  named in the hand-over.
- **A message names what it is about.** "report.pdf could not be moved to Trash", not "It could
  not be moved".
- **Names use the ordinary programming word** for the thing, or the word this field already has for
  it: type, action, write, result, error. Not a rarer synonym: "type" and not "kind", "write" and
  not "deed", "result" and not "verdict". A word that is right in English but that no programmer
  would search for is the wrong name. No abbreviation a reader has to decode.
- **Names say what a thing is, never when it came:** no "new", "old", "legacy" or "v2".
- **A comment says what, in one line.** It says why only where the reader could not see it. No
  history, no task numbers, no story. A gate's comment is the exception.
- **ASCII only** in code, comments, docs, commit messages and on the board. The full check fails on
  any other character in code. Only text the program shows, and test data, may need more.
- **A warning fails the check, and is fixed, not silenced.** Where one must be silenced, it is for
  that one line, with the reason beside it.

## The board and git

- Work is on the project's task board, written only through the board's own command, never by hand.
- **Evidence is facts:** the command, test names, counts, the commit. Never a path to a file on
  this machine, because it will be gone.
- **The builder** builds one task or one group of small ones, commits each, records the evidence and
  moves it to review. It does not push or close.
- **The reviewer** reads the whole change and its evidence, breaks the code to see the new tests
  fail, and uses the program itself where a person would notice the change. It closes, pushes, files
  the faults that matter and hands out the next task or group.
- **A test is not run twice on the same code.** Where the builder's full check passed on it, the
  reviewer reads that result and the printed values, and does not repeat the run. They run tests on
  other code: with a fault planted, after a merge that brings in code, or with an input the evidence
  leaves out. Evidence that is missing or does not add up is run again.
- **Every fault is named, but only one that matters becomes a task, a criterion or a question:** one
  that ordinary use hits, one shown to lose data or leak a secret, however rare, or a test that
  passes or fails wrongly. Say how it was shown. Others get one line.
- **Small tasks that touch the same code go out and come back together**, at most five. The builder
  runs the full check once, on the last commit, and its result is the evidence for each of them.
  Each keeps its own commits and can be accepted or sent back alone. A large or risky task goes
  alone.
- **A question goes to whoever owns the answer.** Pass it on in full and word for word. You may add
  a leaning, but you do not answer for them. Work that depends on it is not merged until the answer
  is in. Who owns what is said below, under this project.
- **Each criterion names the input most likely to break it.**
- One concern per commit. Work lands on the main branch, never as a pull request.
- Never `--no-verify`. Never discard work in a shared checkout: no `reset`, `restore`, `stash` or
  `checkout` of files you did not change.

## Rust

- The edition is 2024 and the toolchain is pinned in `rust-toolchain.toml`.
- `unsafe` is forbidden. A crate that needs it says why below and keeps it in one module.
- No `unwrap`, `expect`, `panic!`, `todo!` or `dbg!` outside tests.
- `let _ =`, `.ok()` and an unused `_name` throw an error away. Each needs its reason.
- Libraries have typed errors, `anyhow` stays in the binary.
- A lint is silenced with `#[expect]` and a reason, never `#[allow]`.
- Dependencies are added with `cargo add`, not typed into `Cargo.toml`.
- `type` is a keyword, so say whose type it is: `entry_type`, `EntryType`. `kind` appears only where
  a library named it, as in `ErrorKind`.
- A gate's name starts with `every_`, `no_` or `only_`. No test name starts with `test_`.

<!-- shared-rules:end -->

## This project

Everything below is this repository's own.

### What it is checked against

- `PLAN.md` says what recast is for and what it will not become.
- The pages in `docs/src` say how it behaves, and `safety.md` there what it guarantees.
  `json-schema.md` settles what `--json` prints.
- Where one of them disagrees with another or with the code, neither wins on its own: say so in the
  hand-over, and the reviewer settles it or asks the owner.

### Commands

- `just check` is the full check, everything a change has to pass. It skips code that already passed,
  in any worktree, and says when that was. That line is evidence of the pass. `just check --force`
  runs it again. `just --list` shows its steps, and each one can be run alone. A step that takes too
  long is stopped and fails.
- `just test-only <filter>` runs some of the tests, and `just test-only -p <package> <filter>` those
  of one package. The packages are `recast-core`, `recast-cli` and `recast-mcp`.
- `fuzz/README.md` explains the fuzz targets. They are not part of the full check.

### Where things are

- `recast-core` is the engine. `recast-cli`, whose command is `recast`, and `recast-mcp` turn its
  results into flags and tools. Both depend on the engine and never on each other.
- Every way of rewriting builds a plan first, and only `apply_changes` writes files from it. The
  workspace lock is taken before planning.
- The task board is in `.tasks`, through the `task` command, which is not published. `task --help`
  explains it. Contributors without it can ignore the board.

### Who owns which answer

- How it behaves for a person or an agent, and what it is for: the owner.
- How the code is built or tested: the reviewer.

### Rules of its own

**The design**

- **No quiet failure.** A run that matched nothing, or a rewrite that would grow each time it runs,
  fails unless the caller said that is fine. Every feature is measured against this.
- **If `sd` already does it, it probably does not belong here.** No formatting, no linting, no
  picking matches by hand, no version control.
- **The command and the MCP server offer the same abilities.** A difference is on purpose and
  documented, such as `--force`, which the server leaves out.
- **The engine's messages name no flag and no tool argument.** It returns a `Remedy`, and each front
  end spells it. `core_messages_never_name_a_front_end_flag` holds it.
- **Linux only.** Nothing is written, built or tested for macOS or Windows.
- **Before 1.0, flags and output may change.** A change that breaks a caller is marked in
  `CHANGELOG.md`.

**The code**

- **No global state that changes.** Settings come in through a constructor or an argument.
- **The regex, script and parser libraries are settled.** Replacing one is the owner's question.
- **A dependency's version is written once**, in the workspace's `Cargo.toml`. `deny.toml` holds the
  licences and the sources, and an entry added there says why.
- **Public items have doc comments.**

**The tests**

- **Unit tests are in `foo_tests.rs` beside `foo.rs`**, never in the same file.
- **A changed snapshot is read against `json-schema.md` before it is accepted.** It is our own
  output.
- **A change to an MCP tool gets a test in `crates/recast-mcp/tests/stdio.rs`**, which talks to the
  real program. Tests that call the handlers directly cannot see a tool that was never registered,
  or an answer that is wrong on the wire.

**Commits, documents and releases**

- **This repository is public, and so are its board and history.** Keep out paths on a machine,
  names of private projects and secrets.
- `--actor <name>` goes on every `task` command that writes. The board has no default actor.
- A commit subject starts with `feat:`, `fix:`, `refactor:`, `perf:`, `test:`, `docs:`, `ci:` or
  `chore:` and has 72 characters at most. No `Co-Authored-By` lines.
- `git add` and `git commit` are run as two commands. Joined with a long message, they have been
  refused by the agent's permission check.
- **`README.md`, `CHANGELOG.md`, `PLAN.md` and `docs/src` change with the behaviour they describe**,
  in the same task. The release notes are taken from the changelog.
- **A release** sets the version in the workspace's `Cargo.toml`, in its `recast-core` entry and in
  the lock file, and gives it a section in the changelog. Pushing a `v*` tag builds the programs and
  publishes to GitHub and crates.io, `recast-core` first because the other two need it. Only the
  owner decides to release.

### Where the shared rules do not hold

For good:

- The published JSON field `kind` keeps its name.

Until their task is done:

- Code holds characters beyond ASCII, and nothing checks for them: TASK-WCT6KJ68.
- Lints are silenced with `#[allow]`: TASK-FFGDTF5W. A new one uses `#[expect]` with a reason.
- Our own names use "kind": TASK-0S78895B. New ones do not.
