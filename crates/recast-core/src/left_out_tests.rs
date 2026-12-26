#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::os::unix::fs::symlink;

use tempfile::TempDir;

use super::*;
use crate::walker::find_files;

/// A folder with these files. Each holds its own path.
fn tree(paths: &[&str]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for path in paths {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, path).unwrap();
    }
    dir
}

/// What a run over `roots` below `dir` leaves out, as paths below `dir`.
fn left_out(dir: &TempDir, roots: &[&str], opts: &WalkOptions, budget: &mut Budget) -> Vec<String> {
    let roots: Vec<PathBuf> = roots.iter().map(|root| dir.path().join(root)).collect();
    let searched = find_files(&roots, opts).unwrap().files;
    let searched: Vec<&FoundFile> = searched.iter().collect();
    let [roots] = &Roots::split(&roots, opts).unwrap()[..] else { panic!("more than one walk") };
    find_left_out(roots, opts, &searched, 1000, budget)
        .unwrap()
        .into_iter()
        .map(|LeftOutFile { file, reason }| {
            let path = file.path.strip_prefix(dir.path()).unwrap().display().to_string();
            match reason {
                LeftOutReason::Ignored => path,
                LeftOutReason::Hidden => format!("{path} (hidden)"),
                LeftOutReason::HiddenAndIgnored => format!("{path} (both)"),
            }
        })
        .collect()
}

#[test]
fn what_a_run_searched_is_not_listed_and_the_rest_comes_nearest_first() {
    let dir = tree(&["a.txt", "src/b.txt", "src/.c.txt", "out/deep/d.txt", "z.log", ".e/f.txt"]);
    fs::write(dir.path().join(".gitignore"), "out\n*.log\n").unwrap();
    let found = left_out(&dir, &["."], &WalkOptions::default(), &mut Budget::new());
    let expected = [
        ".gitignore (hidden)",
        "z.log",
        ".e/f.txt (hidden)",
        "src/.c.txt (hidden)",
        "out/deep/d.txt",
    ];
    assert_eq!(found, expected);

    // A root is searched because it was named, whatever its name.
    let opts = WalkOptions::default();
    assert_eq!(left_out(&dir, &[".e", "a.txt"], &opts, &mut Budget::new()), [""; 0]);
}

#[test]
fn a_file_is_left_out_for_what_is_switched_off() {
    let dir = tree(&["a.txt", ".b.txt", "out/c.txt", "out/.d.txt", ".e/f.txt", ".e/g.log"]);
    fs::write(dir.path().join(".ignore"), "out\n*.log\n").unwrap();
    let with = |hidden: bool, no_ignore: bool| {
        let globs = vec!["!.ignore".to_owned()];
        let opts = WalkOptions { hidden, no_ignore, globs, ..WalkOptions::default() };
        left_out(&dir, &["."], &opts, &mut Budget::new())
    };
    let neither = [
        ".b.txt (hidden)",
        ".e/f.txt (hidden)",
        ".e/g.log (both)",
        "out/.d.txt (both)",
        "out/c.txt",
    ];
    assert_eq!(with(false, false), neither);
    assert_eq!(with(true, false), [".e/g.log", "out/.d.txt", "out/c.txt"]);
    let hidden =
        [".b.txt (hidden)", ".e/f.txt (hidden)", ".e/g.log (hidden)", "out/.d.txt (hidden)"];
    assert_eq!(with(false, true), hidden);
    assert_eq!(with(true, true), [""; 0]);
}

#[test]
fn a_glob_in_place_of_a_path_holds_here_too() {
    let dir = tree(&["src/.a.txt", "src/.b.rs", "src/deep/.c.txt", ".d.txt"]);
    let opts = WalkOptions { globs: vec!["!*.rs".to_owned()], ..WalkOptions::default() };
    fs::write(dir.path().join("src/x.txt"), "").unwrap();
    let found = |glob: &str| left_out(&dir, &[glob], &opts, &mut Budget::new());
    // `src/deep` matches, so everything in it is meant.
    assert_eq!(found("src/*"), ["src/.a.txt (hidden)", "src/deep/.c.txt (hidden)"]);
    assert_eq!(found("s*/*.txt"), ["src/.a.txt (hidden)"]);
}

