//! The arguments of the tools. What several tools take is written once here,
//! and its comment is the text that a client sees.

use std::collections::BTreeMap;
use std::path::PathBuf;

use recast_core::{
    AllowedRoots, PatternOptions, PlanOptions, SearchOptions, TextEdit, WalkOptions, json,
};
use rmcp::model::JsonObject;
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Which files a call reads, and how much it may find.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct ScanArgs {
    pub hidden: bool,
    /// Mostly build output.
    pub no_ignore: bool,
    /// Rewrites targets outside `paths` too.
    pub follow_symlinks: bool,
    pub types: Vec<String>,
    pub types_not: Vec<String>,
    pub globs: Vec<String>,
    pub at_least: Option<usize>,
    pub at_most: Option<usize>,
    pub max_bytes: u64,
    pub max_files: usize,
    pub max_scan: usize,
    /// Fail instead of skipping.
    pub strict: bool,
}

impl Default for ScanArgs {
    fn default() -> Self {
        let options = PlanOptions::default();
        Self {
            hidden: false,
            no_ignore: false,
            follow_symlinks: false,
            types: vec![],
            types_not: vec![],
            globs: vec![],
            at_least: options.at_least,
            at_most: options.at_most,
            max_bytes: options.max_bytes,
            max_files: options.max_files,
            max_scan: options.max_scan,
            strict: options.strict,
        }
    }
}

impl ScanArgs {
    fn walk_options(&self, allowed_roots: &AllowedRoots) -> WalkOptions {
        WalkOptions {
            hidden: self.hidden,
            no_ignore: self.no_ignore,
            follow_symlinks: self.follow_symlinks,
            types: self.types.clone(),
            types_not: self.types_not.clone(),
            globs: self.globs.clone(),
            language: None,
            allowed_roots: allowed_roots.clone(),
        }
    }
}

/// How a pattern is read.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct MatchArgs {
    pub literal: bool,
    pub word: bool,
    pub ignore_case: bool,
    pub single_line: bool,
}

impl MatchArgs {
    fn pattern_options(&self) -> PatternOptions {
        PatternOptions {
            literal: self.literal,
            word: self.word,
            ignore_case: self.ignore_case,
            single_line: self.single_line,
        }
    }
}

/// What a rewrite may write, and what it reports.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct WriteArgs {
    pub expect: Option<String>,
    pub allow_syntax_errors: bool,
    /// The other links keep the old text.
    pub split_hard_links: bool,
    pub max_diff_bytes: usize,
}

impl Default for WriteArgs {
    fn default() -> Self {
        Self {
            expect: None,
            allow_syntax_errors: false,
            split_hard_links: false,
            max_diff_bytes: json::DEFAULT_MAX_DIFF_BYTES,
        }
    }
}

impl WriteArgs {
    /// The options of a rewrite whose tool does not check for growth itself.
    pub fn plan_options(&self, scan: &ScanArgs, allowed_roots: &AllowedRoots) -> PlanOptions {
        PlanOptions {
            pattern_options: PatternOptions::default(),
            walk_options: scan.walk_options(allowed_roots),
            at_least: scan.at_least,
            at_most: scan.at_most,
            allow_non_convergent: true,
            allow_syntax_errors: self.allow_syntax_errors,
            split_hard_links: self.split_hard_links,
            max_bytes: scan.max_bytes,
            max_files: scan.max_files,
            max_scan: scan.max_scan,
            strict: scan.strict,
        }
    }
}

/// Arguments shared by `recast_preview` and `recast_apply`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct RewriteArgs {
    /// Regex with lookaround. `.` matches a newline too.
    #[serde(default)]
    pub pattern: Option<String>,
    /// Required without a script. `$1` and `${name}` are groups, unless
    /// `literal`.
    #[serde(default)]
    pub replacement: Option<String>,
    /// In place of `pattern`, `replacement` and their options. Each has to
    /// match the original text, without overlap.
    #[serde(default)]
    pub edits: Option<Vec<EditArgs>>,
    /// Rhai code that returns the replacement, from `whole` and `captures[1]`.
    #[serde(default)]
    pub script_source: Option<String>,
    #[serde(default)]
    pub script_path: Option<PathBuf>,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    /// Only after a refusal, when the replacement keeps the match and adds to
    /// it.
    #[serde(default)]
    pub allow_non_convergent: bool,
    #[serde(flatten)]
    pub matching: MatchArgs,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

impl RewriteArgs {
    pub fn plan_options(&self, allowed_roots: &AllowedRoots) -> PlanOptions {
        PlanOptions {
            pattern_options: self.matching.pattern_options(),
            allow_non_convergent: self.allow_non_convergent,
            ..self.write.plan_options(&self.scan, allowed_roots)
        }
    }

