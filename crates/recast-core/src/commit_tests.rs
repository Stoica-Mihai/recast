#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

use tempfile::TempDir;

use super::*;
use crate::plan::{PlanOptions, plan_rewrite};

const ORIGINALS: [(&str, &str); 3] =
    [("a.txt", "Old A\n"), ("b.txt", "Old B\n"), ("sub/c.txt", "Old C\n")];

/// Three files that a plan changes, in this order.
fn three_files() -> (TempDir, Plan) {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    for (name, text) in ORIGINALS {
        fs::write(dir.path().join(name), text).unwrap();
    }
    let plan = plan_rewrite("Old", "New", &[dir.path()], &PlanOptions::default()).unwrap();
    let paths: Vec<PathBuf> = plan.changes.iter().map(|change| change.path.clone()).collect();
    assert_eq!(paths, ORIGINALS.map(|(name, _)| dir.path().join(name)));
    (dir, plan)
}

/// Every file below `dir` with its text, also the hidden ones.
fn tree(dir: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(dir).unwrap().display().to_string();
                files.insert(name, fs::read_to_string(path).unwrap());
            }
        }
    }
    files
}

fn as_tree(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files.iter().map(|(name, text)| (name.to_string(), text.to_string())).collect()
}

fn injected(dir: &TempDir) -> Error {
    Error::Io { path: dir.path().to_path_buf(), source: io::Error::other("injected") }
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().mode() & 0o7777
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn an_apply_writes_every_change_and_leaves_nothing_else() {
    let (dir, plan) = three_files();
    let outcome = apply_changes(&plan).unwrap();
    assert_eq!((outcome.files_written, outcome.total_matches), (3, 3));
    assert_eq!(outcome.not_removed, []);
    let expected = [("a.txt", "New A\n"), ("b.txt", "New B\n"), ("sub/c.txt", "New C\n")];
    assert_eq!(tree(dir.path()), as_tree(&expected));
}

#[test]
fn apply_with_no_changes_is_a_noop() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "unrelated\n").unwrap();
    let opts = PlanOptions { at_least: Some(0), ..PlanOptions::default() };
    let plan = plan_rewrite("Zzz", "Q", &[dir.path()], &opts).unwrap();
    let outcome = apply_changes(&plan).unwrap();
    assert_eq!(outcome.files_written, 0);
    assert_eq!(tree(dir.path()), as_tree(&[("a.txt", "unrelated\n")]));
}

#[test]
fn rollback_restores_tree_when_commit_fails_midway() {
    // After the first file, in the middle, and with every file in place.
    for failing in 0..3 {
        let (dir, plan) = three_files();
        let in_place = Cell::new(0);
        let err = apply_with(&plan, |index| {
            let name = ORIGINALS[index].0;
            assert!(fs::read_to_string(dir.path().join(name)).unwrap().starts_with("New"));
            in_place.set(in_place.get() + 1);
            if index == failing { Err(injected(&dir)) } else { Ok(()) }
        })
        .unwrap_err();
        assert!(err.to_string().ends_with("injected"), "{err}");
        assert_eq!(in_place.get(), failing + 1);
        assert_eq!(tree(dir.path()), as_tree(&ORIGINALS), "failed after file {failing}");
    }
}

#[test]
fn rollback_leaves_originals_when_stage_fails() {
    // The folder of the last change takes no temp file, and that of the others does.
    let (dir, plan) = three_files();
    let sub = dir.path().join("sub");
    set_mode(&sub, 0o500);
    let err = apply_with(&plan, |index| panic!("file {index} was replaced before all were staged"))
        .unwrap_err();
    set_mode(&sub, 0o755);
    let Error::Io { path, source } = &err else { panic!("{err}") };
    assert_eq!((path.parent(), source.kind()), (Some(&*sub), ErrorKind::PermissionDenied));
    assert!(path.display().to_string().contains(".c.txt.recast.tmp."), "{err}");
    assert_eq!(tree(dir.path()), as_tree(&ORIGINALS));
}

#[test]
fn a_file_whose_folder_is_gone_is_reported_as_deleted() {
    let (dir, plan) = three_files();
    let (sub, moved_away) = (dir.path().join("sub"), dir.path().join("elsewhere"));
    fs::rename(&sub, &moved_away).unwrap();
    let err = apply_changes(&plan).unwrap_err();
    let expected = format!(
        "file {} was deleted after it was read, so the rewrite no longer fits it",
        sub.join("c.txt").display()
    );
    assert_eq!(err.to_string(), expected);
    fs::rename(moved_away, sub).unwrap();
    assert_eq!(tree(dir.path()), as_tree(&ORIGINALS));
}

