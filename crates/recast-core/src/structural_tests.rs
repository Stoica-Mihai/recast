#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::path::Path;

use super::*;
use crate::error::Error;
use crate::plan::PlanOutcome;

#[test]
fn rename_identifier_via_query() {
    let source = "fn old_name() { old_name(); }";
    let out = structural_rewrite(
        Language::Rust,
        source,
        r#"((identifier) @id (#eq? @id "old_name"))"#,
        "new_name",
    )
    .unwrap();
    assert_eq!(out.text, "fn new_name() { new_name(); }");
    assert_eq!(out.matches, 2);
}

#[test]
fn template_substitutes_captures() {
    let source = "fn foo() {}\nfn bar() {}";
    let out = structural_rewrite(
        Language::Rust,
        source,
        r#"(function_item name: (identifier) @name) @root"#,
        "fn ${name}_renamed() {}",
    )
    .unwrap();
    assert_eq!(out.text, "fn foo_renamed() {}\nfn bar_renamed() {}");
    assert_eq!(out.matches, 2);
}

#[test]
fn unknown_capture_name_in_template_is_error() {
    let source = "fn foo() {}";
    let err = structural_rewrite(
        Language::Rust,
        source,
        r#"(function_item name: (identifier) @name) @root"#,
        "fn ${nonexistent}() {}",
    )
    .unwrap_err();
    assert!(matches!(err, Error::StructuralTemplate(_)));
}

#[test]
fn invalid_query_returns_query_error() {
    let source = "fn foo() {}";
    let err = structural_rewrite(Language::Rust, source, "(((((", "irrelevant").unwrap_err();
    assert!(matches!(err, Error::StructuralQuery(_)));
}

#[test]
fn query_error_includes_line_column_and_caret() {
    let err = structural_rewrite(
        Language::Rust,
        "fn foo() {}",
        "(not_a_real_node_kind) @x",
        "irrelevant",
    )
    .unwrap_err();
    let Error::StructuralQuery(msg) = err else { panic!("wrong error variant: {err:?}") };
    assert!(msg.contains("line 1"), "no line info: {msg}");
    assert!(msg.contains("column"), "no column info: {msg}");
    assert!(msg.contains("^"), "no caret: {msg}");
    assert!(
        msg.contains("not_a_real_node_kind") || msg.contains("unknown node type"),
        "no useful detail: {msg}"
    );
}

#[test]
fn unparseable_ast_pattern_mentions_substitution() {
    let err =
        structural_rewrite_friendly(Language::Rust, "fn foo() {}", "fn $$$ broken", "irrelevant")
            .unwrap_err();
    let Error::StructuralQuery(msg) = err else { panic!("wrong error variant: {err:?}") };
    assert!(msg.contains("not valid rust source after metavar substitution"), "{msg}");
}

