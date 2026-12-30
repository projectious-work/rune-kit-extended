//! Writes rules as EBNF of ISO 14977, for a text field and for assistive technology.

use std::fmt;

use super::{Grammar, Syntax, SyntaxRule};

/// Repetitions with something between are written twice, so many within each other would make a text of
/// any length. It ends here.
const MOST_WRITTEN: usize = 1_000_000;

/// How tight a part must hold together where it stands.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Within {
    Choice,
    Sequence,
    Factor,
}

fn write(out: &mut String, part: &Syntax, within: Within) {
    if out.len() > MOST_WRITTEN {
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
fn braces(out: &mut String, body: &Syntax, between: Option<&Syntax>) {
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

fn group(out: &mut String, needed: bool, inner: impl FnOnce(&mut String)) {
    if needed {
        out.push_str("( ");
    }
    inner(out);
    if needed {
        out.push_str(" )");
    }
}

fn join(out: &mut String, parts: &[Syntax], sign: &str, within: Within) {
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            out.push_str(sign);
        }
        write(out, part, within);
    }
}

fn around(out: &mut String, before: &str, text: &str, after: &str) {
    out.push_str(before);
    out.push_str(text);
    out.push_str(after);
}

/// Letters in quotes. EBNF cannot write both kinds of quotes in one, so such letters are put together.
fn literal(out: &mut String, text: &str) {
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
        let mut out = String::new();
        write(&mut out, self, Within::Choice);
        f.write_str(&out)
    }
}

impl fmt::Display for SyntaxRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if plain(self.name()) {
            write!(f, "{} = {} ;", self.name(), self.body())
        } else {
            write!(f, "<{}> = {} ;", self.name(), self.body())
        }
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
