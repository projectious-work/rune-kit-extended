//! Textual scanning of Rust source (`scan` in the specification): removes comments and literals, then
//! splits the rest into tokens with line numbers.

/// A token of stripped source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    /// An identifier or keyword.
    Ident(String),
    /// The path separator `::`.
    PathSep,
    /// Any other single character.
    Punct(char),
}

/// A token with the 1-based line it starts on.
#[derive(Debug, Clone)]
pub struct Token {
    /// The token.
    pub tok: Tok,
    /// The line number.
    pub line: usize,
}

impl Token {
    /// The identifier text, if this is an identifier.
    pub fn ident(&self) -> Option<&str> {
        match &self.tok {
            Tok::Ident(s) => Some(s),
            _ => None,
        }
    }
}

/// Replaces comments and the contents of literals with spaces, keeping line breaks, so that line
/// numbers stay right.
pub fn strip(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            i = skip_block_comment(&c, i, &mut out);
        } else if let Some(end) = raw_string_end(&c, i) {
            blank(&c[i..end], &mut out);
            i = end;
        } else if c[i] == '"' || (c[i] == 'b' && next == Some('"') && !ident_before(&c, i)) {
            let start = i;
            i = if c[i] == 'b' { i + 2 } else { i + 1 };
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i = (i + 1).min(c.len());
            blank(&c[start..i], &mut out);
        } else if c[i] == '\'' {
            let start = i;
            i = char_literal_end(&c, i);
            if i == start + 1 {
                out.push('\'');
            } else {
                blank(&c[start..i], &mut out);
            }
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

fn ident_before(c: &[char], i: usize) -> bool {
    i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_')
}

fn skip_block_comment(c: &[char], mut i: usize, out: &mut String) -> usize {
    let mut depth = 0usize;
    while i < c.len() {
        if c[i] == '/' && c.get(i + 1) == Some(&'*') {
            depth += 1;
            i += 2;
        } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
            depth -= 1;
            i += 2;
            if depth == 0 {
                break;
            }
        } else {
            if c[i] == '\n' {
                out.push('\n');
            }
            i += 1;
        }
    }
    i
}

/// End of a raw string such as `r#"..."#` or `br"..."` that starts at `i`, if one starts there.
fn raw_string_end(c: &[char], i: usize) -> Option<usize> {
    if ident_before(c, i) {
        return None;
    }
    let mut j = i;
    if c.get(j) == Some(&'b') {
        j += 1;
    }
    if c.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while c.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if c.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < c.len() {
        if c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#')) {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(c.len())
}

/// End of a character literal at `i`, or `i + 1` when the quote starts a lifetime or label.
fn char_literal_end(c: &[char], i: usize) -> usize {
    if c.get(i + 1) == Some(&'\\') {
        // The character after the backslash is part of the escape, even when it is a quote, as in
        // '\''; then read to the closing quote, as in '\u{1F600}'.
        let mut j = i + 3;
        while j < c.len() && c[j] != '\'' && c[j] != '\n' {
            j += 1;
        }
        return (j + 1).min(c.len());
    }
    if c.get(i + 2) == Some(&'\'') {
        return i + 3;
    }
    i + 1
}

fn blank(part: &[char], out: &mut String) {
    for ch in part {
        out.push(if *ch == '\n' { '\n' } else { ' ' });
    }
}

/// Splits stripped text into tokens.
pub fn tokens(stripped: &str) -> Vec<Token> {
    let c: Vec<char> = stripped.chars().collect();
    let mut out = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            line += 1;
            i += 1;
        } else if ch.is_whitespace() {
            i += 1;
        } else if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            let word = word.strip_prefix("r#").map_or(word.clone(), str::to_string);
            out.push(Token {
                tok: Tok::Ident(word),
                line,
            });
        } else if ch == ':' && c.get(i + 1) == Some(&':') {
            out.push(Token {
                tok: Tok::PathSep,
                line,
            });
            i += 2;
        } else {
            out.push(Token {
                tok: Tok::Punct(ch),
                line,
            });
            i += 1;
        }
    }
    out
}

/// A path found in the source: its segments and the line of its first segment. `absolute` is set
/// for paths that begin with `::`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    /// The segments, such as `["crate", "view", "grid"]`.
    pub segments: Vec<String>,
    /// The line of the first segment.
    pub line: usize,
    /// Whether the path began with `::`.
    pub absolute: bool,
    /// Whether the path ends in `::{`, a grouped import.
    pub grouped: bool,
    /// Whether the path ends in `::*`, or is a `*` inside a group, a glob import.
    pub glob: bool,
}

/// All maximal paths `a::b::c` in the tokens. A path does not start after `::` or `.`, so that
/// `x.canvas` and `a::b` yield no extra paths. Groups `a::{b, c::d}` expand to `a::b` and `a::c::d`.
pub fn paths(toks: &[Token]) -> Vec<Path> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let prev = i.checked_sub(1).map(|p| &toks[p].tok);
        if toks[i].ident().is_some_and(is_keyword) {
            i += 1;
            continue;
        }
        let after_segment = match prev {
            Some(Tok::Ident(w)) => !is_keyword(w),
            Some(Tok::Punct('>')) => true,
            _ => false,
        };
        let starts_absolute = toks[i].tok == Tok::PathSep && !after_segment;
        let after_sep_or_dot = matches!(prev, Some(Tok::PathSep) | Some(Tok::Punct('.')));
        let start = if starts_absolute { i + 1 } else { i };
        if (starts_absolute || !after_sep_or_dot)
            && toks.get(start).and_then(Token::ident).is_some()
        {
            let (end, found) = collect_path(toks, start, Vec::new(), starts_absolute);
            out.extend(found);
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// Keywords that cannot be a segment of a path, so that `use ::std::fs` is the absolute path
/// `::std::fs` and not a path that begins with `use`. `crate`, `self`, `super` and `Self` are
/// segments.
fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "use"
            | "pub"
            | "in"
            | "as"
            | "return"
            | "let"
            | "mut"
            | "const"
            | "static"
            | "if"
            | "else"
            | "match"
            | "while"
            | "for"
            | "loop"
            | "impl"
            | "dyn"
            | "where"
            | "break"
            | "continue"
            | "move"
            | "ref"
            | "unsafe"
            | "async"
            | "await"
            | "fn"
            | "struct"
            | "enum"
            | "trait"
            | "type"
            | "mod"
            | "extern"
    )
}

