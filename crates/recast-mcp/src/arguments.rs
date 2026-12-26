//! The arguments of the tools. What several tools take is written once here,
//! and its comment is the text that a client sees.

use std::collections::BTreeMap;
use std::path::PathBuf;

use recast_core::{PatternOptions, PlanOptions, SearchOptions, WalkOptions, json};
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which files a call reads, and how much it may find.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct ScanArgs {
    /// Also dot files.
    pub hidden: bool,
    /// Ignored files are mostly build output.
    pub no_ignore: bool,
    /// Rewrites the target, also outside `paths`.
    pub follow_symlinks: bool,
    pub types: Vec<String>,
    pub types_not: Vec<String>,
    pub globs: Vec<String>,
    pub at_least: Option<usize>,
    pub at_most: Option<usize>,
    pub max_bytes: u64,
    pub max_files: usize,
    pub max_scan: usize,
    /// Fail on a file that would be skipped.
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
    fn walk_options(&self) -> WalkOptions {
        WalkOptions {
            hidden: self.hidden,
            no_ignore: self.no_ignore,
            follow_symlinks: self.follow_symlinks,
            types: self.types.clone(),
            types_not: self.types_not.clone(),
            globs: self.globs.clone(),
        }
    }
}

/// How a pattern is read.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct MatchArgs {
    pub literal: bool,
    /// Whole words only.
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
    /// `digest` of the preview; refuse if the files changed since.
    pub expect: Option<String>,
    pub allow_syntax_errors: bool,
    /// The other links keep the old text.
    pub split_hard_links: bool,
    /// 0 leaves out the diffs.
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
    pub fn plan_options(&self, scan: &ScanArgs) -> PlanOptions {
        PlanOptions {
            pattern_options: PatternOptions::default(),
            walk_options: scan.walk_options(),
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
    pub pattern: String,
    /// `$1` and `${name}` are groups, unless `literal`.
    #[serde(default)]
    pub replacement: String,
    /// Rhai code that returns the replacement, from `whole` and `captures[1]`.
    #[serde(default)]
    pub script_source: Option<String>,
    #[serde(default)]
    pub script_path: Option<PathBuf>,
    /// Folders, files or globs.
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    /// Set it only after a refusal, when the replacement keeps the match and
    /// adds text to it.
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
    pub fn plan_options(&self) -> PlanOptions {
        PlanOptions {
            pattern_options: self.matching.pattern_options(),
            allow_non_convergent: self.allow_non_convergent,
            ..self.write.plan_options(&self.scan)
        }
    }
}

/// Arguments for `recast_structural`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct StructuralArgs {
    /// rust, ts, tsx, js, python, bash, go, json or markdown.
    pub lang: String,
    /// Tree-sitter query. Give this or `ast_pattern`.
    #[serde(default)]
    pub query: Option<String>,
    /// Source code with `$NAME` for a node and `$$$NAME` for several.
    #[serde(default)]
    pub ast_pattern: Option<String>,
    /// `$NAME` and `${NAME}` are captures.
    pub template: String,
    /// Also match the `#[attr]` and doc comments directly above.
    #[serde(default)]
    pub include_leading_attrs: bool,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    /// Write. The default is a preview.
    #[serde(default)]
    pub apply: bool,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

/// Arguments for `recast_rename`.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct RenameArgs {
    /// Old name to new name.
    pub renames: BTreeMap<String, String>,
    #[serde(default = "default_paths")]
    pub paths: Vec<PathBuf>,
    /// Write. The default is a preview.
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
    /// Write. The default is a preview.
    #[serde(default)]
    pub apply: bool,
    #[serde(flatten)]
    pub scan: ScanArgs,
    #[serde(flatten)]
    pub write: WriteArgs,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct BatchArgsRule {
    pub paths: Vec<PathBuf>,
    /// Old name to new name.
    pub rename: BTreeMap<String, String>,
}

/// Arguments for `recast_search`.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct SearchArgs {
    /// Regex with lookaround. `.` matches a newline too.
    #[serde(default)]
    pub pattern: Option<String>,
    /// rust, ts, tsx, js, python, bash, go, json or markdown.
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
    pub fn search_options(&self) -> SearchOptions {
        SearchOptions {
            pattern_options: self.matching.pattern_options(),
            walk_options: self.scan.walk_options(),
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
