#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use tempfile::TempDir;

use super::*;

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().mode() & 0o7777
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

/// Create the stand-in of `original` beside it, and give its path and the
/// mode it had just before its text was written.
fn stand_in(original: &Path) -> (PathBuf, u32) {
    let path = original.with_extension("tmp");
    let metadata = fs::metadata(original).unwrap();
    let mut mode = 0;
    create_stand_in(&path, original, &metadata, |file| {
        mode = file.metadata()?.mode() & 0o7777;
        file.write_all(b"text\n")
    })
    .unwrap();
    (path, mode)
}

/// The new text of a private file could be read by others until the mode of
/// its temp file was set, which came last.
#[test]
fn no_stand_in_can_be_read_by_others_before_its_text_is_complete() {
    let dir = TempDir::new().unwrap();
    for mode in [0o600, 0o640, 0o644, 0o666, 0o750, 0o400, 0o444, 0o4755] {
        let original = dir.path().join(format!("{mode:o}.txt"));
        fs::write(&original, "Old\n").unwrap();
        set_mode(&original, mode);
        let (path, while_writing) = stand_in(&original);
        assert_eq!(while_writing, 0o600, "{mode:o}");
        assert_eq!(mode_of(&path), mode, "{mode:o}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "text\n");
    }
    let private = dir.path().join("private");
    create_private(&private).unwrap();
    assert_eq!(mode_of(&private), 0o600);
}

/// Without its group, a file that shut that group out could be read by it,
/// because the group had become a part of everyone else.
#[test]
fn a_file_that_loses_its_owner_or_group_opens_to_nobody_else() {
    for (mode, without_owner, without_group) in [
        (0o600, 0o600, 0o600),
        (0o640, 0o640, 0o600),
        (0o604, 0o604, 0o600),
        (0o644, 0o644, 0o644),
        (0o664, 0o664, 0o644),
        (0o754, 0o754, 0o744),
        (0o2775, 0o2775, 0o755),
        (0o4750, 0o750, 0o4700),
    ] {
        assert_eq!(mode_for(mode, true, true), mode, "{mode:o}");
        assert_eq!(mode_for(mode, false, true), without_owner, "{mode:o}");
        assert_eq!(mode_for(mode, true, false), without_group, "{mode:o}");
        assert_eq!(mode_for(mode, false, false), without_owner & without_group, "{mode:o}");
    }
}

#[test]
fn an_owner_or_a_group_that_cannot_be_kept_is_reported() {
    let dir = TempDir::new().unwrap();
    let file = create_private(&dir.path().join("a.txt")).unwrap();
    let created = file.metadata().unwrap();
    assert_eq!(copy_owner(&file, created.uid(), created.gid()).unwrap(), (true, true));
    // Only root can give a file to root.
    let root = fs::metadata("/").unwrap();
    let is_root = created.uid() == root.uid();
    assert_eq!(copy_owner(&file, root.uid(), root.gid()).unwrap(), (is_root, is_root));
}

fn attributes(path: &Path) -> Vec<(String, Vec<u8>)> {
    let names = xattr::list(path).unwrap();
    let mut all: Vec<(String, Vec<u8>)> = names
        .map(|name| {
            let value = xattr::get(path, &name).unwrap().unwrap();
            (name.into_string().unwrap(), value)
        })
        .collect();
    all.sort();
    all
}

#[test]
fn a_stand_in_has_the_attributes_of_the_original() {
    let dir = TempDir::new().unwrap();
    for mode in [0o644, 0o444] {
        let original = dir.path().join(format!("{mode:o}.txt"));
        fs::write(&original, "Old\n").unwrap();
        xattr::set(&original, "user.origin", b"https://example.org\0\xff").unwrap();
        xattr::set(&original, "user.empty", b"").unwrap();
        set_mode(&original, mode);
        let expected = attributes(&original);
        assert!(expected.len() >= 2, "{expected:?}");
        let (path, _) = stand_in(&original);
        assert_eq!(attributes(&path), expected, "{mode:o}");
        assert_eq!(mode_of(&path), mode, "{mode:o}");
    }
}

#[test]
fn a_file_system_without_attributes_has_none_to_copy() {
    // The numbers that Linux and macOS have for ENOTSUP.
    let number = if cfg!(target_os = "macos") { 45 } else { 95 };
    let unsupported = || io::Error::from_raw_os_error(number);
    assert_eq!(if_supported::<()>(Err(unsupported())).unwrap(), None);
    assert_eq!(if_supported(Ok(1)).unwrap(), Some(1));
    let denied = if_supported::<()>(Err(ErrorKind::PermissionDenied.into()));
    assert_eq!(denied.unwrap_err().kind(), ErrorKind::PermissionDenied);
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;

    const DEFAULT_ACCESS_LIST: &str = "system.posix_acl_default";

    /// An access list that gives the user with the id 1 the right to read, as
    /// `setfacl -m u:1:r` does. The format is that of `acl(5)` in the kernel:
    /// a version, then a tag, the rights and an id for each entry.
    fn list_for_user_1(group: u16, mask: u16, others: u16) -> Vec<u8> {
        let mut list = 2_u32.to_le_bytes().to_vec();
        let entries = [
            (1, 6, u32::MAX),
            (2, 4, 1),
            (4, group, u32::MAX),
            (16, mask, u32::MAX),
            (32, others, u32::MAX),
        ];
        for (tag, rights, id) in entries {
            list.extend(u16::to_le_bytes(tag));
            list.extend(u16::to_le_bytes(rights));
            list.extend(u32::to_le_bytes(id));
        }
        list
    }

    #[test]
    fn a_stand_in_has_the_access_list_of_the_original() {
        let dir = TempDir::new().unwrap();
        let original = dir.path().join("a.txt");
        fs::write(&original, "Old\n").unwrap();
        xattr::set(&original, ACCESS_LIST, &list_for_user_1(4, 4, 0)).unwrap();
        assert_eq!(mode_of(&original), 0o640);
        let (path, while_writing) = stand_in(&original);
        assert_eq!(while_writing, 0o600);
        assert_eq!(attributes(&path), attributes(&original));
        assert_eq!(mode_of(&path), 0o640);
    }

    /// A folder with a default list gives it to each file created in it, so
    /// an apply let users read a file that they could not open before.
    #[test]
    fn no_stand_in_takes_an_access_list_from_its_folder() {
        let dir = TempDir::new().unwrap();
        let original = dir.path().join("a.txt");
        fs::write(&original, "Old\n").unwrap();
        set_mode(&original, 0o640);
        xattr::set(dir.path(), DEFAULT_ACCESS_LIST, &list_for_user_1(6, 6, 4)).unwrap();
        // The folder does what this test is about.
        let other = dir.path().join("other.txt");
        fs::write(&other, "").unwrap();
        assert!(xattr::get(&other, ACCESS_LIST).unwrap().is_some());

        let (path, while_writing) = stand_in(&original);
        assert_eq!(while_writing, 0o600);
        assert_eq!(xattr::get(&path, ACCESS_LIST).unwrap(), None);
        assert_eq!(mode_of(&path), 0o640);
    }

    #[test]
    fn an_attribute_that_cannot_be_kept_is_named() {
        let dir = TempDir::new().unwrap();
        let original = dir.path().join("a.txt");
        fs::write(&original, "Old\n").unwrap();
        xattr::set(&original, "user.origin", b"here").unwrap();
        // A device takes no attributes of a user.
        let device = File::open("/dev/null").unwrap();
        let err = copy_attributes(&original, &device).unwrap_err();
        assert_eq!(
            err.to_string(),
            "the extended attribute user.origin cannot be kept: Operation not permitted (os error 1)"
        );
    }
}
