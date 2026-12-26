#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::fs;

use tempfile::TempDir;

use super::*;

#[test]
fn walker_collects_files_and_skips_directories() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.txt"), b"hello").unwrap();
    fs::create_dir(root.join("nested")).unwrap();
    fs::write(root.join("nested/b.txt"), b"hello").unwrap();
    let files = walk_paths(&[root], &WalkOptions::default()).unwrap();
    assert_eq!(files.len(), 2);
    assert!(files.iter().any(|p| p.ends_with("a.txt")));
    assert!(files.iter().any(|p| p.ends_with("b.txt")));
}

#[test]
fn walker_respects_gitignore_by_default() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join(".gitignore"), b"ignored.txt\n").unwrap();
    fs::write(root.join("ignored.txt"), b"x").unwrap();
    fs::write(root.join("kept.txt"), b"x").unwrap();
    let files = walk_paths(&[root], &WalkOptions::default()).unwrap();
    assert!(files.iter().any(|p| p.ends_with("kept.txt")));
    assert!(!files.iter().any(|p| p.ends_with("ignored.txt")));
}

#[test]
fn walker_no_ignore_lists_gitignored_files() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join(".gitignore"), b"ignored.txt\n").unwrap();
    fs::write(root.join("ignored.txt"), b"x").unwrap();
    let opts = WalkOptions { no_ignore: true, ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(files.iter().any(|p| p.ends_with("ignored.txt")));
}

#[test]
fn walker_type_select_keeps_only_matching_lang() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.rs"), b"x").unwrap();
    fs::write(root.join("b.md"), b"x").unwrap();
    fs::write(root.join("c.toml"), b"x").unwrap();
    let opts = WalkOptions { types: vec!["rust".into()], ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(files.iter().any(|p| p.ends_with("a.rs")));
    assert!(!files.iter().any(|p| p.ends_with("b.md")));
    assert!(!files.iter().any(|p| p.ends_with("c.toml")));
}

#[test]
fn walker_type_negate_excludes_lang() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.rs"), b"x").unwrap();
    fs::write(root.join("b.md"), b"x").unwrap();
    let opts = WalkOptions { types_not: vec!["markdown".into()], ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(files.iter().any(|p| p.ends_with("a.rs")));
    assert!(!files.iter().any(|p| p.ends_with("b.md")));
}

#[test]
fn walker_glob_include_only_rust_files() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.rs"), b"x").unwrap();
    fs::write(root.join("b.md"), b"x").unwrap();
    let opts = WalkOptions { globs: vec!["*.rs".into()], ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(files.iter().any(|p| p.ends_with("a.rs")));
    assert!(!files.iter().any(|p| p.ends_with("b.md")));
}

#[test]
fn walker_skips_symlinks_by_default() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("real.txt"), b"x").unwrap();
    symlink(root.join("real.txt"), root.join("link.txt")).unwrap();
    let files = walk_paths(&[root], &WalkOptions::default()).unwrap();
    assert!(files.iter().any(|p| p.ends_with("real.txt")));
    assert!(!files.iter().any(|p| p.ends_with("link.txt")));
}

#[test]
fn walker_follow_symlinks_lists_a_link_and_its_target_once_as_the_target() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("the_real_file.txt"), b"x").unwrap();
    symlink(root.join("the_real_file.txt"), root.join("link.txt")).unwrap();
    let opts = WalkOptions { follow_symlinks: true, ..Default::default() };
    assert_eq!(walk_paths(&[root], &opts).unwrap(), [root.join("the_real_file.txt")]);
}

#[test]
fn a_file_reached_by_two_spellings_is_listed_once_by_the_shortest() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/a.txt"), b"x").unwrap();
    let plain = root.join("src");
    for other in [root.join("src/../src"), root.join("./src"), root.to_path_buf(), plain.clone()] {
        for roots in [[&plain, &other], [&other, &plain]] {
            let files = walk_paths(&roots, &WalkOptions::default()).unwrap();
            assert_eq!(files.len(), 1, "{roots:?}");
            assert_eq!(files[0].as_os_str(), root.join("src/a.txt").as_os_str(), "{roots:?}");
        }
    }
}

