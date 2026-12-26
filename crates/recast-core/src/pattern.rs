//! Regex compilation and the convergence (idempotency) check.
//!
//! [`CompiledPattern`] wraps a compiled pattern plus its
//! parsed replacement. [`CompiledPattern::is_convergent`] tests whether
//! the replacement without its group references would re-match the
//! pattern; if so, the rewrite is non-convergent and the planner will
//! reject it.

use std::path::Path;

use crate::error::{Error, Result};
use crate::matcher::{Groups, Matcher};
use crate::rename::Edit;
use crate::replacement::Replacement;

/// Knobs controlling how a pattern string is compiled into a regex.
///
/// - `literal` - treat the pattern (and replacement) as plain text;
///   metacharacters are escaped.
/// - `ignore_case` - case-insensitive matching.
/// - `single_line` - disable the implicit `(?s)`. With it off (the
///   default), `.` matches `\n`, which is what most LLM-driven rewrites
///   expect.
/// - `word` - match only whole words, wrapping the pattern as
///   `\b{start-half}(?:PATTERN)\b{end-half}`. These are *half*
///   boundaries: unlike `\b` they require only a non-word character (or
///   the haystack edge) on their own side, so a pattern whose own edges
///   are non-word - `\.unwrap\(\)`, `-foo-` - stays matchable instead of
///   becoming impossible. This is what `rg --word-regexp` does; plain
///   `\b(?:...)\b` is not the same thing and was measured to differ.
#[derive(Debug, Clone, Default)]
pub struct PatternOptions {
    pub literal: bool,
    pub ignore_case: bool,
    pub single_line: bool,
    pub word: bool,
}

/// A compiled regex paired with its replacement template. Construct with
/// [`CompiledPattern::compile`]; use [`CompiledPattern::is_convergent`]
/// to check the idempotency invariant before scanning.
#[derive(Debug, Clone)]
pub struct CompiledPattern {
    matcher: Matcher,
    replacement: Replacement,
}

impl CompiledPattern {
    /// Compile `pattern` into a regex and parse `replacement` for later
    /// substitution. Returns [`crate::Error::InvalidRegex`] on syntax errors
    /// and [`crate::Error::UnknownGroup`] when the replacement refers to a
    /// group the pattern does not have. Pass `""` when it is never expanded.
    pub fn compile(pattern: &str, replacement: &str, opts: &PatternOptions) -> Result<Self> {
        let escaped = if opts.literal { regex::escape(pattern) } else { pattern.to_owned() };
        let source = if opts.word {
            format!(r"\b{{start-half}}(?:{escaped})\b{{end-half}}")
        } else {
            escaped
        };
        let matcher = Matcher::compile(&source, opts)?;
        let replacement = if opts.literal {
            Replacement::literal(replacement)
        } else {
            Replacement::parse(replacement, &matcher.group_names())?
        };
        Ok(Self { matcher, replacement })
    }

    pub(crate) fn matcher(&self) -> &Matcher {
        &self.matcher
    }

    /// Append the replacement text for one match to `dst`: as written in
    /// literal mode, with capture references filled in otherwise.
    pub(crate) fn expand(&self, groups: &Groups<'_>, dst: &mut String) {
        self.replacement.expand(groups, dst);
    }

    /// Every match in `text`, with what replaces it.
    pub(crate) fn edits(&self, text: &str) -> Result<Vec<Edit>> {
        self.matcher
            .captures_iter(text)
            .map(|found| {
                let (range, groups) = found?;
                let mut replacement = String::new();
                self.expand(&groups, &mut replacement);
                Ok(Edit { start: range.start, end: range.end, replacement })
            })
            .collect()
    }

    /// Refuse the rewrite of `path` into `after` if a second run would match
    /// again, and say whether the replacement or its surroundings do.
    pub(crate) fn check_growth(&self, path: &Path, after: &str) -> Result<()> {
        let extra = self.matcher.count(after)?;
        let path = path.to_path_buf();
        match extra {
            0 => Ok(()),
            _ if self.is_convergent() => Err(Error::NonConvergentContext { path, extra }),
            _ => Err(Error::NonConvergentReplacement { path, extra, whole_words_help: true }),
        }
    }

    /// True when the pattern is convergent given its replacement: re-applying
    /// the rewrite to its own output produces no further match. Catches
    /// non-idempotent rewrites such as `a` to `aa`. False when the pattern is
    /// too complex to tell.
    pub fn is_convergent(&self) -> bool {
        self.matcher.is_match(self.replacement.text()).is_ok_and(|found| !found)
    }
}

#[cfg(test)]
#[path = "pattern_tests.rs"]
mod tests;
