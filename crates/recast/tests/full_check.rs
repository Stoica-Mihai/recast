//! When `just check` runs its steps, and when it skips them.
//! The justfile and the scripts are the real ones, `cargo` is a stand-in.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use assert_cmd::Command;
use tempfile::TempDir;

/// Writes down its arguments, then does what the test asks for.
const CARGO: &str = r#"#!/bin/sh
echo "$*" >> "$CARGO_CALLS"
eval "$CARGO_DOES"
"#;

const FILES: [&str; 11] = [
    "Cargo.lock",
    "Cargo.toml",
    "README.md",
    "rust-toolchain.toml",
    ".tasks/task.md",
    "docs/src/safety.md",
    "crates/recast-mcp/README.md",
    "crates/recast-mcp/src/descriptions/apply.md",
    "crates/recast-core/src/lib.rs",
    "crates/recast-core/src/gone.rs",
    "crates/recast-core/src/snapshots/plan.snap",
];

struct Repository {
    dir: TempDir,
    main: PathBuf,
}

impl Repository {
    fn create() -> Self {
        let dir = TempDir::new().unwrap();
        let main = dir.path().join("main");
        for file in FILES {
            write(&main.join(file), "first\n");
        }
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in ["justfile", "crates/recast/Cargo.toml"] {
            write(&main.join(file), &fs::read_to_string(source.join(file)).unwrap());
        }
        fs::create_dir(main.join("scripts")).unwrap();
        for script in fs::read_dir(source.join("scripts")).unwrap() {
            let script = script.unwrap();
            fs::copy(script.path(), main.join("scripts").join(script.file_name())).unwrap();
        }
        let cargo = dir.path().join("bin/cargo");
        write(&cargo, CARGO);
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();

        let repository = Self { dir, main };
        repository.git(&["init", "-q"]);
        repository.commit();
        repository
    }

