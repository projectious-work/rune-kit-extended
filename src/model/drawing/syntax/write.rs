//! Writes rules as EBNF of ISO 14977, for a text field and for assistive technology.

use std::fmt;

use super::{Grammar, Syntax, SyntaxRule};

/// Repetitions with something between are written twice, so many within each other would make a text of
/// any length. It ends here.
const MOST_WRITTEN: usize = 1_000_000;

/// A text that takes no more after so many bytes.
struct Text {
    text: String,
    most: usize,
}

impl Text {
    fn new(most: usize) -> Text {
        Text {
            text: String::new(),
            most,
        }
    }

    fn is_full(&self) -> bool {
        self.text.len() > self.most
    }

    fn push_str(&mut self, more: &str) {
        if !self.is_full() {
            self.text.push_str(more);
        }
    }
}

/// The begin of a rule in one line, with at most so many letters.
pub(super) fn begin(rule: &SyntaxRule, letters: usize) -> String {
    // A letter has up to four bytes.
    let mut out = Text::new(letters * 4);
    left(&mut out, rule.name());
    write(&mut out, rule.body(), Within::Choice);
    match out.text.char_indices().nth(letters) {
        Some((end, _)) => format!("{}…", &out.text[..end]),
        None => out.text,
    }
}

/// The left side of a rule.
fn left(out: &mut Text, name: &str) {
    if plain(name) {
        out.push_str(name);
    } else {
        around(out, "<", name, ">");
    }
    out.push_str(" = ");
}

/// How tight a part must hold together where it stands.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Within {
    Choice,
    Sequence,
    Factor,
}

fn write(out: &mut Text, part: &Syntax, within: Within) {
    if out.is_full() {
        return;
    }
    match part {
        Syntax::Nothing => {
            if within != Within::Choice {
                out.push_str("( )");
            }
        }
        Syntax::Literal(text) => literal(out, text),
        Syntax::Rule(name) if plain(name) => out.push_str(name),
        Syntax::Rule(name) => around(out, "<", name, ">"),
        Syntax::Described(text) => around(out, "? ", text, " ?"),
        Syntax::Sequence(parts) => {
            group(out, within > Within::Sequence, |out| {
                join(out, parts, ", ", Within::Sequence);
            });
        }
        Syntax::Choice(parts) => group(out, within > Within::Choice, |out| {
            join(out, parts, " | ", Within::Sequence);
        }),
        Syntax::Optional(body) => match &**body {
            Syntax::Repeat {
                body,
                between: None,
            } => braces(out, body, None),
            body => {
                out.push_str("[ ");
                write(out, body, Within::Choice);
                out.push_str(" ]");
            }
        },
        Syntax::Repeat { body, between } => group(out, within > Within::Sequence, |out| {
            write(out, body, Within::Sequence);
            out.push_str(", ");
            braces(out, body, between.as_deref());
        }),
        Syntax::Times { times, body } => {
            out.push_str(&format!("{times} * "));
            write(out, body, Within::Factor);
        }
    }
}

/// Any number of `body`, each after `between`.
fn braces(out: &mut Text, body: &Syntax, between: Option<&Syntax>) {
    out.push_str("{ ");
    if let Some(between) = between {
        write(out, between, Within::Sequence);
        out.push_str(", ");
        write(out, body, Within::Sequence);
    } else {
        write(out, body, Within::Choice);
    }
    out.push_str(" }");
}

fn group(out: &mut Text, needed: bool, inner: impl FnOnce(&mut Text)) {
    if needed {
        out.push_str("( ");
    }
    inner(out);
    if needed {
        out.push_str(" )");
    }
}

fn join(out: &mut Text, parts: &[Syntax], sign: &str, within: Within) {
    for (at, part) in parts.iter().enumerate() {
        if out.is_full() {
            return;
        }
        if at > 0 {
            out.push_str(sign);
        }
        write(out, part, within);
    }
}

fn around(out: &mut Text, before: &str, text: &str, after: &str) {
    out.push_str(before);
    out.push_str(text);
    out.push_str(after);
}

/// Letters in quotes. EBNF cannot write both kinds of quotes in one, so such letters are put together.
fn literal(out: &mut Text, text: &str) {
    if !text.contains('"') {
        return around(out, "\"", text, "\"");
    }
    if !text.contains('\'') {
        return around(out, "'", text, "'");
    }
    let mut pieces = Vec::new();
    for (at, piece) in text.split('"').enumerate() {
        if at > 0 {
            pieces.push("'\"'".to_owned());
        }
        if !piece.is_empty() {
            pieces.push(format!("\"{piece}\""));
        }
    }
    around(out, "( ", &pieces.join(", "), " )");
}

/// Whether a name can stand without signs around it: words with one space between them.
fn plain(name: &str) -> bool {
    let word = |word: &str| {
        let letter = |c: char| c.is_alphanumeric() || c == '_';
        word.starts_with(|c: char| c.is_alphabetic() || c == '_')
            && word.ends_with(letter)
            && !word.contains("--")
            && word.chars().all(|c| letter(c) || c == '-')
    };
    name.split(' ').all(word)
}

impl fmt::Display for Syntax {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = Text::new(MOST_WRITTEN);
        write(&mut out, self, Within::Choice);
        f.write_str(&out.text)
    }
}

impl fmt::Display for SyntaxRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = Text::new(MOST_WRITTEN);
        left(&mut out, self.name());
        write(&mut out, self.body(), Within::Choice);
        out.text.push_str(" ;");
        f.write_str(&out.text)
    }
}

impl fmt::Display for Grammar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, rule) in self.rules().iter().enumerate() {
            if at > 0 {
                f.write_str("\n")?;
            }
            write!(f, "{rule}")?;
        }
        Ok(())
    }
}
