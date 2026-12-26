//! A compiled pattern on the engine it needs: the `regex` crate, or
//! `fancy-regex` for lookaround, which the first one does not have.

use std::ops::Range;

use crate::error::{Error, Result};
use crate::pattern::PatternOptions;

/// The steps that looking for one match may take with lookaround. The default
/// of the library, a hundredth of this, was passed in a text of 700 KB.
const STEP_LIMIT: usize = 100_000_000;

/// The text of each group of a match, the whole match first. `None` is a group
/// that took no part in it.
pub(crate) type Groups<'t> = Vec<Option<&'t str>>;

type Results<'a, T> = Box<dyn Iterator<Item = Result<T>> + 'a>;

#[derive(Debug, Clone)]
pub(crate) enum Matcher {
    Plain(regex::Regex),
    LookAround(fancy_regex::Regex),
}

impl Matcher {
    pub(crate) fn compile(source: &str, opts: &PatternOptions) -> Result<Self> {
        Self::compile_with_limit(source, opts, STEP_LIMIT)
    }

    fn compile_with_limit(source: &str, opts: &PatternOptions, step_limit: usize) -> Result<Self> {
        let plain = regex::RegexBuilder::new(source)
            .case_insensitive(opts.ignore_case)
            .dot_matches_new_line(!opts.single_line)
            .multi_line(true)
            .build();
        match plain {
            Ok(regex) => Ok(Self::Plain(regex)),
            Err(_) if has_lookaround(source) && moves_match_start(source) => {
                let message = r"`\K` is not supported".to_owned();
                Err(Error::InvalidRegex(regex::Error::Syntax(message)))
            }
            Err(_) if has_lookaround(source) => fancy_regex::RegexBuilder::new(source)
                .case_insensitive(opts.ignore_case)
                .dot_matches_new_line(!opts.single_line)
                .multi_line(true)
                .backtrack_limit(step_limit)
                .build()
                .map(Self::LookAround)
                .map_err(|error| Error::InvalidRegex(regex::Error::Syntax(error.to_string()))),
            Err(error) => Err(error.into()),
        }
    }

    /// The name of each group, the whole match first.
    pub(crate) fn group_names(&self) -> Vec<Option<&str>> {
        match self {
            Self::Plain(regex) => regex.capture_names().collect(),
            Self::LookAround(regex) => regex.capture_names().collect(),
        }
    }

    pub(crate) fn is_match(&self, text: &str) -> Result<bool> {
        match self {
            Self::Plain(regex) => Ok(regex.is_match(text)),
            Self::LookAround(regex) => regex.is_match(text).map_err(too_complex),
        }
    }

    pub(crate) fn find_iter<'a>(&'a self, text: &'a str) -> Results<'a, Range<usize>> {
        match self {
            Self::Plain(regex) => Box::new(regex.find_iter(text).map(|found| Ok(found.range()))),
            Self::LookAround(regex) => {
                Box::new(regex.find_iter(text).map(|found| Ok(found.map_err(too_complex)?.range())))
            }
        }
    }

    pub(crate) fn count(&self, text: &str) -> Result<usize> {
        self.find_iter(text).try_fold(0, |count, found| found.map(|_| count + 1))
    }

    /// Replace every match with what `expand` appends for it. Returns the text
    /// and the number of matches.
    pub(crate) fn replace_all(
        &self,
        text: &str,
        mut expand: impl FnMut(&Groups<'_>, &mut String) -> Result<()>,
    ) -> Result<(String, usize)> {
        let mut after = String::with_capacity(text.len());
        let mut copied = 0;
        let mut matches = 0;
        for found in self.captures_iter(text) {
            let (range, groups) = found?;
            after.push_str(&text[copied..range.start]);
            expand(&groups, &mut after)?;
            copied = range.end;
            matches += 1;
        }
        after.push_str(&text[copied..]);
        Ok((after, matches))
    }

    pub(crate) fn captures_iter<'a>(
        &'a self,
        text: &'a str,
    ) -> Results<'a, (Range<usize>, Groups<'a>)> {
        match self {
            Self::Plain(regex) => Box::new(regex.captures_iter(text).map(|captures| {
                let groups = captures.iter().map(|group| group.map(|group| group.as_str()));
                Ok((captures.get_match().range(), groups.collect()))
            })),
            Self::LookAround(regex) => Box::new(regex.captures_iter(text).filter_map(|captures| {
                let captures = match captures {
                    Ok(captures) => captures,
                    Err(error) => return Some(Err(too_complex(error))),
                };
                let groups = captures.iter().map(|group| group.map(|group| group.as_str()));
                // The whole match is always there.
                Some(Ok((captures.get(0)?.range(), groups.collect())))
            })),
        }
    }
}

/// True when lookaround is what the `regex` crate refuses in `source`.
fn has_lookaround(source: &str) -> bool {
    matches!(
        regex_syntax::Parser::new().parse(source),
        Err(regex_syntax::Error::Parse(error))
            if *error.kind() == regex_syntax::ast::ErrorKind::UnsupportedLookAround
    )
}

/// True when `source` has a `\K`. With it a match can start inside the one
/// before it, and then the two cannot both be replaced.
fn moves_match_start(source: &str) -> bool {
    let mut characters = source.chars();
    while let Some(character) = characters.next() {
        if character == '\\' && characters.next() == Some('K') {
            return true;
        }
    }
    false
}

/// A search that fails has given up, at the limit of steps or of memory.
fn too_complex(_: fancy_regex::Error) -> Error {
    Error::PatternTooComplex { path: None }
}

#[cfg(test)]
#[path = "matcher_tests.rs"]
mod tests;
