//! Approval digest: binds a reviewed preview to the exact tree it was
//! reviewed against.
//!
//! Preview and apply are separate invocations, each building its own
//! plan from a fresh read. Anything that edits the tree in between — a
//! user, a formatter, another agent — makes the applied result differ
//! from the reviewed one, silently. The worst shape is a file that
//! matched *nothing* at preview time and gains a match before apply:
//! it never appeared in the diff at all.
//!
//! So the digest covers every scanned candidate, not just the ones that
//! would change, and it is computed from the same bytes the planner
//! used to build the post-images — one read, used for both. Validating
//! one read and writing from another would reintroduce the gap it
//! exists to close.

use std::fmt;

use sha2::{Digest as _, Sha256};

/// Bumped when a change to rewrite semantics could make the same recipe
/// over the same bytes produce different output. An approval issued by
/// an older build then refuses rather than quietly applying something
/// the reviewer never saw.
pub const SEMANTICS_VERSION: u32 = 1;

/// A plan's approval token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanDigest([u8; 32]);

impl PlanDigest {
    /// Full hex. This is what `--expect` takes — abbreviations are for
    /// reading, not for approving.
    pub fn to_hex(self) -> String {
        self.0.iter().fold(String::with_capacity(64), |mut s, b| {
            use fmt::Write as _;
            let _ = write!(s, "{b:02x}");
            s
        })
    }

    /// First 8 hex characters, for logs and summaries only.
    pub fn short(self) -> String {
        self.to_hex()[..8].to_owned()
    }

    /// Parse a full 64-character hex digest. Prefixes are rejected: a
    /// short token is easy to collide on purpose.
    pub fn parse_hex(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
        }
        Some(Self(out))
    }
}

impl fmt::Display for PlanDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// Accumulates everything that decides what a plan writes.
///
/// Every field is length-prefixed and tagged, so no two different
/// inputs can serialise to the same byte stream — without that,
/// `("ab", "c")` and `("a", "bc")` would hash alike.
#[derive(Debug, Clone)]
pub struct DigestBuilder {
    hasher: Sha256,
}

impl Default for DigestBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DigestBuilder {
    pub fn new() -> Self {
        let mut builder = Self { hasher: Sha256::new() };
        builder.field("semantics", &SEMANTICS_VERSION.to_le_bytes());
        builder
    }

    pub fn field(&mut self, tag: &str, bytes: &[u8]) {
        self.hasher.update((tag.len() as u64).to_le_bytes());
        self.hasher.update(tag.as_bytes());
        self.hasher.update((bytes.len() as u64).to_le_bytes());
        self.hasher.update(bytes);
    }

    pub fn str_field(&mut self, tag: &str, value: &str) {
        self.field(tag, value.as_bytes());
    }

    pub fn bool_field(&mut self, tag: &str, value: bool) {
        self.field(tag, &[u8::from(value)]);
    }

    pub fn opt_usize_field(&mut self, tag: &str, value: Option<usize>) {
        match value {
            Some(v) => self.field(tag, &(v as u64).to_le_bytes()),
            None => self.field(tag, b"none"),
        }
    }

    pub fn finish(self) -> PlanDigest {
        PlanDigest(self.hasher.finalize().into())
    }
}

/// Digests go on the wire as hex, never as a byte array — the string is
/// what a caller pastes back into `--expect`.
#[cfg(feature = "serde")]
pub fn serialize_hex<S: serde::Serializer>(
    digest: &PlanDigest,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.serialize_str(&digest.to_hex())
}

/// Hash of one candidate's contents as the planner read them.
pub fn content_hash(bytes: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().into()
}

/// Marker for a candidate the planner deliberately did not read —
/// non-UTF8, or over `--max-bytes`. It still has to be in the digest:
/// such a file becoming readable changes what a re-plan would do.
pub const SKIPPED_MARKER: [u8; 32] = [0xff; 32];

#[cfg(test)]
#[path = "digest_tests.rs"]
mod tests;