    /// The arguments of this call that a list of edits takes the place of.
    pub fn given_for_one_edit(&self) -> Vec<&'static str> {
        [
            ("pattern", self.pattern.is_some()),
            ("replacement", self.replacement.is_some()),
            ("script_source", self.script_source.is_some()),
            ("script_path", self.script_path.is_some()),
            ("literal", self.matching.literal),
            ("word", self.matching.word),
            ("ignore_case", self.matching.ignore_case),
            ("single_line", self.matching.single_line),
            ("allow_non_convergent", self.allow_non_convergent),
        ]
        .into_iter()
        .filter_map(|(name, is_given)| is_given.then_some(name))
        .collect()
    }
}

// Without a doc comment, which would be a text in the schema.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditArgs {
    pub pattern: String,
    pub replacement: String,
    #[serde(default)]
    pub literal: bool,
    #[serde(default)]
    pub word: bool,
    #[serde(default)]
    pub ignore_case: bool,
    #[serde(default = "TextEdit::default_at_least")]
    pub at_least: usize,
    #[serde(default)]
    pub allow_non_convergent: bool,
}

impl From<EditArgs> for TextEdit {
    fn from(edit: EditArgs) -> Self {
        Self {
            pattern: edit.pattern,
            replacement: edit.replacement,
            literal: edit.literal,
            word: edit.word,
            ignore_case: edit.ignore_case,
            at_least: edit.at_least,
            allow_non_convergent: edit.allow_non_convergent,
        }
    }
}

/// Arguments for `recast_structural`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct StructuralArgs {
    /// rust, ts, tsx, js, python, bash, go, json or markdown. Without `types`
    /// only its files are read.
    pub lang: String,
    /// Tree-sitter query, or give `ast_pattern`.
    #[serde(default)]
    pub query: Option<String>,
    /// Source code with `$NAME` for a node and `$$$NAME` for several.
    #[serde(default)]
    pub ast_pattern: Option<String>,
    pub template: String,
    #[serde(default)]
    pub include_leading_attrs: bool,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    #[serde(default)]
    pub apply: bool,
    /// Only after a refusal.
    #[serde(default)]
    pub allow_non_convergent: bool,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

impl StructuralArgs {
    pub fn plan_options(&self, allowed_roots: &AllowedRoots) -> PlanOptions {
        PlanOptions {
            allow_non_convergent: self.allow_non_convergent,
            ..self.write.plan_options(&self.scan, allowed_roots)
        }
    }
}

/// Arguments for `recast_rename`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RenameArgs {
    pub renames: BTreeMap<String, String>,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    #[serde(default)]
    pub apply: bool,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

/// Arguments for `recast_batch`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct BatchArgs {
    pub rewrites: Vec<BatchArgsRule>,
    #[serde(default)]
    pub apply: bool,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BatchArgsRule {
    pub paths: Vec<PathBuf>,
    pub rename: BTreeMap<String, String>,
}

/// Arguments for `recast_search`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SearchArgs {
    /// Regex with lookaround. `.` matches a newline too.
    #[serde(default)]
    pub pattern: Option<String>,
    /// rust, ts, tsx, js, python, bash, go, json or markdown. Without `types`
    /// only its files are read.
    #[serde(default)]
    pub lang: Option<String>,
    /// Tree-sitter query, with `lang`.
    #[serde(default)]
    pub query: Option<String>,
    /// Source code with `$NAME` and `$$$NAME`, with `lang`.
    #[serde(default)]
    pub ast_pattern: Option<String>,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    #[serde(flatten)]
    pub matching: MatchArgs,
    #[serde(flatten)]
    pub scan: ScanArgs,
}

impl SearchArgs {
    pub fn search_options(&self, allowed_roots: &AllowedRoots) -> SearchOptions {
        SearchOptions {
            pattern_options: self.matching.pattern_options(),
            walk_options: self.scan.walk_options(allowed_roots),
            at_least: self.scan.at_least,
            at_most: self.scan.at_most,
            max_bytes: self.scan.max_bytes,
            max_files: self.scan.max_files,
            max_scan: self.scan.max_scan,
            strict: self.scan.strict,
        }
    }
}

fn default_paths() -> Vec<PathBuf> {
    vec![PathBuf::from(".")]
}

/// Leave out what says nothing to a caller: the comment on the Rust type, the
/// size of a number, a default that is empty, and that an unknown name is
/// refused, which holds for every tool.
pub fn shorten_schema(schema: &mut JsonObject) {
    schema.remove("description");
    drop_noise(schema);
}

fn drop_noise(schema: &mut JsonObject) {
    let is_empty = |value: &Value| match value {
        Value::Null | Value::Bool(false) => true,
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        _ => false,
    };
    schema.retain(|key, value| match key.as_str() {
        "$schema" | "format" | "minimum" => false,
        "additionalProperties" => *value != Value::Bool(false),
        "default" => !is_empty(value),
        _ => true,
    });
    for (key, value) in schema {
        let Value::Object(value) = value else { continue };
        if ["properties", "$defs"].contains(&key.as_str()) {
            value.values_mut().filter_map(Value::as_object_mut).for_each(drop_noise);
        } else {
            drop_noise(value);
        }
    }
}