#[test]
fn a_link_named_as_a_path_gives_way_to_its_target() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let target = root.join("the_real_file.txt");
    let link = root.join("link.txt");
    fs::write(&target, b"x").unwrap();
    symlink(&target, &link).unwrap();
    let opts = WalkOptions::default();
    assert_eq!(walk_paths(&[&link, &target], &opts).unwrap(), [target.as_path()]);
    assert_eq!(walk_paths(&[&target, &link], &opts).unwrap(), [target.as_path()]);
    assert_eq!(walk_paths(&[&link], &opts).unwrap(), [link.as_path()]);
}

#[test]
fn a_file_under_a_linked_folder_and_the_folder_itself_is_listed_once() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("source")).unwrap();
    fs::write(root.join("source/a.txt"), b"x").unwrap();
    symlink(root.join("source"), root.join("ln")).unwrap();
    let roots = [root.join("source"), root.join("ln")];
    let files = walk_paths(&roots, &WalkOptions::default()).unwrap();
    assert_eq!(files, [root.join("ln/a.txt")]);
}

#[test]
fn paths_are_resolved_once_per_root_not_once_per_file() {
    use std::cell::Cell;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src/deep")).unwrap();
    for i in 0..50 {
        fs::write(root.join(format!("src/{i}.txt")), b"x").unwrap();
        fs::write(root.join(format!("src/deep/{i}.txt")), b"x").unwrap();
    }
    let src = root.join("src");
    for (roots, follow_symlinks, expected) in [
        (vec![root], false, 1),
        (vec![root, &src], false, 2),
        (vec![root, &src, &src], false, 2),
        (vec![root], true, 100),
    ] {
        let resolved = Cell::new(0);
        let opts = WalkOptions { follow_symlinks, ..Default::default() };
        let all = &Roots::split(&roots, &opts).unwrap()[0];
        let found = distinct_files(&Walk::filtered(all, &opts).unwrap(), |p| {
            resolved.set(resolved.get() + 1);
            fs::canonicalize(p)
        });
        let files = found.unwrap().files;
        assert_eq!((files.len(), resolved.get()), (100, expected), "{roots:?} {follow_symlinks}");
    }
}

#[test]
fn two_hard_links_are_two_files() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("a.txt"), b"x").unwrap();
    fs::hard_link(root.join("a.txt"), root.join("b.txt")).unwrap();
    let files = walk_paths(&[root, &root.join("a.txt")], &WalkOptions::default()).unwrap();
    assert_eq!(files, [root.join("a.txt"), root.join("b.txt")]);
}

#[test]
fn a_missing_path_beside_an_existing_one_is_an_error() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), b"x").unwrap();
    let roots = [dir.path().to_path_buf(), dir.path().join("missing")];
    let message = walk_paths(&roots, &WalkOptions::default()).unwrap_err().to_string();
    assert!(message.contains("missing: No such file or directory"), "{message}");
}

#[test]
fn walker_does_not_loop_on_symlink_cycle_when_following() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("real.txt"), b"x").unwrap();
    symlink(root.join("link_b"), root.join("link_a")).unwrap();
    symlink(root.join("link_a"), root.join("link_b")).unwrap();
    let opts = WalkOptions { follow_symlinks: true, ..Default::default() };
    let found = find_files(&[root], &opts).unwrap();
    let paths: Vec<PathBuf> = found.files.iter().map(|file| file.path.clone()).collect();
    assert_eq!(paths, [root.join("real.txt")]);
    let unreadable: Vec<&PathBuf> = found.unreadable.values().map(|entry| &entry.path).collect();
    assert_eq!(unreadable, [&root.join("link_a"), &root.join("link_b")]);
    let message = walk_paths(&[root], &opts).unwrap_err().to_string();
    assert!(message.contains("Too many levels of symbolic links"), "{message}");
}

