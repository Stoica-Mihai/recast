//! The replacement of a regex rewrite, parsed once when its pattern is
//! compiled. Expansion and the convergence probe both read the parsed form.
//!
//! The syntax is the one `regex::Captures::expand` documents, except that a
//! reference to a group the pattern does not have is an error here.

use regex::{Captures, Regex};

use crate::error::{Error, Result};
use crate::template_scan::scan_braced_name;

#[derive(Debug, Clone)]
pub(crate) struct Replacement {
    source: String,
    /// `source` with every `$$` unescaped and every group reference taken out.
    text: String,
    /// The references taken out of `text`, in order.
    references: Vec<GroupReference>,
}

#[derive(Debug, Clone, Copy)]
struct GroupReference {
    /// Byte offset in `text` where the group's value goes.
    offset: usize,
    group: usize,
}

impl Replacement {
    /// A replacement that is written as it stands.
    pub(crate) fn literal(source: &str) -> Self {
        Self { source: source.to_owned(), text: source.to_owned(), references: Vec::new() }
    }

    /// Parse `source` as a template over the groups of `regex`. Returns
    /// [`Error::UnknownGroup`] for the first reference to a missing group.
    pub(crate) fn parse(source: &str, regex: &Regex) -> Result<Self> {
        let mut text = String::with_capacity(source.len());
        let mut references = Vec::new();
        let mut rest = source;
        while let Some(dollar) = rest.find('$') {
            text.push_str(&rest[..dollar]);
            rest = &rest[dollar..];
            if let Some(after) = rest.strip_prefix("$$") {
                text.push('$');
                rest = after;
            } else if let Some((name, end)) = scan_reference(rest) {
                let group = group_index(regex, name).ok_or_else(|| Error::UnknownGroup {
                    reference: rest[..end].to_owned(),
                    suggestion: suggest_braces(regex, name),
                })?;
                references.push(GroupReference { offset: text.len(), group });
                rest = &rest[end..];
            } else {
                text.push('$');
                rest = &rest[1..];
            }
        }
        text.push_str(rest);
        Ok(Self { source: source.to_owned(), text, references })
    }

    /// The replacement as the caller wrote it.
    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    /// The text every match gets, whatever its groups hold.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// Append the replacement for one match to `dst`. A group that took no
    /// part in the match adds nothing.
    pub(crate) fn expand(&self, caps: &Captures<'_>, dst: &mut String) {
        let mut copied = 0;
        for reference in &self.references {
            dst.push_str(&self.text[copied..reference.offset]);
            copied = reference.offset;
            if let Some(value) = caps.get(reference.group) {
                dst.push_str(value.as_str());
            }
        }
        dst.push_str(&self.text[copied..]);
    }
}

/// Read the `$name` or `${name}` that `input` starts with. Returns the name
/// and the length of the whole reference, or `None` for a plain `$`.
fn scan_reference(input: &str) -> Option<(&str, usize)> {
    if input.starts_with("${") {
        let (start, end, after) = scan_braced_name(input, 0)?;
        return Some((&input[start..end], after));
    }
    let name = &input[1..];
    let length =
        name.bytes().take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_').count();
    (length > 0).then(|| (&name[..length], length + 1))
}

/// Index of the group `name` refers to, by number or by name.
fn group_index(regex: &Regex, name: &str) -> Option<usize> {
    match name.parse::<usize>() {
        Ok(index) => (index < regex.captures_len()).then_some(index),
        Err(_) => regex.capture_names().position(|group| group == Some(name)),
    }
}

/// Spell `name` as its longest leading group, in braces, plus the rest. A
/// number is never split, so `$10` is not taken for group 1 and a `0`.
fn suggest_braces(regex: &Regex, name: &str) -> Option<String> {
    let mut splits = (1..name.len()).rev().filter_map(|length| name.split_at_checked(length));
    let (group, rest) = splits.find(|(group, rest)| {
        let splits_number =
            group.parse::<usize>().is_ok() && rest.starts_with(|c: char| c.is_ascii_digit());
        !splits_number && group_index(regex, group).is_some()
    })?;
    Some(format!("${{{group}}}{rest}"))
}

#[cfg(test)]
#[path = "replacement_tests.rs"]
mod tests;
