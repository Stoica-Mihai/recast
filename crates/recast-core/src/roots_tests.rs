#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::fs;

use tempfile::TempDir;

use super::*;

/// The one glob in `typed`, below a folder that exists.
fn glob(dir: &TempDir, typed: &str) -> Roots {
    let mut all = Roots::split(&[dir.path().join(typed)], &WalkOptions::default()).unwrap();
    assert_eq!(all.len(), 1, "{typed}");
    all.pop().unwrap()
}

#[test]
fn a_walk_enters_only_folders_that_can_lead_to_a_match() {
    let dir = TempDir::new().unwrap();
    for (typed, entered, passed_over) in [
        ("*.rs", &[][..], &["a", "a/b"][..]),
        ("s*/*.rs", &["src"], &["a", "src/b"]),
        ("s*/b/*.rs", &["src", "src/b"], &["a", "src/a", "src/b/b"]),
        ("s*/**/*.rs", &["src", "src/b", "src/b/c"], &["a"]),
        ("**/s*/*.rs", &["a", "a/b/c"], &[]),
        // The braces hide a `/`, so nothing can be ruled out.
        ("{a/b,c}/*.rs", &["a", "a/b", "c", "d"], &[]),
        ("{a,{b/c,d}}/*.rs", &["a", "b", "b/c", "e"], &[]),
        ("{a,b}/*.rs", &["a", "b"], &["c", "a/b"]),
        ("[a/b]c/*.rs", &["ac", "d"], &[]),
        // A folder that matches is entered to the bottom.
        ("s*", &["src", "src/a/b"], &["a"]),
    ] {
        let roots = glob(&dir, typed);
        for folder in entered {
            assert!(roots.admits(&dir.path().join(folder), true), "{typed} passes over {folder}");
        }
        for folder in passed_over {
            assert!(!roots.admits(&dir.path().join(folder), true), "{typed} enters {folder}");
        }
    }
}

#[test]
fn a_file_is_admitted_only_by_a_match() {
    let dir = TempDir::new().unwrap();
    let roots = glob(&dir, "s*/**/*.rs");
    for (file, expected) in [
        ("src/a.rs", true),
        ("src/a/b.rs", true),
        ("src/a.txt", false),
        ("src", false),
        ("a/a.rs", false),
        ("src/a.rs/inside.txt", true),
    ] {
        assert_eq!(roots.admits(&dir.path().join(file), false), expected, "{file}");
    }
}

#[test]
fn a_glob_starts_in_the_last_folder_that_exists() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("src/[id]")).unwrap();
    fs::write(dir.path().join("src/a*"), "").unwrap();
    let start = |typed: &str| {
        let start = start_of(&dir.path().join(typed));
        start.strip_prefix(dir.path()).unwrap().display().to_string()
    };
    assert_eq!(start("src/*.rs"), "src");
    assert_eq!(start("src/[id]/*.rs"), "src/[id]");
    assert_eq!(start("missing/**/*.rs"), "");
    // These are no globs.
    assert_eq!(start("src/a*"), "src/a*");
    assert_eq!(start("src/[id]/missing.rs"), "src/[id]/missing.rs");
    assert_eq!(start("missing"), "missing");
    assert_eq!(start_of(Path::new("no such *")), Path::new("."));
}

#[test]
fn the_plain_paths_share_one_walk() {
    let dir = TempDir::new().unwrap();
    let typed = ["a", "*.rs", "b", "*.txt"].map(|name| dir.path().join(name));
    let opts = WalkOptions::default();
    let all = Roots::split(&typed, &opts).unwrap();
    let paths: Vec<Vec<PathBuf>> = all.iter().map(|roots| roots.paths.clone()).collect();
    let here = vec![dir.path().to_path_buf()];
    assert_eq!(paths, [vec![typed[0].clone(), typed[2].clone()], here.clone(), here]);
    assert!(all[0].glob.is_none());

    // No path at all is one walk too, and a glob alone adds none.
    assert_eq!(Roots::split::<PathBuf>(&[], &opts).unwrap().len(), 1);
    assert_eq!(Roots::split(&typed[1..2], &opts).unwrap().len(), 1);
}

#[test]
fn with_a_glob_filter_only_the_named_files_share_a_walk() {
    let dir = TempDir::new().unwrap();
    let typed = ["1.txt", "a", "2.txt", "b", "*.rs"].map(|name| dir.path().join(name));
    let [first, a, second, b, _] = typed.clone();
    for folder in [&a, &b] {
        fs::create_dir(folder).unwrap();
    }
    let paths = |opts: &WalkOptions| -> Vec<Vec<PathBuf>> {
        Roots::split(&typed, opts).unwrap().into_iter().map(|roots| roots.paths).collect()
    };
    let here = vec![dir.path().to_path_buf()];
    let with_glob = WalkOptions { globs: vec!["!sub".to_owned()], ..Default::default() };
    let files = vec![first.clone(), second.clone()];
    assert_eq!(paths(&with_glob), [files, vec![a.clone()], vec![b.clone()], here.clone()]);
    // A type is the same wherever the walk starts.
    let with_type = WalkOptions { types: vec!["rust".to_owned()], ..Default::default() };
    assert_eq!(paths(&with_type), [vec![first, a, second, b], here]);
}