#[test]
fn no_matches_returns_unchanged_source() {
    let source = "fn foo() {}";
    let out =
        structural_rewrite(Language::Rust, source, r#"((identifier) @id (#eq? @id "zzz"))"#, "bar")
            .unwrap();
    assert_eq!(out.text, source);
    assert_eq!(out.matches, 0);
}

const FOO_QUERY: &str = r#"(function_item name: (identifier) @n (#eq? @n "foo")) @root"#;

#[test]
fn include_leading_attrs_swallows_stacked_attrs_and_doc() {
    let source = "/// doc\n#[test]\n#[cfg(x)]\nfn foo() {}\nfn bar() {}\n";
    let out = structural_rewrite_attrs(Language::Rust, source, FOO_QUERY, "", true).unwrap();
    assert!(!out.text.contains("#[test]"), "attr survived: {:?}", out.text);
    assert!(!out.text.contains("#[cfg(x)]"), "attr survived: {:?}", out.text);
    assert!(!out.text.contains("/// doc"), "doc survived: {:?}", out.text);
    assert!(out.text.contains("fn bar() {}"), "sibling lost: {:?}", out.text);
}

#[test]
fn without_flag_leaves_orphaned_attrs() {
    let source = "#[test]\nfn foo() {}\nfn bar() {}\n";
    let out = structural_rewrite_attrs(Language::Rust, source, FOO_QUERY, "", false).unwrap();
    assert!(out.text.contains("#[test]"), "attr should remain when flag off: {:?}", out.text);
}

#[test]
fn include_leading_attrs_handles_multiple_adjacent_deletes() {
    let source = "fn keep_above() {}\n#[test]\nfn drop_a() {}\n#[test]\nfn drop_b() {}\nfn keep_below() {}\n";
    let query = r#"((function_item name: (identifier) @n) @root (#match? @n "^drop_"))"#;
    let out = structural_rewrite_attrs(Language::Rust, source, query, "", true).unwrap();
    assert_eq!(out.matches, 2);
    assert!(!out.text.contains("#[test]"), "orphaned attr survived: {:?}", out.text);
    assert!(out.text.contains("fn keep_above() {}"), "keep_above lost: {:?}", out.text);
    assert!(out.text.contains("fn keep_below() {}"), "keep_below lost: {:?}", out.text);
    assert!(!out.text.contains("drop_a"), "drop_a survived: {:?}", out.text);
    assert!(!out.text.contains("drop_b"), "drop_b survived: {:?}", out.text);
}

/// What is left of `source` once `foo` is deleted with what belongs to it.
fn without_foo(source: &str) -> String {
    structural_rewrite_attrs(Language::Rust, source, FOO_QUERY, "", true).unwrap().text
}

#[test]
fn a_doc_comment_or_an_attribute_goes_with_the_item_unless_a_blank_line_is_between() {
    for line_end in ["\n", "\r\n"] {
        for leading in ["/// doc", "/** doc */", "/**\n * doc\n */", "#[test]"] {
            let leading = leading.replace('\n', line_end);
            let item = format!("fn foo() {{}}{line_end}");
            let source = format!("{leading}{line_end}{item}");
            assert_eq!(without_foo(&source), line_end, "{source:?}");
            for blank in ["", "  "] {
                for count in [1, 2] {
                    let blank = format!("{blank}{line_end}").repeat(count);
                    let kept = format!("{leading}{line_end}{blank}");
                    let source = format!("{kept}{item}");
                    assert_eq!(without_foo(&source), format!("{kept}{line_end}"), "{source:?}");
                }
            }
        }
    }
    // Only what is above the blank line stays.
    let source = "/// a\n\n/// b\n#[test]\nfn foo() {}\n";
    assert_eq!(without_foo(source), "/// a\n\n\n");
}

/// `//!` and `/*! */` are about the module, and four slashes or three stars
/// make an ordinary comment.
#[test]
fn a_comment_that_is_no_doc_comment_of_the_item_stays() {
    for comment in ["//! doc", "/*! doc */", "// text", "/* text */", "//// text", "/*** text */"] {
        for gap in ["\n", "\n\n", "\r\n"] {
            let source = format!("{comment}{gap}fn foo() {{}}\n");
            assert_eq!(without_foo(&source), format!("{comment}{gap}\n"), "{source:?}");
        }
    }
}

#[test]
fn overlapping_matches_are_skipped() {
    let source = "fn a() {}";
    let out =
        structural_rewrite(Language::Rust, source, r#"(function_item) @root"#, "EMPTY").unwrap();
    assert_eq!(out.text, "EMPTY");
    assert_eq!(out.matches, 1);
}

#[test]
fn language_from_name_parses_rust() {
    assert!(matches!(Language::from_name("rust"), Ok(Language::Rust)));
    assert!(matches!(Language::from_name("Rust"), Ok(Language::Rust)));
    assert!(matches!(Language::from_name("zzz"), Err(Error::UnknownLanguage(_))));
}

#[test]
fn language_from_path_maps_rust_extension() {
    assert!(matches!(Language::from_path(Path::new("foo.rs")), Some(Language::Rust)));
    assert!(matches!(Language::from_path(Path::new("a/b/c.rs")), Some(Language::Rust)));
}

#[test]
fn count_error_nodes_clean_source_is_zero() {
    assert_eq!(count_error_nodes(Language::Rust, "fn f() {}"), 0);
    assert_eq!(count_error_nodes(Language::Rust, "fn f() { let x = 1; }"), 0);
}

#[test]
fn count_error_nodes_flags_unbalanced_source() {
    assert!(count_error_nodes(Language::Rust, "fn f() {") > 0);
    assert!(count_error_nodes(Language::Rust, "fn f() { let x = ") > 0);
}

#[test]
fn guard_syntax_passes_clean_rewrite() {
    let before = "fn a() {}\nfn b() {}\n";
    let after = "fn a() {}\n";
    assert!(guard_syntax(Path::new("x.rs"), before, after).is_ok());
}

#[test]
fn guard_syntax_rejects_stranded_brace() {
    let before = "fn a() {\n    body();\n}\n";
    let after = "    body();\n}\n";
    let err = guard_syntax(Path::new("x.rs"), before, after).unwrap_err();
    let Error::SyntaxRegression { lang, new_errors, .. } = err else {
        panic!("wrong variant: {err:?}");
    };
    assert_eq!(lang, "rust");
    assert!(new_errors >= 1);
}

#[test]
fn plan_structural_rejects_template_breakage() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(dir.path().join("a.rs"), "fn a() {}\n").unwrap();
    let err = plan_structural_rewrite(
        Language::Rust,
        "(function_item) @root",
        "fn x( {",
        &[dir.path()],
        &PlanOptions::default(),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, Error::SyntaxRegression { .. }), "{err:?}");
}

