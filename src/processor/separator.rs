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
    /// Whitespace, or a line break when the comment spans lines, which can end a statement there.
    WhitespaceOrNewline,
    /// A token boundary that is not whitespace. A space in a CSS selector is the descendant
    /// combinator, so one is only written where two names would merge.
    Boundary,
    /// Nothing at all. In markup and templates a space would become part of the rendered text.
    Nothing,
}

impl CommentRole {
    pub(super) fn of(language: &LanguageConfig) -> Self {
        match language.tslp_name.as_str() {
            "css" | "scss" | "less" => return Self::Boundary,
            // Not Kotlin: its lexer hides a block comment, line breaks and all.
            "go" | "javascript" | "swift" | "tsx" | "typescript" => return Self::WhitespaceOrNewline,
            // Templates and markup a configuration can declare, whose delimiters are not known here.
            "angular" | "astro" | "blade" | "eex" | "embeddedtemplate" | "glimmer" | "handlebars" | "heex" | "helm"
            | "htmldjango" | "htmlmustache" | "hygen_template" | "jinja2" | "jjtemplate" | "liquid" | "razor"
            | "templ" | "twig" | "vento" => return Self::Nothing,
            _ => {}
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
/// last one of such a run carries the space. A range that does not lie on character boundaries of
/// `content` gets nothing.
pub(super) fn separators(content: &str, ranges: &[(usize, usize)], role: CommentRole) -> Vec<&'static str> {
    let mut separators = vec![""; ranges.len()];
    let is_code = |c: char| !c.is_whitespace();
    let is_blank = [' ', '\t'];
    let mut index = 0;
    while index < ranges.len() {
        let (start, mut end) = ranges[index];
        while index + 1 < ranges.len() && ranges[index + 1].0 <= end {
            index += 1;
            end = end.max(ranges[index].1);
        }
        let gap = (content.get(..start), content.get(end..));
        if let (Some(before), Some(after)) = gap {
            let breaks_line = role == CommentRole::WhitespaceOrNewline && content[start..end].contains('\n');
            let between_code = before.trim_end_matches(is_blank).ends_with(is_code)
                && after.trim_start_matches(is_blank).starts_with(is_code);
            if breaks_line && between_code {
                separators[index] = "\n";
            } else if would_merge(before, after, role) {
                separators[index] = " ";
            }
        }
        index += 1;
    }
    separators
}

/// Whether the end of `before` and the start of `after` could form one token once adjacent.
///
/// Errs towards `true`: a needless space is cosmetic, a merged token changes the program.
fn would_merge(before: &str, rest: &str, role: CommentRole) -> bool {
    let (Some(before), Some(after)) = (before.chars().next_back(), rest.chars().next()) else {
        return false;
    };
    // A quote joins a neighbouring word as a literal's prefix or suffix (`L"x"`, `"x"s`), and another
    // quote as an escaped one (SQL's `'a''b'`).
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$' | '-' | '"' | '\'' | '`');
    let is_operator = |c: char| "+-*/%<>=!&|^~?:.@#$\\".contains(c);
    // Lua's `[[` opens a long string.
    let is_bracket_pair = before == '[' && after == '[';
    let splits_number = (before.is_ascii_digit() && after == '.') || (before == '.' && after.is_ascii_digit());

    match role {
        CommentRole::Nothing => false,
        // `0` and `.5` are two values, but the `.b` of `h1.b` is a class; `and(` is a function.
        CommentRole::Boundary => {
            let joins_fraction =
                before.is_ascii_digit() && after == '.' && rest[1..].starts_with(|c: char| c.is_ascii_digit());
            (is_name(before) && (is_name(after) || after == '(')) || joins_fraction
        }
        CommentRole::Whitespace | CommentRole::WhitespaceOrNewline => {
            (is_name(before) && is_name(after))
                || (is_operator(before) && is_operator(after))
                || splits_number
                || is_bracket_pair
        }
    }
}
