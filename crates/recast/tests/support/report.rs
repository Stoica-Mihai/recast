//! Read the one line that `--json` prints.

use std::path::Path;

use serde_json::Value;

use crate::support::recast;

/// Run in `dir` and parse the one line of JSON that must be on stdout.
pub fn report(dir: &Path, args: &[&str]) -> Value {
    let output = recast().current_dir(dir).arg("--json").args(args).assert().success();
    one_line(&output.get_output().stdout)
}

pub fn one_line(stdout: &[u8]) -> Value {
    let text = std::str::from_utf8(stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "stdout must hold one line: {text}");
    serde_json::from_str(text).unwrap()
}
