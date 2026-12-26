//! The names of the temp and backup files that an apply puts beside a file:
//! `.{name}.recast.{tmp|bak}.{number}`.

use std::path::Path;

#[derive(Copy, Clone)]
pub(crate) enum SiblingKind {
    Backup,
    Temp,
}

impl SiblingKind {
    fn as_str(self) -> &'static str {
        match self {
            SiblingKind::Backup => "bak",
            SiblingKind::Temp => "tmp",
        }
    }

    fn from_token(token: &str) -> Option<Self> {
        match token {
            "bak" => Some(SiblingKind::Backup),
            "tmp" => Some(SiblingKind::Temp),
            _ => None,
        }
    }
}

pub(crate) fn parse_sibling_name(name: &str) -> Option<(String, SiblingKind, u64)> {
    let rest = name.strip_prefix('.')?;
    let idx_recast = rest.find(".recast.")?;
    let (target, suffix) = rest.split_at(idx_recast);
    if target.is_empty() {
        return None;
    }
    let suffix = suffix.strip_prefix(".recast.")?;
    let dot = suffix.find('.')?;
    let (kind_str, nonce_str) = suffix.split_at(dot);
    let kind = SiblingKind::from_token(kind_str)?;
    let nonce: u64 = nonce_str.strip_prefix('.')?.parse().ok()?;
    Some((target.to_owned(), kind, nonce))
}

pub(crate) fn sibling_temp_name(target: &Path, kind: SiblingKind, nonces: &NonceGen) -> String {
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let nonce = nonces.next();
    format!(".{name}.recast.{token}.{nonce}", token = kind.as_str())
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

    fn next(&self) -> u64 {
        use std::sync::atomic::Ordering;
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        self.seed.wrapping_add(n)
    }
}

#[cfg(test)]
#[path = "sibling_tests.rs"]
mod tests;
