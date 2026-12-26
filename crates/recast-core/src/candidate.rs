//! Read the files a walk found, within the limits of one run.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::digest::content_hash;
use crate::encoding::{Decoded, START_BYTES, decode};
use crate::error::{Error, IoCtx, Result};
use crate::skipped::SkippedFile;
use crate::walker::{Found, FoundFile};

/// A file as read, with what an approval has to know about it.
pub(crate) enum Candidate {
    Text { text: String, content: Vec<u8>, hard_links: u64 },
    Skipped { file: SkippedFile, content: Vec<u8> },
}

/// Which files are read, and which end the run instead of being skipped.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReadLimits {
    pub max_bytes: u64,
    pub max_scan: usize,
    pub strict: bool,
}

impl ReadLimits {
    /// Refuse a walk that found more files than one run reads and, if
    /// strict, one that could not enter a folder.
    pub(crate) fn check<F>(self, found: Found<F>) -> Result<Found<F>> {
        if found.files.len() > self.max_scan {
            return Err(Error::TooManyScanned { count: found.files.len(), limit: self.max_scan });
        }
        if self.strict {
            return Ok(Found { files: found.all_readable()?, unreadable: BTreeMap::new() });
        }
        Ok(found)
    }

    /// Read `file`. What cannot be searched is skipped, except that a path
    /// the caller named has to be readable.
    pub(crate) fn read(self, file: &FoundFile) -> Result<Candidate> {
        let path = file.path.as_path();
        let skip = |err: Error, content: Vec<u8>| {
            if self.strict || (file.is_named && matches!(err, Error::Io { .. })) {
                return Err(err);
            }
            Ok(Candidate::Skipped { file: SkippedFile::from_error(path, err)?, content })
        };
        let binary = |content: Vec<u8>| Candidate::Skipped {
            file: SkippedFile::binary(path, file.is_named),
            content,
        };
        let (bytes, hard_links) = match read_bytes(path, self.max_bytes) {
            Ok(Bytes::All { bytes, hard_links }) => (bytes, hard_links),
            Ok(Bytes::Start(start, size)) => {
                // The size alone decides that the file is skipped, so an
                // approval needs no more than that.
                let content = size.to_le_bytes().to_vec();
                if decode(start) == Decoded::Binary {
                    return Ok(binary(content));
                }
                let limit = self.max_bytes;
                return skip(
                    Error::FileTooLarge { path: path.to_path_buf(), size, limit },
                    content,
                );
            }
            Err(err) => return skip(err, Vec::new()),
        };
        // One read, hashed and rewritten: an approval covers these bytes.
        let content = content_hash(&bytes).to_vec();
        match decode(bytes) {
            Decoded::Text(text) => Ok(Candidate::Text { text, content, hard_links }),
            Decoded::Binary => Ok(binary(content)),
            Decoded::OtherEncoding(encoding) => {
                skip(Error::OtherEncoding { path: path.to_path_buf(), encoding }, content)
            }
        }
    }
}

enum Bytes {
    All {
        bytes: Vec<u8>,
        hard_links: u64,
    },
    /// Enough of a file over the limit to tell what it is, and its size.
    Start(Vec<u8>, u64),
}

fn read_bytes(path: &Path, max_bytes: u64) -> Result<Bytes> {
    let metadata = fs::metadata(path).io_ctx(path)?;
    if metadata.len() <= max_bytes {
        let bytes = fs::read(path).io_ctx(path)?;
        return Ok(Bytes::All { bytes, hard_links: metadata.nlink() });
    }
    let mut start = Vec::new();
    let file = File::open(path).io_ctx(path)?;
    file.take(START_BYTES).read_to_end(&mut start).io_ctx(path)?;
    Ok(Bytes::Start(start, metadata.len()))
}

/// Counts the files with a result. Past the limit the run is going to be
/// refused, so the results themselves are not kept in memory.
#[derive(Debug)]
pub(crate) struct ResultLimit {
    limit: usize,
    count: AtomicUsize,
}

impl ResultLimit {
    pub(crate) fn new(limit: usize) -> Self {
        Self { limit, count: AtomicUsize::new(0) }
    }

    /// Count one file, and hand its result back if there is room for it.
    pub(crate) fn admit<T>(&self, result: T) -> Option<T> {
        (self.count.fetch_add(1, Ordering::Relaxed) < self.limit).then_some(result)
    }

    pub(crate) fn check(&self) -> Result<()> {
        let count = self.count.load(Ordering::Relaxed);
        if count > self.limit {
            return Err(Error::TooManyFiles { count, limit: self.limit });
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "candidate_tests.rs"]
mod tests;
