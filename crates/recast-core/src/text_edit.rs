//! One edit of a list: a pattern, what replaces it, and its own options.

use std::path::Path;

use crate::digest::DigestBuilder;
use crate::error::Result;
use crate::near_miss::NearPatterns;
use crate::pattern::{CompiledPattern, PatternOptions};
use crate::rename::{Edit, splice};

/// A pattern and its replacement, for a list of edits that are made in one
/// pass.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(deny_unknown_fields))]
pub struct TextEdit {
    pub pattern: String,
    pub replacement: String,
    #[cfg_attr(feature = "serde", serde(default))]
    pub literal: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub word: bool,
    #[cfg_attr(feature = "serde", serde(default))]
    pub ignore_case: bool,
    /// How many matches this edit has to find over all files.
    #[cfg_attr(feature = "serde", serde(default = "TextEdit::default_at_least"))]
    pub at_least: usize,
    /// Skip the convergence check for this edit.
    #[cfg_attr(feature = "serde", serde(default))]
    pub allow_non_convergent: bool,
}

impl TextEdit {
    /// An edit has to match unless it says otherwise.
    pub fn default_at_least() -> usize {
        1
    }

    fn options(&self) -> PatternOptions {
        PatternOptions {
            literal: self.literal,
            word: self.word,
            ignore_case: self.ignore_case,
            single_line: false,
        }
    }

    pub(crate) fn compile(&self) -> Result<CompiledEdit> {
        let pattern = CompiledPattern::compile(&self.pattern, &self.replacement, &self.options())?;
        Ok(CompiledEdit { source: self.clone(), pattern })
    }

    pub(crate) fn add_to_digest(&self, digest: &mut DigestBuilder) {
        digest.str_field("pattern", &self.pattern);
        digest.str_field("replacement", &self.replacement);
        digest.bool_field("literal", self.literal);
        digest.bool_field("word", self.word);
        digest.bool_field("ignore_case", self.ignore_case);
        digest.opt_usize_field("at_least", Some(self.at_least));
        digest.bool_field("allow_non_convergent", self.allow_non_convergent);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledEdit {
    source: TextEdit,
    pattern: CompiledPattern,
}

impl CompiledEdit {
    pub(crate) fn at_least(&self) -> usize {
        self.source.at_least
    }

    /// Every match in `before`, the text of `path`. Refused if this edit alone
    /// would match its own result.
    pub(crate) fn edits(&self, path: &Path, before: &str) -> Result<Vec<Edit>> {
        let edits = self.pattern.edits(before)?;
        if !self.source.allow_non_convergent && edits.iter().any(|edit| edit.changes(before)) {
            self.pattern.check_growth(path, &splice(before, &edits))?;
        }
        Ok(edits)
    }

    pub(crate) fn near_patterns(&self) -> NearPatterns {
        NearPatterns::of_pattern(&self.source.pattern, &self.source.options())
    }
}
