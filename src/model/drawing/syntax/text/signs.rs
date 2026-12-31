//! Takes a text of rules apart into names, letters and signs.

use std::collections::BTreeSet;

use super::super::MOST_SYNTAX_LETTERS;
use super::Fault;

/// The most bytes of a range of letters in brackets, with these.
const MOST_RANGE: usize = MOST_SYNTAX_LETTERS * 4;

/// What a sign of the text is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Kind {
    Name(String),
    /// A name in `< >`.
    Angled(String),
    Letters(String),
    Described(String),
    Number(String),
    /// `=` and its other forms; `wide` is `::=`.
    Define {
        wide: bool,
    },
    Bar,
    Comma,
    /// The end of a rule.
    End,
    Open(char),
    /// Closes what this sign opened.
    Close(char),
    Star,
    Plus,
    Question,
    Minus,
}

/// A sign and the bytes it takes.
#[derive(Clone, Debug)]
pub(in super::super) struct Sign {
    pub(in super::super) kind: Kind,
    pub(in super::super) from: usize,
    pub(in super::super) to: usize,
    /// Whether it is the first one of its line.
    pub(in super::super) first: bool,
}

impl Sign {
    pub(in super::super) fn name(&self) -> Option<&str> {
        match &self.kind {
            Kind::Name(name) | Kind::Angled(name) => Some(name),
            _ => None,
        }
    }

    /// Whether a part of a rule can end with it.
    fn ends_part(&self) -> bool {
        use Kind::{Angled, Close, Described, Letters, Name, Number, Plus, Question, Star};
        matches!(
            self.kind,
            Name(_) | Angled(_) | Letters(_) | Described(_) | Number(_) | Close(_)
        ) || matches!(self.kind, Star | Plus | Question)
    }
}

pub(in super::super) fn read(text: &str) -> Result<Vec<Sign>, Fault> {
    let mut lexer = Lexer {
        text,
        at: 0,
        signs: Vec::new(),
        wide: false,
        bare: false,
        first: true,
        names: names(text),
    };
    while lexer.skip()? {
        let from = lexer.at;
        let Some(kind) = lexer.next()? else { continue };
        if let Kind::Define { wide } = kind {
            lexer.wide = wide;
            let angled = |s: &Sign| matches!(s.kind, Kind::Angled(_));
            lexer.bare |= wide && lexer.signs.len() == 1 && lexer.signs.iter().all(angled);
        }
        lexer.signs.push(Sign {
            kind,
            from,
            to: lexer.at,
            first: std::mem::replace(&mut lexer.first, false),
        });
    }
    Ok(lexer.signs)
}

/// The names before each `::=`. In brackets they are names, and all else there may be a range.
fn names(text: &str) -> BTreeSet<&str> {
    let before = text.match_indices("::=").map(|(at, _)| {
        let line = text[..at].trim_end();
        let from = line.rfind(|c: char| !in_name(c)).map(|at| {
            let sign = line[at..].chars().next().map_or(1, char::len_utf8);
            at + sign
        });
        &line[from.unwrap_or(0)..]
    });
    before.collect()
}

pub(in super::super) fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

struct Lexer<'a> {
    text: &'a str,
    at: usize,
    signs: Vec<Sign>,
    /// Whether the last rule began with `::=`, as those of the W3C.
    wide: bool,
    /// Whether the rules are BNF, where signs without quotes are letters.
    bare: bool,
    first: bool,
    names: BTreeSet<&'a str>,
}

impl<'a> Lexer<'a> {
    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    /// Goes over spaces and comments. Whether something follows.
    fn skip(&mut self) -> Result<bool, Fault> {
        loop {
            let rest = self.rest();
            let space = rest.len() - rest.trim_start_matches(blank).len();
            self.first |= rest[..space].contains('\n');
            self.at += space;
            let rest = self.rest();
            let after = |close: &str| rest[2..].find(close).map(|at| at + 2 + close.len());
            let end = if rest.starts_with("(*") {
                after("*)")
            } else if rest.starts_with("/*") {
                after("*/")
            } else if rest.starts_with("//") || (self.first && rest.starts_with('#')) {
                Some(rest.find('\n').unwrap_or(rest.len()))
            } else {
                return Ok(!rest.is_empty());
            };
            let end = end.ok_or(Fault::Unclosed(self.at))?;
            self.first |= rest[..end].contains('\n');
            self.at += end;
        }
    }

