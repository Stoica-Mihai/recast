use super::*;

fn utf16(text: &str, to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
    text.encode_utf16().flat_map(to_bytes).collect()
}

fn utf32(text: &str, to_bytes: fn(u32) -> [u8; 4]) -> Vec<u8> {
    text.chars().flat_map(|c| to_bytes(c as u32)).collect()
}

#[test]
fn utf8_stays_text_with_any_character_in_it() {
    for text in [
        "",
        "a",
        "plain\n",
        "caf\u{e9}\n",
        "\u{feff}with a mark\n",
        "\x1b[31mred\x07\n",
        // A NUL here and there does not make it UTF-16.
        "one\0two\0three\0",
    ] {
        assert_eq!(decode(text.into()), Decoded::Text(text.to_owned()));
    }
}

#[test]
fn utf16_and_utf32_are_named_with_their_byte_order() {
    let marked = "\u{feff}Foo \u{4e2d}\u{1f600}\n";
    let ascii = "a line with Foo\r\n";
    // As many letters beyond ASCII as within it.
    let half = "ab\u{4e2d}\u{4e2d}";
    for (bytes, name) in [
        (utf16(marked, u16::to_le_bytes), "UTF-16 LE"),
        (utf16(marked, u16::to_be_bytes), "UTF-16 BE"),
        (utf16(ascii, u16::to_le_bytes), "UTF-16 LE"),
        (utf16(ascii, u16::to_be_bytes), "UTF-16 BE"),
        (utf16(half, u16::to_le_bytes), "UTF-16 LE"),
        (utf16(half, u16::to_be_bytes), "UTF-16 BE"),
        // Without a single NUL the mark alone tells.
        (utf16("\u{feff}\u{4e2d}\u{6587}", u16::to_le_bytes), "UTF-16 LE"),
        (utf16("\u{feff}\u{4e2d}\u{6587}", u16::to_be_bytes), "UTF-16 BE"),
        (utf32(marked, u32::to_le_bytes), "UTF-32 LE"),
        (utf32(marked, u32::to_be_bytes), "UTF-32 BE"),
    ] {
        assert_eq!(decode(bytes.clone()), Decoded::OtherEncoding(name), "{bytes:x?}");
    }
}

#[test]
fn a_pair_cut_by_the_end_of_the_sample_is_still_utf16() {
    for lead in ["", "x"] {
        let text = format!("\u{feff}{lead}{}", "\u{1f600}".repeat(SAMPLE_BYTES));
        let decoded = decode(utf16(&text, u16::to_le_bytes));
        assert_eq!(decoded, Decoded::OtherEncoding("UTF-16 LE"), "{lead:?}");
    }
}

#[test]
fn bytes_that_only_resemble_utf16_are_binary() {
    for bytes in [
        // A mark, then a NUL character.
        &b"\xff\xfe\0\0\x01\x02"[..],
        // A mark, then half of a pair.
        b"\xff\xfe\x00\xd8a\0",
        // A mark, and half of a pair at the end of the file.
        b"\xff\xfea\0\x00\xd8",
        // A mark and an odd number of bytes.
        b"\xff\xfeF\0o\0o",
        // Small numbers of two bytes each, and one byte that is not UTF-8.
        b"\x01\0\x02\0\x03\0\xff\0",
    ] {
        assert_eq!(decode(bytes.to_vec()), Decoded::Binary, "{bytes:x?}");
    }
}

#[test]
fn text_in_a_one_byte_encoding_is_told_from_binary_data() {
    let other = Decoded::OtherEncoding(NOT_UTF8);
    assert_eq!(decode(b"caf\xe9\r\n\tindented\x0c".to_vec()), other);
    // One control byte in a hundred is still text, and two are not.
    let with_controls = |count: usize| {
        let mut bytes = vec![b'\xe9'; 100 - count];
        bytes.extend(vec![0x1a; count]);
        decode(bytes)
    };
    assert_eq!(with_controls(1), other);
    assert_eq!(with_controls(2), Decoded::Binary);
    // One NUL is enough, wherever it is.
    assert_eq!(decode([vec![b'\xe9'; 9000], vec![0]].concat()), Decoded::Binary);
    assert_eq!(decode(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec()), Decoded::Binary);
}