#[test]
fn a_file_that_changed_after_it_was_read_ends_the_apply() {
    type Disturb = fn(&Path);
    let cases: [(&str, Disturb, Option<&str>); 6] = [
        ("changed", |path| fs::write(path, "Old B, edited\n").unwrap(), Some("Old B, edited\n")),
        // The same length, within the same moment.
        ("changed", |path| fs::write(path, "Odd B\n").unwrap(), Some("Odd B\n")),
        ("deleted", |path| fs::remove_file(path).unwrap(), None),
        (
            "replaced by something else",
            |path| {
                fs::remove_file(path).unwrap();
                fs::create_dir(path).unwrap();
            },
            None,
        ),
        (
            "changed",
            |path| {
                fs::write(path.with_extension("tmp"), "from an editor\n").unwrap();
                fs::rename(path.with_extension("tmp"), path).unwrap();
            },
            Some("from an editor\n"),
        ),
        ("given another mode or owner", |path| set_mode(path, 0o600), Some("Old B\n")),
    ];
    for (change, disturb, text) in cases {
        let (dir, plan) = three_files();
        let path = dir.path().join("b.txt");
        set_mode(&path, 0o644);
        let err = apply_with(&plan, |index| {
            if index == 0 {
                disturb(&path);
            }
            assert_eq!(index, 0, "{change}: went on");
            Ok(())
        })
        .unwrap_err();
        let Error::FileChanged { path: named, change: said } = &err else { panic!("{err}") };
        assert_eq!((named, *said), (&path, change));
        let mut expected = as_tree(&ORIGINALS);
        expected.remove("b.txt");
        expected.extend(text.map(|text| ("b.txt".to_owned(), text.to_owned())));
        assert_eq!(tree(dir.path()), expected, "{change}");
        assert_eq!(path.is_dir(), change.starts_with("replaced"), "{change}");
    }
}

#[test]
fn a_file_that_cannot_be_looked_at_is_not_reported_as_deleted() {
    let (dir, plan) = three_files();
    let sub = dir.path().join("sub");
    set_mode(&sub, 0o000);
    let err = apply_changes(&plan).unwrap_err();
    set_mode(&sub, 0o755);
    let Error::Io { path, source } = &err else { panic!("{err}") };
    assert_eq!((path, source.kind()), (&sub.join("c.txt"), ErrorKind::PermissionDenied));
    assert_eq!(tree(dir.path()), as_tree(&ORIGINALS));
}

#[test]
fn a_file_that_changed_before_the_apply_began_ends_it_too() {
    let (dir, plan) = three_files();
    fs::write(dir.path().join("a.txt"), "edited\n").unwrap();
    let err = apply_changes(&plan).unwrap_err();
    assert!(matches!(err, Error::FileChanged { change: "changed", .. }), "{err}");
    let expected = [("a.txt", "edited\n"), ORIGINALS[1], ORIGINALS[2]];
    assert_eq!(tree(dir.path()), as_tree(&expected));
}

/// A file that was written again with the text the plan has is no other file.
#[test]
fn a_file_with_the_same_text_is_still_the_one_that_was_read() {
    let (dir, plan) = three_files();
    let path = dir.path().join("b.txt");
    let mode = mode_of(&path);
    fs::remove_file(&path).unwrap();
    fs::write(&path, "Old B\n").unwrap();
    set_mode(&path, mode);
    assert_eq!(apply_changes(&plan).unwrap().files_written, 3);
}

/// Put a folder that is not empty where `path` is, so that no file can be
/// renamed to it.
fn block(path: &Path) {
    fs::remove_file(path).unwrap();
    fs::create_dir(path).unwrap();
    fs::write(path.join("inside.txt"), "x\n").unwrap();
}

#[test]
fn a_failed_rollback_names_every_file_that_is_not_restored() {
    let (dir, plan) = three_files();
    let (a, b) = (dir.path().join("a.txt"), dir.path().join("b.txt"));
    let err = apply_with(&plan, |index| {
        if index < 2 {
            return Ok(());
        }
        block(&a);
        block(&b);
        Err(injected(&dir))
    })
    .unwrap_err();

    let rollback = err.incomplete_rollback().unwrap();
    assert_eq!(rollback.not_removed, []);
    let named: Vec<&PathBuf> = rollback.not_restored.iter().map(|file| &file.path).collect();
    assert_eq!(named, [&b, &a]);
    let message = err.to_string();
    assert!(message.starts_with("the apply failed: i/o error at "), "{message}");
    assert!(message.contains(": injected; 2 file(s) could not be restored: "), "{message}");
    for (file, original) in rollback.not_restored.iter().zip(["Old B\n", "Old A\n"]) {
        let (path, backup) = (file.path.display(), file.backup.display());
        assert!(message.contains(&format!("{path} (")), "{message}");
        assert!(message.contains(&format!("; the original is {backup})")), "{message}");
        assert_eq!(fs::read_to_string(&file.backup).unwrap(), original);
    }
    // The third is restored although the two before it are not.
    assert_eq!(fs::read_to_string(dir.path().join("sub/c.txt")).unwrap(), "Old C\n");
}