    /// The next sign, or none for the number of a rule, as in `[12] name ::= …`.
    fn next(&mut self) -> Result<Option<Kind>, Fault> {
        let (from, rest) = (self.at, self.rest());
        for (sign, wide) in [("::=", true), (":=", false), ("->", false), ("→", false)] {
            if rest.starts_with(sign) && (wide || !self.bare) {
                self.at += sign.len();
                return Ok(Some(Kind::Define { wide }));
            }
        }
        let Some(c) = rest.chars().next() else {
            return Ok(None);
        };
        if c.is_alphabetic() || c == '_' {
            let name = name(rest);
            self.at += name.len();
            let empty = matches!(name, "ε" | "λ");
            let kind = if empty { Kind::Letters } else { Kind::Name };
            let name = if empty { "" } else { name };
            return Ok(Some(kind(name.to_owned())));
        }
        if c.is_ascii_digit() {
            let len = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            self.at += len;
            return Ok(Some(Kind::Number(rest[..len].to_owned())));
        }
        let apart = self.signs.last().is_none_or(|s| s.to < from);
        if self.bare
            && apart
            && let Some(letters) = bare(rest)
        {
            self.at += letters.len();
            return Ok(Some(Kind::Letters(letters.to_owned())));
        }
        self.at += c.len_utf8();
        let kind = match c {
            '"' | '\'' => self.quoted(c, from)?,
            '<' => Kind::Angled(self.until('>', from)?.trim().to_owned()),
            '[' => return self.bracket(rest),
            '#' => self.code(rest).ok_or(Fault::Unexpected(from))?,
            '?' => self.question(from)?,
            '(' | '{' => Kind::Open(c),
            ')' => Kind::Close('('),
            ']' => Kind::Close('['),
            '}' => Kind::Close('{'),
            '=' | ':' => Kind::Define { wide: false },
            '|' | '/' => Kind::Bar,
            ',' => Kind::Comma,
            ';' | '.' => Kind::End,
            '*' => Kind::Star,
            '+' => Kind::Plus,
            '-' | '−' => Kind::Minus,
            _ => return Err(Fault::Unexpected(from)),
        };
        Ok(Some(kind))
    }

