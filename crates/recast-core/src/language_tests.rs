//! What each language can do, in a build that has it. No test here needs a
//! language that the build may lack.
#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::plan::plan_rewrite;

/// For each language in this build: a file, its text, and a piece of it
/// without which the text does not parse.
const BREAKABLE: &[(&str, &str, &str)] = &[
    #[cfg(feature = "lang-rust")]
    ("a.rs", "fn a() {}\n", "}"),
    #[cfg(feature = "lang-ts")]
    ("a.ts", "f(1);\n", ")"),
    #[cfg(feature = "lang-ts")]
    ("a.tsx", "f(1);\n", ")"),
    #[cfg(feature = "lang-js")]
    ("a.js", "f(1);\n", ")"),
    #[cfg(feature = "lang-python")]
    ("a.py", "x = (1)\n", ")"),
    #[cfg(feature = "lang-bash")]
    ("a.sh", "if true; then echo a; fi\n", "fi"),
    #[cfg(feature = "lang-go")]
    ("a.go", "package a\n\nfunc b() {}\n", "}"),
    #[cfg(feature = "lang-json")]
    ("a.json", "{\"a\": 1}\n", "}"),
];

/// A build with only Go, Bash, JSON or Markdown had no guard, because the
/// condition for it listed the other four languages.
#[test]
fn every_language_in_the_build_has_the_syntax_guard() {
    for (name, text, piece) in BREAKABLE {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(name), text).unwrap();
        let opts = PlanOptions::default();
        let pattern = regex::escape(piece);
        let broken = plan_rewrite(&pattern, "", &[dir.path()], &opts).unwrap_err();
        assert!(matches!(broken, Error::SyntaxRegression { .. }), "{name}: {broken}");

        let opts = PlanOptions { allow_syntax_errors: true, ..opts };
        let plan = plan_rewrite(&pattern, "", &[dir.path()], &opts).unwrap();
        assert_eq!(plan.changes.len(), 1, "{name}");
    }
}

#[test]
fn language_from_path_returns_none_for_unknown_extension() {
    assert!(Language::from_path(Path::new("foo.txt")).is_none());
    assert!(Language::from_path(Path::new("foo.toml")).is_none());
}

#[test]
fn language_from_path_returns_none_without_extension() {
    assert!(Language::from_path(Path::new("Makefile")).is_none());
    assert!(Language::from_path(Path::new("noext")).is_none());
}

#[test]
fn guard_syntax_skips_unknown_extension() {
    assert!(guard_syntax(Path::new("notes.txt"), "fn a() {", "fn a() {{").is_ok());
}

#[cfg(feature = "lang-ts")]
#[test]
fn language_from_path_disambiguates_tsx() {
    assert!(matches!(Language::from_path(Path::new("a.tsx")), Some(Language::Tsx)));
    assert!(matches!(Language::from_path(Path::new("a.ts")), Some(Language::TypeScript)));
}

#[cfg(feature = "lang-js")]
#[test]
fn language_from_path_jsx_is_javascript() {
    assert!(matches!(Language::from_path(Path::new("a.jsx")), Some(Language::JavaScript)));
    assert!(matches!(Language::from_path(Path::new("a.mjs")), Some(Language::JavaScript)));
}

#[cfg(feature = "lang-ts")]
#[test]
fn typescript_rename_function() {
    let source = "function oldName(): void {}\nconst x = oldName();";
    let out = structural_rewrite(
        Language::TypeScript,
        source,
        r#"((identifier) @id (#eq? @id "oldName"))"#,
        "newName",
    )
    .unwrap();
    assert!(out.text.contains("function newName"));
    assert!(out.text.contains("newName()"));
    assert_eq!(out.matches, 2);
}

#[cfg(feature = "lang-js")]
#[test]
fn javascript_rename_identifier() {
    let source = "const oldName = 1;\nconsole.log(oldName);";
    let out = structural_rewrite(
        Language::JavaScript,
        source,
        r#"((identifier) @id (#eq? @id "oldName"))"#,
        "newName",
    )
    .unwrap();
    assert!(out.text.contains("const newName"));
    assert!(out.text.contains("console.log(newName)"));
    assert_eq!(out.matches, 2);
}

#[cfg(feature = "lang-bash")]
#[test]
fn bash_rename_identifier() {
    let source = "old_var=1\necho $old_var\n";
    let out = structural_rewrite(
        Language::Bash,
        source,
        r#"((variable_name) @id (#eq? @id "old_var"))"#,
        "new_var",
    )
    .unwrap();
    assert!(out.text.contains("new_var=1"));
    assert!(out.text.contains("$new_var"));
}

#[cfg(feature = "lang-go")]
#[test]
fn go_rename_function() {
    let source = "package main\n\nfunc oldFn() int { return 1 }\n\nfunc main() { oldFn() }\n";
    let out = structural_rewrite(
        Language::Go,
        source,
        r#"((identifier) @id (#eq? @id "oldFn"))"#,
        "newFn",
    )
    .unwrap();
    assert!(out.text.contains("func newFn"));
    assert!(out.text.contains("newFn()"));
}

#[cfg(feature = "lang-json")]
#[test]
fn json_rename_string_value() {
    let source = r#"{"name": "old", "kind": "thing"}"#;
    let out = structural_rewrite(
        Language::Json,
        source,
        r#"((string_content) @s (#eq? @s "old"))"#,
        "new",
    )
    .unwrap();
    assert_eq!(out.text, r#"{"name": "new", "kind": "thing"}"#);
}

#[cfg(feature = "lang-md")]
#[test]
fn markdown_rewrite_inline_text() {
    let source = "# Hello\n\nThis is foo. Replace foo.\n";
    let out =
        structural_rewrite(Language::Markdown, source, r#"((inline) @line)"#, "REPLACED").unwrap();
    assert!(out.matches >= 1);
}

#[cfg(feature = "lang-python")]
#[test]
fn python_rename_function() {
    let source = "def old_one():\n    return 1\n\nold_one()\n";
    let out = structural_rewrite(
        Language::Python,
        source,
        r#"((identifier) @id (#eq? @id "old_one"))"#,
        "new_one",
    )
    .unwrap();
    assert!(out.text.contains("def new_one"));
    assert!(out.text.contains("\nnew_one()"));
    assert_eq!(out.matches, 2);
}