    fn command(&self, program: &str, folder: &Path) -> Command {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(program);
        command
            .current_dir(folder)
            .env("PATH", format!("{}:{path}", self.dir.path().join("bin").display()))
            .env("CARGO_CALLS", self.calls_file())
            .env("CARGO_DOES", "true")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("CI")
            .timeout(Duration::from_secs(60));
        // Set inside a git hook, where they point at the repository of the user.
        for variable in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
            command.env_remove(variable);
        }
        command
    }

    fn git(&self, arguments: &[&str]) {
        let identity = ["-c", "user.name=test", "-c", "user.email=test@example.com"];
        self.command("git", &self.main).args(identity).args(arguments).assert().success();
    }

    fn commit(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "test"]);
    }

    fn just(&self, folder: &Path, arguments: &[&str]) -> Command {
        let mut just = self.command("just", folder);
        just.args(arguments);
        just
    }

    fn calls_file(&self) -> PathBuf {
        self.dir.path().join("calls")
    }

    /// The `cargo` commands since the last time this was asked.
    fn calls(&self) -> Vec<String> {
        let calls = fs::read_to_string(self.calls_file()).unwrap_or_default();
        fs::write(self.calls_file(), "").unwrap();
        calls.lines().map(String::from).collect()
    }

    fn assert_runs_every_step(&self, why: &str) {
        self.just(&self.main, &["check"]).assert().success();
        assert_every_step(&self.calls(), why);
    }

    fn assert_skips(&self, folder: &Path, why: &str) {
        let run = self.just(folder, &["check"]).assert().success();
        assert_eq!(self.calls(), [""; 0], "{why}");
        let output = String::from_utf8(run.get_output().stderr.clone()).unwrap();
        assert!(output.contains("already passed on this code on 20"), "{why}: {output}");
        assert!(output.contains("`just check --force` runs it again"), "{why}: {output}");
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn append(path: &Path, text: &str) {
    OpenOptions::new().append(true).open(path).unwrap().write_all(text.as_bytes()).unwrap();
}

/// One command of each step, in the order of the steps.
fn assert_every_step(calls: &[String], why: &str) {
    let steps = ["fmt", "clippy", "test --workspace", "test --quiet", "doc", "deny"];
    let mut calls = calls.iter();
    for step in steps {
        assert!(calls.any(|call| call.starts_with(step)), "{why}: {step} did not run");
    }
}

#[test]
fn a_check_that_passed_is_skipped_on_the_same_code() {
    let repository = Repository::create();
    repository.assert_runs_every_step("nothing is recorded yet");
    repository.assert_skips(&repository.main, "the same code");

    for document in
        ["README.md", ".tasks/task.md", "docs/src/safety.md", "crates/recast-mcp/README.md"]
    {
        append(&repository.main.join(document), "second\n");
    }
    write(&repository.main.join("docs/src/added.md"), "first\n");
    repository.commit();
    write(&repository.main.join("fuzz/Cargo.lock"), "not tracked\n");
    repository.assert_skips(&repository.main, "only documents changed");

    repository.git(&["worktree", "add", "-q", "--detach", "../other"]);
    repository.assert_skips(&repository.dir.path().join("other"), "another worktree");
}

#[test]
fn a_change_to_any_file_that_is_code_runs_every_step() {
    let repository = Repository::create();
    repository.assert_runs_every_step("nothing is recorded yet");
    for file in [
        "Cargo.lock",
        "Cargo.toml",
        "justfile",
        "rust-toolchain.toml",
        "scripts/time-limit.sh",
        "crates/recast-mcp/src/descriptions/apply.md",
        "crates/recast-core/src/lib.rs",
        "crates/recast-core/src/snapshots/plan.snap",
    ] {
        append(&repository.main.join(file), "# second\n");
        repository.assert_runs_every_step(file);
    }
    write(&repository.main.join("crates/recast-core/src/added.rs"), "first\n");
    repository.assert_runs_every_step("a file that is not tracked");
    fs::remove_file(repository.main.join("crates/recast-core/src/gone.rs")).unwrap();
    repository.assert_runs_every_step("a deleted file");
    repository.assert_skips(&repository.main, "the last run passed");
}

#[test]
fn a_check_that_did_not_pass_on_one_state_of_the_code_is_not_recorded() {
    let repository = Repository::create();
    let edit = "echo edit >> crates/recast-core/src/lib.rs";
    for (cargo_does, limit, passes) in
        [("exit 1", "limit=60", false), ("sleep 60", "limit=1", false), (edit, "limit=60", true)]
    {
        let run = repository
            .just(&repository.main, &[limit, "check"])
            .env("CARGO_DOES", cargo_does)
            .assert();
        assert_eq!(run.get_output().status.success(), passes, "{cargo_does}");
        repository.calls();
        repository.assert_runs_every_step(cargo_does);
        append(&repository.main.join("Cargo.toml"), "# next\n");
    }
}

#[test]
fn force_and_ci_run_every_step_on_code_that_passed() {
    let repository = Repository::create();
    repository.just(&repository.main, &["check", "--force"]).assert().success();
    assert_every_step(&repository.calls(), "--force, nothing recorded");
    repository.assert_skips(&repository.main, "--force recorded the pass");

    repository.just(&repository.main, &["check", "--force"]).assert().success();
    assert_every_step(&repository.calls(), "--force");
    repository.just(&repository.main, &["check"]).env("CI", "true").assert().success();
    assert_every_step(&repository.calls(), "CI");

    let run = repository.just(&repository.main, &["check", "--forse"]).assert().failure();
    let output = String::from_utf8(run.get_output().stderr.clone()).unwrap();
    assert!(output.contains("unknown option --forse"), "{output}");
    assert_eq!(repository.calls(), [""; 0]);

    let mut forced = repository.just(&repository.main, &["check", "--force"]);
    forced.env("CARGO_DOES", "exit 1").assert().failure();
    repository.calls();
    repository.assert_runs_every_step("the last run failed");
}
