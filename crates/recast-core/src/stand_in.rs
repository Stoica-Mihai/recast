//! Create a file that takes the place of another: with its own text, and
//! with the owner, the mode and the extended attributes of the other.

use std::ffi::OsStr;
use std::fs::{File, Metadata, OpenOptions, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::Path;

use xattr::FileExt;

/// The access list of a file on Linux. The mode is a part of it.
const ACCESS_LIST: &str = "system.posix_acl_access";

/// The system writes these itself and refuses them from a program.
const SYSTEM_ATTRIBUTES: [&str; 3] = ["com.apple.provenance", "security.evm", "security.ima"];

/// Create `path` in place of `original`, which `metadata` belongs to. `write`
/// gives it its text. A file that fails halfway is left to the caller.
///
/// Nobody can open the file who could not open `original`, at no moment.
pub(crate) fn create_stand_in(
    path: &Path,
    original: &Path,
    metadata: &Metadata,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = create_private(path)?;
    let (has_owner, has_group) = copy_owner(&file, metadata.uid(), metadata.gid())?;
    let mode = mode_for(metadata.mode() & 0o7777, has_owner, has_group);
    // The list opens the file to others, so the mode closes it again.
    copy_access_list(original, &file)?;
    file.set_permissions(Permissions::from_mode(0o600))?;
    write(&mut file)?;
    // After the text, because a write can take attributes away.
    copy_attributes(original, &file)?;
    file.set_permissions(Permissions::from_mode(mode))?;
    file.sync_all()
}

/// Create a file that only its owner can open.
fn create_private(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)
}

/// Give `file` this owner and this group, and return which of the two it has.
/// Only root can give a file to any owner, and others only to a group they are
/// in, so a refusal is no error: `mode_for` makes up for it.
fn copy_owner(file: &File, owner: u32, group: u32) -> io::Result<(bool, bool)> {
    let created = file.metadata()?;
    let has_owner = created.uid() == owner || fchown(file, Some(owner), None).is_ok();
    let has_group = created.gid() == group || fchown(file, None, Some(group)).is_ok();
    Ok((has_owner, has_group))
}

/// The rights in `mode` for a file that may have another owner or group than
/// the one that `mode` is from.
fn mode_for(mode: u32, has_owner: bool, has_group: bool) -> u32 {
    let mode = if has_owner { mode } else { mode & !0o4000 };
    if has_group {
        return mode;
    }
    // The former group is a part of everyone else now, and the present one was.
    let shared = (mode >> 3) & mode & 0o7;
    (mode & !0o2077) + shared * 0o11
}

/// Give `file` the access list of `original`, or none if that has none. A
/// folder can hand a list of its own to every file created in it.
fn copy_access_list(original: &Path, file: &File) -> io::Result<()> {
    let list = if_supported(xattr::get(original, ACCESS_LIST))?.flatten();
    let created = if_supported(file.get_xattr(ACCESS_LIST))?.flatten();
    match list {
        list if list == created => Ok(()),
        Some(list) => file.set_xattr(ACCESS_LIST, &list),
        None => file.remove_xattr(ACCESS_LIST),
    }
    .map_err(|err| not_kept(ACCESS_LIST.as_ref(), &err))
}

/// Give `file` every other attribute of `original`.
fn copy_attributes(original: &Path, file: &File) -> io::Result<()> {
    let Some(names) = if_supported(xattr::list(original))? else { return Ok(()) };
    for name in names {
        // The access list would open the file again before its mode is set.
        if name == ACCESS_LIST || SYSTEM_ATTRIBUTES.iter().any(|system| name == *system) {
            continue;
        }
        // It can be gone since the list was made.
        let Some(value) = xattr::get(original, &name)? else { continue };
        // A label such as that of SELinux is there already, and may not be set.
        if file.get_xattr(&name)?.as_ref() != Some(&value) {
            file.set_xattr(&name, &value).map_err(|err| not_kept(&name, &err))?;
        }
    }
    Ok(())
}

fn not_kept(name: &OsStr, err: &io::Error) -> io::Error {
    let name = name.to_string_lossy();
    io::Error::new(err.kind(), format!("the extended attribute {name} cannot be kept: {err}"))
}

/// `None` if the file system has no attributes of this sort.
fn if_supported<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Err(err) if err.kind() == ErrorKind::Unsupported => Ok(None),
        result => result.map(Some),
    }
}

#[cfg(test)]
#[path = "stand_in_tests.rs"]
mod tests;