#[test]
fn plan_structural_zero_matches_violates_default_guard() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(dir.path().join("a.rs"), "struct Foo {}\n").unwrap();
    let err = plan_structural_rewrite(
        Language::Rust,
        "(function_item) @root",
        "fn replaced() {}",
        &[dir.path()],
        &PlanOptions::default(),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, Error::TooFewMatches { found: 0, required: 1, .. }), "{err:?}");
}

#[test]
fn plan_structural_zero_matches_allowed_with_at_least_zero() {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(dir.path().join("a.rs"), "struct Foo {}\n").unwrap();
    let opts = PlanOptions { at_least: Some(0), ..Default::default() };
    let plan = plan_structural_rewrite(
        Language::Rust,
        "(function_item) @root",
        "fn replaced() {}",
        &[dir.path()],
        &opts,
        false,
    )
    .unwrap();
    assert_eq!(plan.outcome, PlanOutcome::AlreadyApplied);
    assert_eq!(plan.total_matches, 0);
}

#[test]
fn a_deeply_nested_ellipsis_still_collapses_to_one_capture() {
    let pattern = format!("fn f(x: {}$$$T) {{}}", "&".repeat(400));
    let query = compile_friendly_query(Language::Rust, &pattern).unwrap();
    assert_eq!(query.matches("@T").count(), 1, "{query}");
    assert!(query.contains("(_) @T"), "{query}");
}

/// Guards the cost of `EllipsisIndex`, which exists to stop `emit_node`
/// re-walking each node's subtree. That was quadratic in depth: 394 ms
/// at depth 3200 locally, quadrupling per doubling, so depth 8000 cost
/// about 2.5 s. Linear it is single-digit milliseconds, and the budget
/// below leaves room for a CI machine an order of magnitude slower.
#[test]
fn compiling_a_deep_pattern_is_not_quadratic() {
    let pattern = format!("fn f(x: {}u8) {{}}", "&".repeat(8000));
    let start = std::time::Instant::now();
    let query = compile_friendly_query(Language::Rust, &pattern).unwrap();
    let elapsed = start.elapsed();
    assert!(!query.is_empty());
    assert!(
        elapsed < std::time::Duration::from_secs(1),
        "depth-8000 pattern took {elapsed:?}; the per-node subtree walk is probably back"
    );
}

#[test]
fn guard_syntax_ignores_preexisting_errors() {
    let before = "fn a( {\n";
    let after = "fn b( {\n";
    assert!(guard_syntax(Path::new("x.rs"), before, after).is_ok());
}

#[test]
fn friendly_pattern_renames_function() {
    let source = "fn old_one() {}\nfn other() { old_one(); }";
    let out =
        structural_rewrite_friendly(Language::Rust, source, "fn old_one() {}", "fn new_one() {}")
            .unwrap();
    assert_eq!(out.text, "fn new_one() {}\nfn other() { old_one(); }");
    assert_eq!(out.matches, 1);
}

#[test]
fn friendly_pattern_captures_metavar() {
    let source = "fn foo() {}\nfn bar() {}";
    let out =
        structural_rewrite_friendly(Language::Rust, source, "fn $NAME() {}", "fn ${NAME}_v2() {}")
            .unwrap();
    assert_eq!(out.text, "fn foo_v2() {}\nfn bar_v2() {}");
    assert_eq!(out.matches, 2);
}

#[test]
fn friendly_pattern_unparseable_returns_query_error() {
    let err =
        structural_rewrite_friendly(Language::Rust, "fn foo() {}", "fn $$$ broken", "irrelevant")
            .unwrap_err();
    assert!(matches!(err, Error::StructuralQuery(_)));
}

#[test]
fn friendly_pattern_ellipsis_matches_any_args_and_body() {
    let source = "fn foo() {}\nfn bar(x: u32, y: u32) { println!(\"hi {x} {y}\"); }\n";
    // Ellipsis captures the whole wrapper node (parens or braces
    // included), so the template must NOT re-add `(...)` / `{...}`
    // around `$ARGS` / `$BODY`.
    let out = structural_rewrite_friendly(
        Language::Rust,
        source,
        "fn $NAME($$$ARGS) { $$$BODY }",
        "fn ${NAME}_v2$ARGS $BODY",
    )
    .unwrap();
    assert_eq!(out.matches, 2);
    assert!(out.text.contains("fn foo_v2()"), "got: {}", out.text);
    assert!(out.text.contains("fn bar_v2(x: u32, y: u32)"), "got: {}", out.text);
    assert!(out.text.contains("println!(\"hi {x} {y}\")"), "got: {}", out.text);
}