#[test]
fn walker_handles_broken_symlink_without_panic() {
    // Dangling symlink: target doesn't exist. The walker must yield a
    // walk error (or skip silently) but never panic.
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("real.txt"), b"x").unwrap();
    symlink(root.join("does_not_exist"), root.join("dangling")).unwrap();
    let opts = WalkOptions { follow_symlinks: true, ..Default::default() };
    // Two roots reach the link, and it is reported once beside the file.
    let found = find_files(&[root.to_path_buf(), root.join("../").join(root)], &opts).unwrap();
    let names = |paths: Vec<&Path>| -> Vec<String> {
        paths.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
    };
    assert_eq!(names(found.files.iter().map(|f| f.path.as_path()).collect()), ["real.txt"]);
    let unreadable = found.unreadable.values().map(|entry| entry.path.as_path()).collect();
    assert_eq!(names(unreadable), ["dangling"]);
    let message = walk_paths(&[root], &opts).unwrap_err().to_string();
    assert!(message.contains("dangling: No such file or directory"), "{message}");
    // Default (no-follow) walk must succeed and skip the dangling link.
    let files = walk_paths(&[root], &WalkOptions::default()).unwrap();
    assert!(files.iter().any(|p| p.ends_with("real.txt")));
    assert!(!files.iter().any(|p| p.ends_with("dangling")));
}

#[test]
fn walker_follows_symlinks_to_outside_root_when_enabled() {
    // Symlink whose target lives outside the walker root. With
    // follow_symlinks=true the linked file is included (ignore's
    // default behavior). With follow_symlinks=false the link is
    // skipped, so nothing outside the root leaks in.
    use std::os::unix::fs::symlink;

    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("secret.txt"), b"hi").unwrap();

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("inside.txt"), b"x").unwrap();
    symlink(outside.path().join("secret.txt"), root.join("link.txt")).unwrap();

    let no_follow = walk_paths(&[root], &WalkOptions::default()).unwrap();
    assert!(!no_follow.iter().any(|p| p.ends_with("link.txt")));

    let follow =
        walk_paths(&[root], &WalkOptions { follow_symlinks: true, ..Default::default() }).unwrap();
    assert!(follow.iter().any(|p| p.ends_with("link.txt")));
}

#[test]
fn walker_follow_symlinks_still_honors_gitignore() {
    // Following symlinks must not bypass .gitignore filtering: an
    // ignored target should remain hidden whether reached directly or
    // via a symlink.
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join(".gitignore"), b"ignored.txt\n").unwrap();
    fs::write(root.join("ignored.txt"), b"x").unwrap();
    symlink(root.join("ignored.txt"), root.join("link.txt")).unwrap();
    let opts = WalkOptions { follow_symlinks: true, ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(!files.iter().any(|p| p.ends_with("ignored.txt")));
}

/// The name of such a link says nothing about where it leads.
#[test]
fn a_followed_link_does_not_lead_into_version_control_from_outside() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    fs::create_dir_all(root.join(".git/hooks")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    for name in [".git/config", ".git/hooks/pre-commit", "docs/a.txt"] {
        fs::write(root.join(name), b"x").unwrap();
    }
    symlink(root.join(".git"), root.join("to_git")).unwrap();
    symlink(root.join(".git/hooks"), root.join("to_hooks")).unwrap();
    symlink(root.join(".git/config"), root.join("to_config")).unwrap();
    symlink(root.join("docs"), root.join("to_docs")).unwrap();
    symlink(root.join(".git/hooks"), root.join(".git/to_hooks")).unwrap();
    let opts = WalkOptions { follow_symlinks: true, hidden: true, ..Default::default() };
    let below = |start: &Path| -> Vec<PathBuf> {
        let files = find_files(&[start], &opts).unwrap().files;
        let mut found: Vec<PathBuf> =
            files.iter().map(|f| f.identity.strip_prefix(&root).unwrap().to_path_buf()).collect();
        found.sort();
        found
    };
    assert_eq!(below(&root), [Path::new("docs/a.txt")]);
    // Inside it, or through a link that is named, nothing is left out.
    let inside = [Path::new(".git/config"), Path::new(".git/hooks/pre-commit")];
    assert_eq!(below(&root.join(".git")), inside);
    assert_eq!(below(&root.join("to_git")), inside);
}

#[test]
fn walker_glob_negate_excludes_vendor() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("vendor")).unwrap();
    fs::write(root.join("src/a.rs"), b"x").unwrap();
    fs::write(root.join("vendor/b.rs"), b"x").unwrap();
    let opts = WalkOptions { globs: vec!["!vendor/**".into()], ..Default::default() };
    let files = walk_paths(&[root], &opts).unwrap();
    assert!(files.iter().any(|p| p.ends_with("src/a.rs")));
    assert!(!files.iter().any(|p| p.ends_with("vendor/b.rs")));
}
