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
    /// The encoding, the size, the operating system's error or what makes a
    /// file binary.
    pub detail: String,
    /// False for a file that is only counted.
    #[cfg_attr(feature = "serde", serde(skip))]
    is_listed: bool,
}

impl SkippedFile {
    /// `is_named` says that the file is itself a path of the run.
    pub(crate) fn binary(path: &Path, is_named: bool) -> Self {
        let detail = "not text, or text with a NUL byte in it".to_owned();
        Self { path: path.to_path_buf(), reason: SkipReason::Binary, detail, is_listed: is_named }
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
        Ok(Self { path: path.to_path_buf(), reason, detail, is_listed: true })
    }
}

/// Every file that was skipped. Binary files below a folder are only
/// counted: a project can hold hundreds, and they would hide the few that
/// matter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SkippedFiles {
    files: Vec<SkippedFile>,
    named_binaries: Vec<SkippedFile>,
    binaries: usize,
}

impl SkippedFiles {
    /// How many files that may hold matches one report names, and how many
    /// binary ones.
    pub const MAX_LISTED: usize = 50;

    pub(crate) fn new(mut files: Vec<SkippedFile>) -> Self {
        files.sort_by(|a, b| (a.reason, &a.path).cmp(&(b.reason, &b.path)));
        let is_binary = |file: &SkippedFile| file.reason == SkipReason::Binary;
        let (mut named_binaries, files): (Vec<_>, Vec<_>) = files.into_iter().partition(is_binary);
        let binaries = named_binaries.len();
        named_binaries.retain(|file| file.is_listed);
        Self { files, named_binaries, binaries }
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

    /// The files that could hold a match that was not seen, by reason and then
    /// by path: all but the binary ones.
    pub fn may_hold_matches(&self) -> &[SkippedFile] {
        &self.files
    }

    /// The binary files that are themselves a path of the run, by path.
    pub fn named_binaries(&self) -> &[SkippedFile] {
        &self.named_binaries
    }
}
