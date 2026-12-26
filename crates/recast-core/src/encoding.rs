//! Tell UTF-8 text from text in another encoding and from binary data.

/// How many bytes at the start of a file decide whether it is UTF-16 or
/// UTF-32.
const SAMPLE_BYTES: usize = 8 * 1024;

/// How much of a file that is too large to read tells what it is: the
/// sample, and one more character so that its end is seen as a cut.
pub(crate) const START_BYTES: u64 = SAMPLE_BYTES as u64 + 4;

const NOT_UTF8: &str = "not UTF-8";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Decoded {
    Text(String),
    /// Text that recast does not read, and what is known about it.
    OtherEncoding(&'static str),
    Binary,
}

/// Decode `bytes`, or guess what they are. UTF-16 and UTF-32 without a byte
/// order mark are recognized only where they are mostly ASCII.
///
/// UTF-8 with a NUL byte in it is binary: a rewrite that changes the length of
/// a text in an archive or a database breaks the file.
pub(crate) fn decode(bytes: Vec<u8>) -> Decoded {
    if let Some(name) = wide_encoding(&bytes) {
        return Decoded::OtherEncoding(name);
    }
    match String::from_utf8(bytes) {
        Ok(text) if text.contains('\0') => Decoded::Binary,
        Ok(text) => Decoded::Text(text),
        Err(err) if looks_binary(err.as_bytes()) => Decoded::Binary,
        Err(_) => Decoded::OtherEncoding(NOT_UTF8),
    }
}

/// The name of the UTF-16 or UTF-32 form that `bytes` are text in.
fn wide_encoding(bytes: &[u8]) -> Option<&'static str> {
    let sample = &bytes[..bytes.len().min(SAMPLE_BYTES)];
    let utf32 = |to_u32: fn([u8; 4]) -> u32| {
        let units = sample.as_chunks().0;
        bytes.len().is_multiple_of(4)
            && is_text(units.iter().map(|unit| char::from_u32(to_u32(*unit))))
    };
    let utf16 = |to_u16: fn([u8; 2]) -> u16| {
        let mut units = sample.as_chunks().0;
        // The sample may end between the two halves of a pair.
        if let [before @ .., last] = units
            && bytes.len() > sample.len()
            && matches!(to_u16(*last), 0xd800..0xdc00)
        {
            units = before;
        }
        let chars = char::decode_utf16(units.iter().map(|unit| to_u16(*unit)));
        bytes.len().is_multiple_of(2) && is_text(chars.map(Result::ok))
    };
    if bytes.starts_with(b"\xff\xfe\0\0") && utf32(u32::from_le_bytes) {
        return Some("UTF-32 LE");
    }
    if bytes.starts_with(b"\0\0\xfe\xff") && utf32(u32::from_be_bytes) {
        return Some("UTF-32 BE");
    }

    // Most files are UTF-8 text, and need no count.
    if !sample.contains(&0) && !matches!(bytes, [0xff, 0xfe, ..] | [0xfe, 0xff, ..]) {
        return None;
    }
    // Without a mark, numbers of four bytes each could pass for letters.
    let mostly_ascii = |to_u32: fn([u8; 4]) -> u32| {
        let units = sample.as_chunks().0;
        units.iter().filter(|unit| to_u32(**unit) < 0x80).count() * 2 >= units.len()
    };
    if mostly_ascii(u32::from_le_bytes) && utf32(u32::from_le_bytes) {
        return Some("UTF-32 LE");
    }
    if mostly_ascii(u32::from_be_bytes) && utf32(u32::from_be_bytes) {
        return Some("UTF-32 BE");
    }
    let nuls = |offset: usize| sample.iter().skip(offset).step_by(2).filter(|&&b| b == 0).count();
    let (first, second) = (nuls(0), nuls(1));
    let mostly = |nuls: usize| nuls * 4 >= sample.len();
    let little = bytes.starts_with(b"\xff\xfe") || (first == 0 && mostly(second));
    let big = bytes.starts_with(b"\xfe\xff") || (second == 0 && mostly(first));
    if little && utf16(u16::from_le_bytes) {
        return Some("UTF-16 LE");
    }
    if big && utf16(u16::from_be_bytes) {
        return Some("UTF-16 BE");
    }
    None
}

/// Whether every character decoded and none is a control character that
/// text does not hold.
fn is_text(mut chars: impl Iterator<Item = Option<char>>) -> bool {
    chars.all(|c| c.is_some_and(|c| u8::try_from(c).map_or(true, |byte| !is_control(byte))))
}

/// A NUL byte, or more than one control byte in a hundred.
fn looks_binary(bytes: &[u8]) -> bool {
    let controls = bytes.iter().filter(|&&byte| is_control(byte)).count();
    bytes.contains(&0) || controls * 100 > bytes.len()
}

/// A control byte other than tab, line ends, form feed and escape.
fn is_control(byte: u8) -> bool {
    byte.is_ascii_control() && !matches!(byte, b'\t' | b'\n' | 0x0b | 0x0c | b'\r' | 0x1b)
}

#[cfg(test)]
#[path = "encoding_tests.rs"]
mod tests;
