//! The folders that a run may read and write in.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, IoCtx, Result};

/// The folders that a run is limited to. The default is no limit.
///
/// This guards against a mistake and is no sandbox: a link that changes
/// between the check and the write is not noticed.
#[derive(Debug, Clone, Default)]
pub struct AllowedRoots {
    /// With every link and `..` resolved. Empty for no limit.
    folders: Vec<PathBuf>,
}

impl AllowedRoots {
    /// A limit to `folders`, or none if there are none. Each has to be a
    /// folder that can be opened.
    pub fn new(folders: &[PathBuf]) -> Result<Self> {
        let resolve = |folder: &PathBuf| {
            let resolved = fs::canonicalize(folder).io_ctx(folder)?;
            fs::read_dir(&resolved).io_ctx(folder)?;
            Ok(resolved)
        };
        Ok(Self { folders: folders.iter().map(resolve).collect::<Result<_>>()? })
    }

    /// Refuse `path` if it leads out of the folders. One that cannot be
    /// resolved passes, because opening it fails and says why.
    pub fn check(&self, path: &Path) -> Result<()> {
        if self.folders.is_empty() {
            return Ok(());
        }
        let Ok(resolved) = fs::canonicalize(path) else { return Ok(()) };
        if self.folders.iter().any(|folder| resolved.starts_with(folder)) {
            return Ok(());
        }
        let allowed = self.folders.clone();
        Err(Error::OutsideAllowedRoots { path: path.to_path_buf(), resolved, allowed })
    }
}
