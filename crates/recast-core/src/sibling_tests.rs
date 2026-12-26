#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::collections::HashSet;

use super::*;

fn parse(name: &[u8]) -> Option<ApplyFile> {
    ApplyFile::parse(OsStr::from_bytes(name))
}

/// A name that is taken ends the apply, so one that was left behind must not
/// be in the way of the next.
#[test]
fn no_two_numbers_are_the_same_within_an_apply_or_between_two() {
    let mut numbers = HashSet::new();
    for _ in 0..2 {
        let nonces = NonceGen::new();
        numbers.extend([nonces.next(), nonces.next(), nonces.next()]);
    }
    assert_eq!(numbers.len(), 6, "{numbers:?}");
}

#[test]
fn the_name_of_a_leftover_says_what_it_is_and_of_which_file() {
    // The third is a backup of a backup's look-alike, and the last is not UTF-8.
    let names: [&[u8]; 4] = [b"a.txt", b".hidden", b"a.recast.bak.x", b"caf\xe9.txt"];
    for name in names {
        let file = Path::new("src").join(OsStr::from_bytes(name));
        for sibling_type in [SiblingType::Temp, SiblingType::Backup] {
            let sibling = sibling_type.path_beside(&file, 7);
            assert_eq!(sibling.parent(), Some(Path::new("src")));
            let parsed = ApplyFile::parse(sibling.file_name().unwrap()).unwrap();
            let ApplyFile::Sibling { of, sibling_type: found, number } = parsed else {
                panic!("{sibling:?}")
            };
            assert_eq!((of.as_bytes(), found, number), (name, sibling_type, 7));
        }
    }
    let temp = SiblingType::Temp.path_beside(Path::new("a.txt"), 7);
    assert_eq!(temp, Path::new(".a.txt.recast.tmp.7"));
    let backup = SiblingType::Backup.path_beside(Path::new("a.txt"), u64::MAX);
    assert_eq!(backup, Path::new(".a.txt.recast.bak.18446744073709551615"));
}

#[test]
fn a_journal_has_a_name_of_its_own() {
    assert_eq!(journal_path(Path::new("src"), 9), Path::new("src/.recast.journal.9"));
    assert!(matches!(parse(b".recast.journal.9"), Some(ApplyFile::Journal { number: 9 })));
    for name in [&b".recast.journal."[..], b".recast.journal.-9", b"recast.journal.9"] {
        assert!(parse(name).is_none(), "{name:?}");
    }
}
