//! The names of the files that an apply puts beside the ones it changes:
//! `.{name}.recast.{tmp|bak}.{number}` and `.recast.journal.{number}`.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const JOURNAL: &str = ".recast.journal.";

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum SiblingType {
    Backup,
    Temp,
}

impl SiblingType {
    /// What is between the name of the file and the number.
    fn mark(self) -> &'static str {
        match self {
            Self::Backup => ".recast.bak.",
            Self::Temp => ".recast.tmp.",
        }
    }

    /// The path for the backup or the temp file of `file`.
    pub(crate) fn path_beside(self, file: &Path, number: u64) -> PathBuf {
        let mut name = OsString::from(".");
        name.push(file.file_name().unwrap_or_default());
        name.push(self.mark());
        name.push(number.to_string());
        file.with_file_name(name)
    }
}

pub(crate) fn journal_path(folder: &Path, number: u64) -> PathBuf {
    folder.join(format!("{JOURNAL}{number}"))
}

/// A file that an apply wrote for itself, going by its name.
#[derive(Debug)]
pub(crate) enum ApplyFile {
    Sibling { of: OsString, sibling_type: SiblingType, number: u64 },
    Journal { number: u64 },
}

impl ApplyFile {
    /// `None` for an ordinary file.
    pub(crate) fn parse(name: &OsStr) -> Option<Self> {
        let name = name.as_bytes();
        let digits = name.iter().rev().take_while(|byte| byte.is_ascii_digit()).count();
        let (name, number) = name.split_at(name.len() - digits);
        // Fails without a digit, and for a number that no apply writes.
        let number: u64 = std::str::from_utf8(number).ok()?.parse().ok()?;
        if name == JOURNAL.as_bytes() {
            return Some(Self::Journal { number });
        }
        let name = name.strip_prefix(b".")?;
        [SiblingType::Backup, SiblingType::Temp].into_iter().find_map(|sibling_type| {
            let of = name.strip_suffix(sibling_type.mark().as_bytes())?;
            let of = OsStr::from_bytes(of).to_owned();
            (!of.is_empty()).then_some(Self::Sibling { of, sibling_type, number })
        })
    }

    /// Whether `path` has the name of such a file.
    pub(crate) fn is_at(path: &Path) -> bool {
        path.file_name().is_some_and(|name| Self::parse(name).is_some())
    }
}

/// The numbers in the names of one apply. The clock is read once, and a
/// counter keeps the names of concurrent workers apart.
pub(crate) struct NonceGen {
    seed: u64,
    counter: std::sync::atomic::AtomicU64,
}

impl NonceGen {
    pub(crate) fn new() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        // A clock before 1970 gives numbers that are as good: a name that is
        // taken is an error, not a file that is overwritten.
        let ts =
            SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
        let seed = ts.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self { seed, counter: std::sync::atomic::AtomicU64::new(0) }
    }

    pub(crate) fn next(&self) -> u64 {
        use std::sync::atomic::Ordering;
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        self.seed.wrapping_add(n)
    }
}

#[cfg(test)]
#[path = "sibling_tests.rs"]
mod tests;
