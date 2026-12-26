//! Helpers shared by the tests that run the real `recast` program.

use std::fs;

use assert_cmd::Command;
use tempfile::TempDir;

pub fn fixture(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for (name, body) in files {
        let path = dir.path().join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, body).unwrap();
    }
    dir
}

pub fn recast() -> Command {
    Command::cargo_bin("recast").unwrap()
}
