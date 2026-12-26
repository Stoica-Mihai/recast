//! The files a run could not search, and why.

use std::path::{Path, PathBuf};

use crate::error::Error;

/// Why a file was skipped. The order is the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum SkipReason {
    /// Text that is not UTF-8.
    OtherEncoding,
    /// A file or a folder that could not be opened.
    Unreadable,
    TooLarge,
    /// Not text, or text with a NUL byte in it.
    Binary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SkippedFile {
    pub path: PathBuf,
    pub reason: SkipReason,
    /// The encoding, the size or the operating system's error.
    pub detail: String,
}

impl SkippedFile {
    pub(crate) fn binary(path: &Path) -> Self {
        Self { path: path.to_path_buf(), reason: SkipReason::Binary, detail: String::new() }
    }

    /// The entry for a file whose error does not stop the run, or the error
    /// back if it is of a sort that does.
    pub(crate) fn from_error(path: &Path, err: Error) -> Result<Self, Error> {
        let (reason, detail) = match &err {
            Error::OtherEncoding { encoding, .. } => {
                (SkipReason::OtherEncoding, (*encoding).to_owned())
            }
            Error::Io { source, .. } => (SkipReason::Unreadable, source.to_string()),
            Error::Walk(walk) => match walk.io_error() {
                Some(source) => (SkipReason::Unreadable, source.to_string()),
                None => return Err(err),
            },
            Error::FileTooLarge { size, limit, .. } => {
                (SkipReason::TooLarge, format!("{size} bytes, over the limit of {limit}"))
            }
            _ => return Err(err),
        };
        Ok(Self { path: path.to_path_buf(), reason, detail })
    }
}

/// Every file that was skipped. Binary files are only counted: a project
/// can hold hundreds, and they would hide the few that matter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SkippedFiles {
    files: Vec<SkippedFile>,
    binaries: usize,
}

impl SkippedFiles {
    /// How many files one report names.
    pub const MAX_LISTED: usize = 50;

    pub(crate) fn new(mut files: Vec<SkippedFile>) -> Self {
        let all = files.len();
        files.retain(|file| file.reason != SkipReason::Binary);
        files.sort_by(|a, b| (a.reason, &a.path).cmp(&(b.reason, &b.path)));
        Self { binaries: all - files.len(), files }
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.binaries == 0
    }

    pub fn count(&self, reason: SkipReason) -> usize {
        match reason {
            SkipReason::Binary => self.binaries,
            _ => self.files.iter().filter(|file| file.reason == reason).count(),
        }
    }

    /// How many files could hold a match that was not seen: all but the
    /// binary ones.
    pub fn may_hold_matches(&self) -> usize {
        self.files.len()
    }

    /// The files to name in a report, by reason and then by path.
    pub fn listed(&self) -> &[SkippedFile] {
        &self.files[..self.files.len().min(Self::MAX_LISTED)]
    }

    /// How many more there are than [`listed`](Self::listed) names.
    pub fn unlisted(&self) -> usize {
        self.files.len() - self.listed().len()
    }
}