#[test]
fn a_rollback_keeps_what_was_written_after_the_apply() {
    let (dir, plan) = three_files();
    let a = dir.path().join("a.txt");
    let err = apply_with(&plan, |_| {
        fs::write(&a, "typed by the user\n").unwrap();
        Err(injected(&dir))
    })
    .unwrap_err();
    let rollback = err.incomplete_rollback().unwrap();
    let [file] = &rollback.not_restored[..] else { panic!("{err}") };
    assert_eq!((&file.path, &*file.detail), (&a, "it was changed after the apply replaced it"));
    assert_eq!(fs::read_to_string(&a).unwrap(), "typed by the user\n");
    assert_eq!(fs::read_to_string(&file.backup).unwrap(), "Old A\n");
}

/// The path of the one file in `dir` with `part` in its name.
fn only_file_with(dir: &Path, part: &str) -> PathBuf {
    let paths = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path());
    let found: Vec<PathBuf> =
        paths.filter(|path| path.display().to_string().contains(part)).collect();
    assert_eq!(found.len(), 1, "{part}: {found:?}");
    found[0].clone()
}

#[test]
fn a_temp_file_that_cannot_be_deleted_is_named() {
    let (dir, plan) = three_files();
    let temp = Cell::new(PathBuf::new());
    let err = apply_with(&plan, |_| {
        let path = only_file_with(dir.path(), ".b.txt.recast.tmp");
        block(&path);
        temp.set(path);
        Err(injected(&dir))
    })
    .unwrap_err();
    let rollback = err.incomplete_rollback().unwrap();
    assert_eq!(rollback.not_restored, []);
    let [leftover] = &rollback.not_removed[..] else { panic!("{err}") };
    assert_eq!(leftover.path, temp.take());
    let expected =
        format!("; 1 temporary file(s) could not be deleted: {} (", leftover.path.display());
    assert!(err.to_string().contains(&expected), "{err}");
}

#[test]
fn a_backup_that_cannot_be_deleted_is_named_and_the_apply_stands() {
    let (dir, plan) = three_files();
    let outcome = apply_with(&plan, |index| {
        if index == 2 {
            block(&only_file_with(dir.path(), ".a.txt.recast.bak"));
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(outcome.files_written, 3);
    let [leftover] = &outcome.not_removed[..] else { panic!("{outcome:?}") };
    assert_eq!(leftover.path, only_file_with(dir.path(), ".a.txt.recast.bak"));
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "New A\n");
}

#[test]
fn a_folder_that_cannot_be_synced_undoes_the_apply() {
    let (dir, plan) = three_files();
    let sub = dir.path().join("sub");
    let elsewhere = dir.path().join("elsewhere");
    let err = apply_with(&plan, |index| {
        if index == 2 {
            fs::rename(&sub, &elsewhere).unwrap();
        }
        Ok(())
    })
    .unwrap_err();
    let rollback = err.incomplete_rollback().unwrap();
    assert!(matches!(&rollback.cause, Error::Io { path, .. } if *path == sub), "{err}");
    // The file in the folder that is gone cannot be restored, the others are.
    let named: Vec<&PathBuf> = rollback.not_restored.iter().map(|file| &file.path).collect();
    assert_eq!(named, [&sub.join("c.txt")]);
    for (name, text) in &ORIGINALS[..2] {
        assert_eq!(fs::read_to_string(dir.path().join(name)).unwrap(), *text);
    }
}

#[test]
fn a_folder_that_may_not_be_read_is_not_synced() {
    let dir = TempDir::new().unwrap();
    assert!(sync_folder(dir.path()).is_ok());
    set_mode(dir.path(), 0o300);
    let result = sync_folder(dir.path());
    set_mode(dir.path(), 0o700);
    assert!(result.is_ok(), "{result:?}");
    let missing = sync_folder(&dir.path().join("missing")).unwrap_err();
    assert_eq!(missing.kind(), ErrorKind::NotFound);
}

#[test]
fn an_apply_keeps_the_mode_and_the_attributes() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, "Old\n").unwrap();
    xattr::set(&file, "user.origin", b"here").unwrap();
    set_mode(&file, 0o750);
    let plan = plan_rewrite("Old", "New", &[dir.path()], &PlanOptions::default()).unwrap();
    apply_changes(&plan).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "New\n");
    assert_eq!(mode_of(&file), 0o750);
    assert_eq!(xattr::get(&file, "user.origin").unwrap().unwrap(), b"here");
}