/// Collects the path that starts at `start` with the given prefix, expanding groups. Returns the
/// index after the path and the paths found.
fn collect_path(
    toks: &[Token],
    start: usize,
    prefix: Vec<String>,
    absolute: bool,
) -> (usize, Vec<Path>) {
    let line = toks[start].line;
    let mut segs = prefix;
    let mut i = start;
    while let Some(name) = toks.get(i).and_then(Token::ident) {
        segs.push(name.to_string());
        if toks.get(i + 1).map(|t| &t.tok) != Some(&Tok::PathSep) {
            return (
                i + 1,
                vec![Path {
                    segments: segs,
                    line,
                    absolute,
                    grouped: false,
                    glob: false,
                }],
            );
        }
        i += 2;
    }
    if toks.get(i).map(|t| &t.tok) == Some(&Tok::Punct('*')) {
        return (
            i + 1,
            vec![Path {
                segments: segs,
                line,
                absolute,
                grouped: false,
                glob: true,
            }],
        );
    }
    if toks.get(i).map(|t| &t.tok) == Some(&Tok::Punct('{')) {
        let mut found = vec![Path {
            segments: segs.clone(),
            line,
            absolute,
            grouped: true,
            glob: false,
        }];
        i += 1;
        while i < toks.len() && toks[i].tok != Tok::Punct('}') {
            if toks[i].tok == Tok::Punct('*') {
                found.push(Path {
                    segments: segs.clone(),
                    line: toks[i].line,
                    absolute,
                    grouped: false,
                    glob: true,
                });
                i += 1;
            } else if toks[i].ident().is_some() {
                let (end, inner) = collect_path(toks, i, segs.clone(), absolute);
                found.extend(inner);
                i = end;
            } else {
                i += 1;
            }
        }
        return (i + 1, found);
    }
    (
        i,
        vec![Path {
            segments: segs,
            line,
            absolute,
            grouped: false,
            glob: false,
        }],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segs(src: &str) -> Vec<Vec<String>> {
        paths(&tokens(&strip(src)))
            .into_iter()
            .filter(|p| !p.grouped)
            .map(|p| p.segments)
            .collect()
    }

    #[test]
    fn escaped_quote_in_char_literal_ends_the_literal() {
        let s = strip("let _ = ('\\'','\"'); canvas(); let _s = \"x\";");
        assert!(
            s.contains("canvas()"),
            "code after the literals is kept: {s}"
        );
        assert!(!s.contains('x'), "the string literal is still blanked: {s}");
        let s = strip("let a = '\\\\'; canvas(); let b = '\\u{1F600}'; shape();");
        assert!(s.contains("canvas()") && s.contains("shape()"), "{s}");
        assert!(!s.contains("1F600"), "{s}");
    }

    #[test]
    fn globs_are_marked() {
        let globs = |src: &str| -> Vec<Vec<String>> {
            paths(&tokens(&strip(src)))
                .into_iter()
                .filter(|p| p.glob)
                .map(|p| p.segments)
                .collect()
        };
        assert_eq!(globs("pub use rune::a::*;"), vec![vec!["rune", "a"]]);
        assert_eq!(
            globs("pub use rune_kit::{self, *};"),
            vec![vec!["rune_kit"]]
        );
        assert_eq!(
            globs("use a::{b::{c, *}, d};"),
            vec![vec!["a".to_string(), "b".into()]]
        );
        assert!(globs("let x = a * b;").is_empty());
    }

    #[test]
    fn comments_and_literals_are_removed() {
        let s = strip("a // canvas\nb /* x /* y */ z */ \"canvas\" r#\"canvas\"# 'c' '\\n' 'a: c");
        assert!(!s.contains("canvas") && !s.contains('x'), "{s}");
        assert!(s.contains("'a: c"), "lifetime kept: {s}");
        assert_eq!(s.lines().count(), 2, "line breaks kept");
    }

    #[test]
    fn paths_are_maximal_and_groups_expand() {
        assert_eq!(
            segs("use crate::view::grid::X;"),
            vec![vec!["crate", "view", "grid", "X"]]
        );
        let abs = paths(&tokens(&strip("use ::std::{fs};")));
        assert!(
            abs.iter()
                .any(|p| p.absolute && p.segments == ["std", "fs"]),
            "a keyword is no segment: {abs:?}"
        );
        let g = segs("use super::{grid, charts::{A, B}};");
        assert!(g.contains(&vec!["super".into(), "grid".into()]), "{g:?}");
        assert!(
            g.contains(&vec!["super".into(), "charts".into(), "B".into()]),
            "{g:?}"
        );
        assert!(
            !segs("x.canvas()").contains(&vec!["canvas".to_string()]),
            "method after dot is no path start"
        );
        let abs = paths(&tokens(&strip("let a = ::rune::Kit;")));
        assert!(
            abs.iter()
                .any(|p| p.absolute && p.segments == ["rune", "Kit"]),
            "{abs:?}"
        );
    }
}
