//! The text that a value in the notation of LaTeX stands for.

use super::accents::{accented, is_accent};
use crate::model::base::unseen::is_unseen;

/// Commands that stand for signs.
const SIGNS: [(&str, &str); 33] = [
    ("ss", "ß"),
    ("ae", "æ"),
    ("AE", "Æ"),
    ("oe", "œ"),
    ("OE", "Œ"),
    ("aa", "å"),
    ("AA", "Å"),
    ("o", "ø"),
    ("O", "Ø"),
    ("l", "ł"),
    ("L", "Ł"),
    ("i", "i"),
    ("j", "j"),
    ("dh", "ð"),
    ("DH", "Ð"),
    ("th", "þ"),
    ("TH", "Þ"),
    ("dj", "đ"),
    ("DJ", "Đ"),
    ("textendash", "–"),
    ("textemdash", "—"),
    ("ldots", "…"),
    ("dots", "…"),
    ("textellipsis", "…"),
    ("textbackslash", "\\"),
    ("textasciitilde", "~"),
    ("textasciicircum", "^"),
    ("slash", "/"),
    ("TeX", "TeX"),
    ("LaTeX", "LaTeX"),
    ("textquoteright", "’"),
    ("textbraceleft", "{"),
    ("textbraceright", "}"),
];

