//! Whose symbols a text of a circuit or a logic diagram asks for (`figure-texts`).

use std::ops::Range;

use super::notation::NotationError;
use super::phrase::{Form, Read, Slot, Speech, Start, Value};

/// How gates look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Norm {
    /// Rectangles with a sign, after IEC 60617.
    #[default]
    Iec,
    /// The curved shapes that are usual in the United States.
    Us,
}

/// The words of the norms.
const WORDS: [(&str, &str); 2] = [
    ("iec", "the symbols of IEC 60617"),
    ("us", "the symbols of the United States"),
];

const TWICE: &str = "There is a line with the symbols already.";

#[cfg(test)]
pub(super) const SAID: [&str; 1] = [TWICE];

/// The line that says whose symbols are drawn.
pub(super) const SYMBOLS: Form =
    Form::new("symbols", "whose symbols are drawn", Start::Word).with(&[Slot::Choice(&WORDS)]);

/// The norm that the lines ask for.
pub(super) fn norm(lines: &[Read]) -> Result<Norm, NotationError> {
    let mut own = lines.iter().filter(|l| l.form.word == SYMBOLS.word);
    let first = own.next();
    if let Some(second) = own.next() {
        return Err(second.wrong(TWICE));
    }
    Ok(match first.map(|line| line.values.as_slice()) {
        Some([Value::Chosen(1)]) => Norm::Us,
        _ => Norm::Iec,
    })
}

fn word(norm: Norm) -> &'static str {
    match norm {
        Norm::Iec => WORDS[0].0,
        Norm::Us => WORDS[1].0,
    }
}

/// The line for a norm; nothing for the usual one.
pub(super) fn written_norm(norm: Norm) -> String {
    match norm {
        Norm::Iec => String::new(),
        Norm::Us => format!("symbols {}\n", word(norm)),
    }
}

/// The change of a text that asks for these symbols.
pub(super) fn with_symbols(
    speech: &Speech,
    text: &str,
    norm: Norm,
) -> Option<(Range<usize>, String)> {
    speech.read(text).ok()?;
    let Some(words) = speech.setting(text, SYMBOLS.word) else {
        return Some((0..0, format!("symbols {}\n", word(norm))));
    };
    Some((words.get(1)?.at.clone(), word(norm).to_owned()))
}
