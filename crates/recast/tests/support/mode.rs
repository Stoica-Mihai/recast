//! Change the permissions of a file or a folder for the length of a test.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Restores the permissions when dropped, also when the test panics.
/// Without that the temporary folder around it cannot be deleted.
pub struct ModeGuard {
    path: PathBuf,
    before: fs::Permissions,
}

pub fn set_mode(path: &Path, mode: u32) -> ModeGuard {
    let before = fs::metadata(path).unwrap().permissions();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    ModeGuard { path: path.to_path_buf(), before }
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        if let Err(err) = fs::set_permissions(&self.path, self.before.clone()) {
            eprintln!("{} keeps the permissions of the test: {err}", self.path.display());
        }
    }
}