/// The Greek letters in formulas.
const GREEK: [(&str, char); 33] = [
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("delta", 'δ'),
    ("epsilon", 'ε'),
    ("varepsilon", 'ε'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("theta", 'θ'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("pi", 'π'),
    ("rho", 'ρ'),
    ("sigma", 'σ'),
    ("tau", 'τ'),
    ("phi", 'φ'),
    ("varphi", 'φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("omega", 'ω'),
    ("Gamma", 'Γ'),
    ("Delta", 'Δ'),
    ("Lambda", 'Λ'),
    ("Pi", 'Π'),
    ("Sigma", 'Σ'),
    ("Phi", 'Φ'),
    ("Psi", 'Ψ'),
    ("Omega", 'Ω'),
    ("infty", '∞'),
    ("times", '×'),
];

const RAISED: &str = "0⁰1¹2²3³4⁴5⁵6⁶7⁷8⁸9⁹+⁺-⁻n ⁿ";
const LOWERED: &str = "0₀1₁2₂3₃4₄5₅6₆7₇8₈9₉+₊-₋";

/// The longest formula that is looked at, in bytes. A dollar without a second one is a dollar.
const FORMULA: usize = 400;

/// Where a value goes on.
struct Rest<'a>(&'a str);

impl<'a> Rest<'a> {
    fn peek(&self) -> Option<char> {
        self.0.chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.0 = &self.0[c.len_utf8()..];
        Some(c)
    }

    /// How many of this sign come next, counted up to three.
    fn run(&self, sign: char) -> usize {
        self.0.chars().take(3).take_while(|c| *c == sign).count()
    }

    fn skip(&mut self, letters: usize) {
        for _ in 0..letters {
            self.next();
        }
    }

    fn word(&mut self) -> &'a str {
        let end = self.0.find(|c: char| !c.is_ascii_alphabetic());
        let (word, rest) = self.0.split_at(end.unwrap_or(self.0.len()));
        self.0 = rest;
        word
    }

    fn spaces(&mut self) {
        self.0 = self.0.trim_start();
    }
}

/// What was read so far.
#[derive(Default)]
struct Out {
    text: String,
    /// The accent for the next letter.
    accent: Option<char>,
    /// For each open brace, whether a quotation ends with it.
    braces: Vec<bool>,
    /// Whether the next brace starts a quotation.
    quote: bool,
}

impl Out {
    fn push(&mut self, c: char) {
        if c.is_whitespace() {
            if !self.text.is_empty() && !self.text.ends_with(' ') {
                self.text.push(' ');
            }
        } else if let Some(command) = self.accent.take() {
            accented(command, c, &mut self.text);
        } else if !is_unseen(c) || matches!(c, '\u{200c}' | '\u{200d}') {
            self.text.push(c);
        }
    }

    fn signs(&mut self, signs: &str) {
        for c in signs.chars() {
            self.push(c);
        }
    }

    fn command(&mut self, rest: &mut Rest<'_>) {
        let Some(sign) = rest.peek() else {
            return;
        };
        if !sign.is_ascii_alphabetic() {
            rest.next();
            match sign {
                sign if is_accent(sign) => {
                    self.accent = Some(sign);
                    rest.spaces();
                }
                // A line break and thin spaces.
                '\\' | ',' | ';' | ':' | ' ' => self.push(' '),
                '-' | '/' | '!' | '@' => {}
                sign => self.push(sign),
            }
            return;
        }
        let word = rest.word();
        let mut letters = word.chars();
        let single = letters.next().filter(|_| letters.next().is_none());
        if let Some(accent) = single.filter(|c| is_accent(*c)) {
            self.accent = Some(accent);
        } else if let Some((_, signs)) = SIGNS.iter().find(|(own, _)| *own == word) {
            self.signs(signs);
        } else if word == "enquote" || word == "mkbibquote" {
            self.quote = true;
        } else if word == "href" {
            // The address is not for reading; its words follow.
            rest.spaces();
            if rest.peek() == Some('{') {
                let end = rest.0.find('}').map_or(rest.0.len(), |end| end + 1);
                rest.0 = &rest.0[end..];
            }
        }
        // Of other commands, such as those for italics, only the words count.
        rest.spaces();
    }
}

/// The plain text of a value.
pub(super) fn plain(value: &str) -> String {
    let mut rest = Rest(value);
    let mut out = Out::default();
    while let Some(c) = rest.next() {
        match c {
            '\\' => out.command(&mut rest),
            '{' => {
                let quote = std::mem::take(&mut out.quote);
                if quote {
                    out.push('“');
                }
                out.braces.push(quote);
            }
            '}' => {
                out.accent = None;
                if out.braces.pop() == Some(true) {
                    out.push('”');
                }
            }
            '~' => out.push(' '),
            '$' => match formula(rest.0) {
                Some((text, length)) => {
                    out.signs(&text);
                    rest.0 = &rest.0[length..];
                }
                None => out.push('$'),
            },
            '-' if rest.run('-') >= 2 => {
                rest.skip(2);
                out.push('—');
            }
            '-' if rest.run('-') == 1 => {
                rest.skip(1);
                out.push('–');
            }
            '`' if rest.run('`') >= 1 => {
                rest.skip(1);
                out.push('“');
            }
            '\'' if rest.run('\'') >= 1 => {
                rest.skip(1);
                out.push('”');
            }
            c => out.push(c),
        }
    }
    out.text.truncate(out.text.trim_end().len());
    out.text
}

/// A formula up to its dollar in signs of plain text, with its length in the source. One that needs
/// more than such signs stays in the notation of LaTeX.
fn formula(source: &str) -> Option<(String, usize)> {
    let mut end = source.len().min(FORMULA);
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let end = source[..end].find('$')?;
    let inner = &source[..end];
    let text = signs(inner).unwrap_or_else(|| format!("${inner}$"));
    Some((text, end + 1))
}

fn signs(formula: &str) -> Option<String> {
    let mut rest = Rest(formula);
    let mut out = String::new();
    // The signs for the letters of the group that is open, or of the next letter.
    let (mut table, mut group) = (None, false);
    while let Some(c) = rest.next() {
        match c {
            '^' | '_' if table.is_none() => {
                table = Some(if c == '^' { RAISED } else { LOWERED });
                if rest.peek() == Some('{') {
                    rest.next();
                    group = true;
                }
            }
            '}' if group => (table, group) = (None, false),
            '\\' if table.is_none() => {
                let word = rest.word();
                let (_, sign) = GREEK.iter().find(|(own, _)| *own == word)?;
                out.push(*sign);
                rest.spaces();
            }
            c => {
                if let Some(signs) = table {
                    let at = signs.find(c).filter(|_| c.is_ascii() && c != ' ')?;
                    out.push(signs[at..].chars().find(|sign| !sign.is_ascii())?);
                    if !group {
                        table = None;
                    }
                } else if c.is_alphanumeric() || " +-=(),./<>".contains(c) {
                    out.push(c);
                } else {
                    return None;
                }
            }
        }
    }
    table.is_none().then_some(out)
}

/// An address or number, in which the signs of LaTeX mean themselves.
pub(super) fn verbatim(value: &str) -> String {
    let value = value.trim();
    let value = value.strip_prefix("\\url").unwrap_or(value);
    let mut out = String::with_capacity(value.len());
    let mut signs = value.chars().peekable();
    while let Some(c) = signs.next() {
        match c {
            '{' | '}' => {}
            '\\' => out.extend(signs.next_if(|c| c.is_ascii_punctuation())),
            c if is_unseen(c) => {}
            c => out.push(c),
        }
    }
    out.trim().into()
}

/// Whether a field holds an address or number and no words.
pub(super) fn is_verbatim(field: &str) -> bool {
    matches!(
        field,
        "url" | "doi" | "eprint" | "file" | "urldate" | "isbn" | "issn"
    )
}

/// The plain text in the notation of LaTeX.
pub(super) fn written(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut before = ' ';
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '{' => out.push_str("\\textbraceleft{}"),
            '}' => out.push_str("\\textbraceright{}"),
            '&' | '%' | '$' | '#' | '_' => out.extend(['\\', c]),
            // Two of them would become another sign.
            '-' | '\'' | '`' if before == c => {
                out.push_str("{}");
                out.push(c);
            }
            c => out.push(c),
        }
        before = c;
    }
    out
}
