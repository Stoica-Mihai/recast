//! What an apply could not put right, by name.

use std::fmt;
use std::path::PathBuf;

use crate::error::Error;

/// A temp or backup file that could not be deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Leftover {
    #[cfg_attr(feature = "serde", serde(serialize_with = "path_as_text"))]
    pub path: PathBuf,
    pub detail: String,
}

/// A file that a failed apply could not give its original text back.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NotRestored {
    #[cfg_attr(feature = "serde", serde(serialize_with = "path_as_text"))]
    pub path: PathBuf,
    /// Holds the original.
    #[cfg_attr(feature = "serde", serde(serialize_with = "path_as_text"))]
    pub backup: PathBuf,
    pub detail: String,
}

/// Bytes that are not UTF-8 show as U+FFFD, so that a name cannot make the
/// report fail.
#[cfg(feature = "serde")]
fn path_as_text<S: serde::Serializer>(
    path: &std::path::Path,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.serialize_str(&path.to_string_lossy())
}

/// An apply that failed because of `cause`, and what it left behind.
#[derive(Debug)]
pub struct IncompleteRollback {
    pub cause: Error,
    pub not_restored: Vec<NotRestored>,
    pub not_removed: Vec<Leftover>,
}

impl fmt::Display for IncompleteRollback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the apply failed: {}", self.cause)?;
        if !self.not_restored.is_empty() {
            write!(f, "; {} file(s) could not be restored: ", self.not_restored.len())?;
            write_list(f, &self.not_restored, |f, file| {
                let NotRestored { path, backup, detail } = file;
                write!(f, "{} ({detail}; the original is {})", path.display(), backup.display())
            })?;
        }
        if !self.not_removed.is_empty() {
            write!(f, "; {} temporary file(s) could not be deleted: ", self.not_removed.len())?;
            write_list(f, &self.not_removed, |f, Leftover { path, detail }| {
                write!(f, "{} ({detail})", path.display())
            })?;
        }
        Ok(())
    }
}

fn write_list<T>(
    f: &mut fmt::Formatter<'_>,
    items: &[T],
    write_one: impl Fn(&mut fmt::Formatter<'_>, &T) -> fmt::Result,
) -> fmt::Result {
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            f.write_str(", ")?;
        }
        write_one(f, item)?;
    }
    Ok(())
}
