//! The first stage of scanning: removes comments and literals, then splits the rest into tokens with
//! line numbers.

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
            // `r#name` is the identifier `name`, so that `std::r#fs` reads as `std::fs`.
            let raw = ch == 'r'
                && c.get(i + 1) == Some(&'#')
                && c.get(i + 2).is_some_and(|n| n.is_alphabetic() || *n == '_');
            let start = if raw { i + 2 } else { i };
            i = start;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn comments_and_literals_are_removed() {
        let s = strip("a // canvas\nb /* x /* y */ z */ \"canvas\" r#\"canvas\"# 'c' '\\n' 'a: c");
        assert!(!s.contains("canvas") && !s.contains('x'), "{s}");
        assert!(s.contains("'a: c"), "lifetime kept: {s}");
        assert_eq!(s.lines().count(), 2, "line breaks kept");
    }
}