#[test]
fn the_globs_and_types_of_the_run_hold_here_too() {
    let dir = tree(&["out/a.rs", "out/b.txt", "out/vendor/c.rs"]);
    fs::write(dir.path().join(".ignore"), "out\n").unwrap();
    let globs = |globs: &[&str]| WalkOptions {
        globs: globs.iter().map(|&glob| glob.to_owned()).collect(),
        ..WalkOptions::default()
    };
    let rust = WalkOptions { types: vec!["rust".to_owned()], ..WalkOptions::default() };
    let not_rust = WalkOptions { types_not: vec!["rust".to_owned()], ..WalkOptions::default() };
    for (opts, expected) in [
        (rust, vec!["out/a.rs", "out/vendor/c.rs"]),
        (not_rust, vec![".ignore (hidden)", "out/b.txt"]),
        (globs(&["*.rs"]), vec!["out/a.rs", "out/vendor/c.rs"]),
        (globs(&["*.rs", "!vendor"]), vec!["out/a.rs"]),
        (globs(&["!out"]), vec![".ignore (hidden)"]),
    ] {
        assert_eq!(left_out(&dir, &["."], &opts, &mut Budget::new()), expected, "{opts:?}");
    }
}

#[test]
fn no_link_and_no_version_control_is_entered() {
    let dir = tree(&[".git/config", "out/.svn/entries", "out/.jj/x", "out/a.txt"]);
    let outside = tree(&["b.txt"]);
    symlink(outside.path(), dir.path().join("out/folder")).unwrap();
    symlink(outside.path().join("b.txt"), dir.path().join("out/file")).unwrap();
    fs::write(dir.path().join(".gitignore"), "out\n").unwrap();
    let found = left_out(&dir, &["."], &WalkOptions::default(), &mut Budget::new());
    assert_eq!(found, [".gitignore (hidden)", "out/a.txt"]);
}

#[test]
fn a_file_that_two_roots_reach_is_listed_once() {
    let dir = tree(&["src/.a.txt", "src/b.txt"]);
    let opts = WalkOptions::default();
    let found = left_out(&dir, &["src", "src/../src", "."], &opts, &mut Budget::new());
    assert_eq!(found, ["src/.a.txt (hidden)"]);
}

#[test]
fn the_budget_counts_what_the_run_did_not_enter() {
    // Two folders and two files are left out. The searched ones are free.
    let dir = tree(&["a.txt", "src/b.txt", ".x/.y/c.txt", ".x/d.txt"]);
    let opts = WalkOptions::default();
    let mut enough = Budget { entries: 4, bytes: 1000, is_exhausted: false };
    let whole = left_out(&dir, &["."], &opts, &mut enough);
    assert_eq!(whole, [".x/d.txt (hidden)", ".x/.y/c.txt (hidden)"]);
    assert_eq!((enough.entries, enough.is_exhausted), (0, false));

    let mut short = Budget { entries: 3, bytes: 1000, is_exhausted: false };
    assert_eq!(left_out(&dir, &["."], &opts, &mut short), [".x/d.txt (hidden)"]);
    assert!(short.is_exhausted);
}

/// A folder was read up to a limit, and what lay past it was never missed.
#[test]
fn a_folder_that_is_not_read_to_its_end_is_an_incomplete_search() {
    let opts = WalkOptions { globs: vec!["!*.png".to_owned()], ..WalkOptions::default() };
    let search = |dir: &TempDir, entries: usize| {
        let mut budget = Budget { entries, bytes: 1000, is_exhausted: false };
        (left_out(dir, &["."], &opts, &mut budget).len(), budget.is_exhausted)
    };
    let three = tree(&[".a", ".b", ".c"]);
    // The folders above a searched file add some room, so nothing is searched here.
    assert_eq!(search(&three, 3), (3, false));
    assert_eq!(search(&three, 2), (2, true));

    // The files that a filter leaves out use up no budget.
    let pictures: Vec<String> = (0..20).map(|n| format!("{n}.png")).collect();
    let pictures = tree(&pictures.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(search(&pictures, 20), (0, false));
    assert_eq!(search(&pictures, 5), (0, true));
}

#[test]
fn the_budget_counts_bytes_and_passes_over_a_file_the_run_would_not_read() {
    let dir = tree(&[]);
    fs::write(dir.path().join(".exact"), [b'x'; 1000]).unwrap();
    let mut large = Budget { entries: 10, bytes: 1000, is_exhausted: false };
    let opts = WalkOptions::default();
    assert_eq!(left_out(&dir, &["."], &opts, &mut large), [".exact (hidden)"]);
    let dir = tree(&[]);
    fs::write(dir.path().join(".a"), [b'x'; 1001]).unwrap();
    fs::write(dir.path().join(".b"), [b'x'; 60]).unwrap();
    fs::write(dir.path().join(".c"), [b'x'; 40]).unwrap();
    let opts = WalkOptions::default();
    let mut enough = Budget { entries: 10, bytes: 100, is_exhausted: false };
    assert_eq!(left_out(&dir, &["."], &opts, &mut enough), [".b (hidden)", ".c (hidden)"]);
    assert_eq!((enough.bytes, enough.is_exhausted), (0, false));

    let mut short = Budget { entries: 10, bytes: 99, is_exhausted: false };
    assert_eq!(left_out(&dir, &["."], &opts, &mut short), [".b (hidden)"]);
    assert!(short.is_exhausted);
}