    /// The text up to a sign, which is taken too.
    fn until(&mut self, sign: char, from: usize) -> Result<&'a str, Fault> {
        let rest = self.rest();
        let end = rest.find(sign).ok_or(Fault::Unclosed(from))?;
        self.at += end + sign.len_utf8();
        Ok(&rest[..end])
    }

    /// Letters in quotes, or a range such as `'a'..'z'`.
    fn quoted(&mut self, quote: char, from: usize) -> Result<Kind, Fault> {
        let text = self.until(quote, from)?;
        if text.contains('\n') {
            return Err(Fault::Unclosed(from));
        }
        let next = self.rest().trim_start_matches(blank);
        let next = next.strip_prefix("..").or(next.strip_prefix('…'));
        let last = next.map(|n| n.trim_start_matches('.').trim_start_matches(blank));
        if let Some(last) = last.filter(|l| l.starts_with(['"', '\''])) {
            let begin = self.text.len() - last.len();
            let quote = if last.starts_with('"') { '"' } else { '\'' };
            self.at = begin + 1;
            let last = self.until(quote, begin)?;
            return Ok(Kind::Described(format!("{text}–{last}")));
        }
        Ok(Kind::Letters(text.to_owned()))
    }

    /// A bracket opens a part that may be left out, or a range of letters such as `[a-z]`.
    fn bracket(&mut self, rest: &'a str) -> Result<Option<Kind>, Fault> {
        // Farther away it closes no range. Many open brackets must not each search a long text.
        let near = rest.floor_char_boundary(MOST_RANGE);
        let line = rest[..near].lines().next().unwrap_or_default();
        // A range can hold `]` only as a code, and `^` in front turns it around.
        let Some(inner) = line.find(']').map(|end| &line[1..end]) else {
            return Ok(Some(Kind::Open('[')));
        };
        if self.first && !inner.is_empty() {
            let number = inner.trim_end_matches(|c: char| c.is_ascii_lowercase());
            if number.chars().all(|c| c.is_ascii_digit()) && !number.is_empty() {
                self.at += inner.len() + 1;
                return Ok(None);
            }
        }
        if self.is_range(inner) {
            self.at += inner.len() + 1;
            return Ok(Some(Kind::Described(inner.to_owned())));
        }
        Ok(Some(Kind::Open('[')))
    }

    fn is_range(&self, inner: &str) -> bool {
        // `["a"]` and `[<a>]` hold a part, `["\]` letters.
        let part = [('"', '"'), ('\'', '\''), ('<', '>')]
            .iter()
            .any(|&(open, close)| inner.strip_prefix(open).is_some_and(|i| i.contains(close)));
        if inner.is_empty() || inner.contains(char::is_whitespace) {
            return false;
        }
        if inner.starts_with('^') && inner.len() > 1 || inner.starts_with("#x") {
            return true;
        }
        if part || self.bare {
            return false;
        }
        if self.wide {
            let names = inner.split(['|', '*', '+', '?', '(', ')']);
            let known = names.filter(|n| !n.is_empty());
            return !known.clone().all(|n| self.names.contains(n)) || known.count() == 0;
        }
        // Elsewhere only what cannot be a name: pairs such as `a-zA-Z`.
        let letters: Vec<char> = inner.chars().collect();
        letters.len().is_multiple_of(3) && letters.chunks(3).all(|c| c.get(1) == Some(&'-'))
    }

    /// The code of a letter, such as `#x20`.
    fn code(&mut self, rest: &'a str) -> Option<Kind> {
        let digits = rest.strip_prefix("#x")?;
        let len = digits.len()
            - digits
                .trim_start_matches(|c: char| c.is_ascii_hexdigit())
                .len();
        if len == 0 {
            return None;
        }
        self.at += 1 + len;
        Some(Kind::Described(rest[..2 + len].to_owned()))
    }

    /// `a?` in the form of the W3C, or `? in words ?` in that of ISO 14977.
    fn question(&mut self, from: usize) -> Result<Kind, Fault> {
        let last = self.signs.last().filter(|s| s.ends_part());
        if last.is_some_and(|s| self.wide || s.to == from) {
            return Ok(Kind::Question);
        }
        let words = self.until('?', from)?.split_whitespace();
        let words = words.collect::<Vec<_>>().join(" ");
        if words.is_empty() {
            return Err(Fault::Unexpected(from));
        }
        Ok(Kind::Described(words))
    }
}

/// Spaces, and the mark that some editors put in front of a file.
fn blank(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// The name at the begin of a text. A hyphen belongs to it between two letters.
fn name(rest: &str) -> &str {
    let mut end = 0;
    let mut letters = rest.char_indices().peekable();
    while let Some((at, c)) = letters.next() {
        let inside = c.is_alphanumeric() || c == '_';
        let next = letters.peek().map(|&(_, c)| c);
        let joins = c == '-' && next.is_some_and(|c| c.is_alphanumeric() || c == '_');
        if !inside && !joins {
            break;
        }
        end = at + c.len_utf8();
    }
    &rest[..end]
}

/// In BNF, signs that stand apart and have no other meaning are letters, such as `+` or `:=`. A sign
/// directly after a part belongs to it, as in `<a>*`.
fn bare(rest: &str) -> Option<&str> {
    let own = |c: char| {
        c.is_whitespace()
            || c.is_alphanumeric()
            || matches!(
                c,
                '|' | '<' | '"' | '\'' | '[' | ']' | '{' | '}' | '(' | ')' | '_'
            )
    };
    let end = rest.find(own).unwrap_or(rest.len());
    let word = &rest[..end];
    (!word.is_empty()).then_some(word)
}
