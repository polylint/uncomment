//! Keeping two tokens apart once the comment that separated them is gone.
//!
//! In most languages a comment counts as whitespace, so `int/* c */x` is two tokens and deleting the
//! comment verbatim welds them into one.

use crate::languages::config::{CommentSyntaxResolution, LanguageConfig};

/// What a comment stands for between two tokens of a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CommentRole {
    /// Whitespace: a space may take its place wherever two tokens would merge.
    Whitespace,
    /// A token boundary that is not whitespace. A space in a CSS selector is the descendant
    /// combinator, so one is only written where two names would merge.
    Boundary,
    /// Nothing at all. In markup and templates a space would become part of the rendered text.
    Nothing,
}

impl CommentRole {
    pub(super) fn of(language: &LanguageConfig) -> Self {
        if matches!(language.tslp_name.as_str(), "css" | "scss" | "less") {
            return Self::Boundary;
        }
        let CommentSyntaxResolution::Resolved(syntax) = language.resolve_comment_syntax() else {
            return Self::Whitespace;
        };
        match syntax.block {
            Some((open, _)) if open.starts_with("<!--") || open.starts_with("{{") => Self::Nothing,
            _ => Self::Whitespace,
        }
    }
}

/// The text that has to replace each of `ranges`, which must be ascending by start.
///
/// Ranges that touch or overlap leave one gap between them, so they are judged together and only the
/// last one of such a run carries the space.
pub(super) fn separators(content: &str, ranges: &[(usize, usize)], role: CommentRole) -> Vec<&'static str> {
    let mut separators = vec![""; ranges.len()];
    let mut index = 0;
    while index < ranges.len() {
        let (start, mut end) = ranges[index];
        while index + 1 < ranges.len() && ranges[index + 1].0 <= end {
            index += 1;
            end = end.max(ranges[index].1);
        }
        if would_merge(content, start, end, role) {
            separators[index] = " ";
        }
        index += 1;
    }
    separators
}

/// Whether the characters on either side of `[start, end)` could form one token once adjacent.
///
/// Errs towards `true`: a needless space is cosmetic, a merged token changes the program.
fn would_merge(content: &str, start: usize, end: usize, role: CommentRole) -> bool {
    let (Some(before), Some(after)) = (content[..start].chars().next_back(), content[end..].chars().next()) else {
        return false;
    };
    // A quote joins a neighbouring word as a literal's prefix or suffix (`L"x"`, `"x"s`), and another
    // quote as an escaped one (SQL's `'a''b'`).
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '-' | '"' | '\'' | '`');
    let is_operator = |c: char| "+-*/%<>=!&|^~?:.@#$\\".contains(c);
    let splits_number = (before.is_ascii_digit() && after == '.') || (before == '.' && after.is_ascii_digit());

    match role {
        CommentRole::Nothing => false,
        CommentRole::Boundary => is_name(before) && is_name(after),
        CommentRole::Whitespace => {
            (is_name(before) && is_name(after)) || (is_operator(before) && is_operator(after)) || splits_number
        }
    }
}