/// A link outside the folder of its target, which is `sub/c.txt`.
fn linked() -> (TempDir, PathBuf, Plan) {
    let (dir, _) = three_files();
    let link = dir.path().join("link.txt");
    symlink("sub/c.txt", &link).unwrap();
    let plan = plan_rewrite("Old", "New", &[&link], &PlanOptions::default()).unwrap();
    assert_eq!((plan.changes.len(), &plan.changes[0].path), (1, &link));
    (dir, link, plan)
}

#[test]
fn an_apply_to_a_link_writes_beside_its_target() {
    let (dir, link, plan) = linked();
    let target = dir.path().join("sub/c.txt");
    let err = apply_with(&plan, |_| {
        assert_eq!(fs::read_to_string(&target).unwrap(), "New C\n");
        only_file_with(&dir.path().join("sub"), ".c.txt.recast.bak");
        Err(injected(&dir))
    })
    .unwrap_err();
    assert!(err.to_string().ends_with("injected"), "{err}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "Old C\n");
    apply_changes(&plan).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "New C\n");
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("sub/c.txt"));
    let names: Vec<String> = tree(dir.path()).into_keys().collect();
    assert_eq!(names, ["a.txt", "b.txt", "link.txt", "sub/c.txt"]);
}

#[test]
fn a_link_that_leads_elsewhere_after_it_was_read_ends_the_apply() {
    type Disturb = fn(&Path);
    let cases: [(&str, Disturb); 3] = [
        ("replaced by something else", |link| {
            fs::remove_file(link).unwrap();
            symlink("a.txt", link).unwrap();
        }),
        ("replaced by something else", |link| {
            fs::remove_file(link).unwrap();
            fs::write(link, "Old C\n").unwrap();
        }),
        ("deleted", |link| fs::remove_file(link).unwrap()),
    ];
    for (change, disturb) in cases {
        let (dir, link, plan) = linked();
        disturb(&link);
        let err = apply_changes(&plan).unwrap_err();
        let Error::FileChanged { path, change: said } = &err else { panic!("{err}") };
        assert_eq!((path, *said), (&link, change));
        assert_eq!(fs::read_to_string(dir.path().join("sub/c.txt")).unwrap(), "Old C\n");
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "Old A\n");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_rename_to_another_file_system_is_a_copy() {
    let (here, there) = (TempDir::new().unwrap(), TempDir::new_in("/dev/shm").unwrap());
    let device = |dir: &TempDir| fs::metadata(dir.path()).unwrap().dev();
    assert_ne!(device(&here), device(&there), "both are on one file system");
    let (src, dst) = (here.path().join("src"), there.path().join("dst"));
    fs::write(&src, "text\n").unwrap();
    rename_with_exdev_fallback(&src, &dst).unwrap();
    assert_eq!(tree(there.path()), as_tree(&[("dst", "text\n")]));
    assert_eq!(tree(here.path()), as_tree(&[]));
}

/// A copy deletes what is in its way, so it is no answer to every error.
#[test]
fn a_rename_that_is_refused_is_not_a_copy() {
    let dir = TempDir::new().unwrap();
    let locked = dir.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("src"), "text\n").unwrap();
    fs::write(dir.path().join("dst"), "kept\n").unwrap();
    set_mode(&locked, 0o500);
    let err = rename_with_exdev_fallback(&locked.join("src"), &dir.path().join("dst")).unwrap_err();
    set_mode(&locked, 0o755);
    assert_eq!(err.kind(), ErrorKind::PermissionDenied);
    assert_eq!(tree(dir.path()), as_tree(&[("dst", "kept\n"), ("locked/src", "text\n")]));
}

#[test]
fn a_copy_that_replaces_a_rename_leaves_one_file() {
    let dir = TempDir::new().unwrap();
    let (src, dst) = (dir.path().join("src"), dir.path().join("dst"));
    fs::write(&src, "text\n").unwrap();
    xattr::set(&src, "user.origin", b"here").unwrap();
    set_mode(&src, 0o440);
    // A rollback copies over the text that the apply wrote.
    fs::write(&dst, "a longer text\n").unwrap();
    copy_and_remove(&src, &dst).unwrap();
    assert_eq!(tree(dir.path()), as_tree(&[("dst", "text\n")]));
    assert_eq!(mode_of(&dst), 0o440);
    assert_eq!(xattr::get(&dst, "user.origin").unwrap().unwrap(), b"here");

    // Nothing to copy from, and nothing to copy to.
    assert_eq!(copy_and_remove(&src, &dst).unwrap_err().kind(), ErrorKind::NotFound);
    fs::write(&src, "text\n").unwrap();
    let into_missing = copy_and_remove(&src, &dir.path().join("missing/dst")).unwrap_err();
    assert_eq!(into_missing.kind(), ErrorKind::NotFound);
    assert_eq!(fs::read_to_string(&src).unwrap(), "text\n");
}