#[test]
fn friendly_pattern_ellipsis_preserves_body_text() {
    let source = "fn greet() { println!(\"hi\"); let n = 1 + 2; }\n";
    let out = structural_rewrite_friendly(
        Language::Rust,
        source,
        "fn $NAME() { $$$BODY }",
        "fn ${NAME}_renamed() $BODY",
    )
    .unwrap();
    assert_eq!(out.matches, 1);
    assert!(out.text.contains("fn greet_renamed()"));
    assert!(out.text.contains("println!(\"hi\")"));
    assert!(out.text.contains("let n = 1 + 2"));
}

#[test]
fn template_preserves_non_ascii_literal_bytes() {
    // Regression: the template scanner walked bytes and pushed each as
    // `char`, which mojibaked every multibyte UTF-8 sequence. With the
    // fix the literal `\u{e9}` (0xC3 0xA9) round-trips unchanged.
    let source = "fn foo() {}";
    let out = structural_rewrite(
        Language::Rust,
        source,
        r#"(function_item name: (identifier) @name) @root"#,
        "fn ${name}_\u{e9}() {}",
    )
    .unwrap();
    assert_eq!(out.text, "fn foo_\u{e9}() {}");
    assert_eq!(out.matches, 1);
}

#[test]
fn ast_pattern_preserves_non_ascii_literal_bytes() {
    // Regression for the byte-walker in `substitute_metavars`: a literal
    // non-ASCII codepoint in an `--ast` pattern must survive the
    // metavar-substitution preprocess intact.
    let source = "// \u{e9}\nfn foo() {}";
    let out = structural_rewrite_friendly(
        Language::Rust,
        source,
        "fn $NAME() {}",
        "fn ${NAME}_\u{e9}() {}",
    )
    .unwrap();
    assert_eq!(out.text, "// \u{e9}\nfn foo_\u{e9}() {}");
    assert_eq!(out.matches, 1);
}

#[test]
fn friendly_pattern_no_matches_leaves_source_intact() {
    let source = "fn foo() {}";
    let out = structural_rewrite_friendly(
        Language::Rust,
        source,
        "struct $NAME {}",
        "struct ${NAME}V2 {}",
    )
    .unwrap();
    assert_eq!(out.text, source);
    assert_eq!(out.matches, 0);
}

#[cfg(feature = "lang-rust")]
mod search_tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    use crate::search::SearchOptions;
    use crate::structural::plan_structural_search;

    #[test]
    fn structural_search_finds_function_definitions() {
        let source = "fn foo() {}\nfn bar() {}";
        let results = structural_search(
            Language::Rust,
            source,
            r#"(function_item name: (identifier) @name) @root"#,
        )
        .unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].line, 1);
        assert_eq!(results[1].line, 2);
        assert!(results[0].snippet.contains("fn foo"));
        assert!(results[1].snippet.contains("fn bar"));
    }

    #[test]
    fn structural_search_primary_capture_is_root() {
        let source = "fn foo() {}";
        let results = structural_search(
            Language::Rust,
            source,
            r#"(function_item name: (identifier) @name) @root"#,
        )
        .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].capture.as_deref(), Some("root"));
    }

    #[test]
    fn structural_search_no_matches_returns_empty() {
        let source = "struct Foo {}";
        let results =
            structural_search(Language::Rust, source, r#"(function_item) @root"#).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn plan_structural_search_multi_file() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.rs"), "fn foo() {}\nfn bar() {}").unwrap();
        fs::write(dir.path().join("b.rs"), "struct Baz {}").unwrap();

        let opts = SearchOptions { at_least: Some(0), ..Default::default() };
        let plan = plan_structural_search(
            Language::Rust,
            r#"(function_item) @root"#,
            &[dir.path()],
            &opts,
        )
        .unwrap();

        assert_eq!(plan.total_matches, 2);
        assert_eq!(plan.files.len(), 1);
        assert_eq!(plan.files[0].matches.len(), 2);
        assert_eq!(plan.files_scanned, 2);
    }

    #[test]
    fn plan_structural_search_guard_fires() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.rs"), "struct Foo {}").unwrap();

        let err = plan_structural_search(
            Language::Rust,
            r#"(function_item) @root"#,
            &[dir.path()],
            &SearchOptions::default(),
        )
        .unwrap_err();
        assert!(matches!(err, crate::error::Error::TooFewMatches { .. }));
    }
}
