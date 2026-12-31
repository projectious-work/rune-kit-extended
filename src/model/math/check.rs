//! What a formula may ask for, looked at before RaTeX reads it, and what its reader reports.

use std::ops::Range;

use ratex_parser::ParseError;

use super::{MOST_BYTES, MathError, MathErrorKind};

/// How deep the parts of a formula may lie in each other.
const MOST_DEEP: usize = 16;
/// How deep tables may lie in each other. RaTeX has no limit of its own that saves the stack here.
const MOST_TABLES: usize = 4;

/// Commands that give commands a meaning. With them a short text could stand for one that the checks
/// refuse.
const DEFINING: [&str; 15] = [
    "\\def",
    "\\gdef",
    "\\edef",
    "\\xdef",
    "\\let",
    "\\futurelet",
    "\\global",
    "\\long",
    "\\newcommand",
    "\\renewcommand",
    "\\providecommand",
    "\\csname",
    "\\expandafter",
    "\\noexpand",
    "\\DeclareMathOperator",
];

/// The commands and braces of a text, each with its place.
fn signs(tex: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let bytes = tex.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(&byte) = bytes.get(at) {
            let start = at;
            at += 1;
            match byte {
                b'\\' => {
                    let letters = bytes[at..].iter().take_while(|b| b.is_ascii_alphabetic());
                    let letters = letters.count();
                    // A command is a word, or one sign.
                    let one = tex[at..].chars().next().map_or(0, char::len_utf8);
                    at += if letters > 0 { letters } else { one };
                    return Some(start..at);
                }
                b'{' | b'}' => return Some(start..at),
                _ => {}
            }
        }
        None
    })
}

/// Refuses a text that asks for too much, before it is read.
pub(super) fn check(tex: &str) -> Result<(), MathError> {
    if tex.trim().is_empty() {
        return Err(MathError::new(MathErrorKind::Empty));
    }
    if tex.len() > MOST_BYTES {
        return Err(MathError::new(MathErrorKind::TooLong));
    }
    // What a comment or a literal text holds ends nothing, so there every table counts.
    let literal = tex.contains('%') || tex.contains("\\verb") || tex.contains("\\url");
    let (mut deep, mut tables) = (0_usize, 0_usize);
    for place in signs(tex) {
        match &tex[place.clone()] {
            "{" | "\\left" => deep += 1,
            "}" | "\\right" => deep = deep.saturating_sub(1),
            "\\begin" => tables += 1,
            "\\end" if !literal => tables = tables.saturating_sub(1),
            sign if DEFINING.contains(&sign) => {
                return Err(MathError::placed(MathErrorKind::Definition, place, tex));
            }
            _ => {}
        }
        if deep > MOST_DEEP || tables > MOST_TABLES {
            return Err(MathError::placed(MathErrorKind::TooDeep, place, tex));
        }
    }
    Ok(())
}

/// The first brace without a partner.
fn lonely(tex: &str) -> Option<Range<usize>> {
    let mut open = Vec::new();
    for place in signs(tex) {
        match &tex[place.clone()] {
            "{" => open.push(place),
            "}" if open.pop().is_none() => return Some(place),
            _ => {}
        }
    }
    open.pop()
}

/// What the reader of RaTeX found wrong.
pub(super) fn fault(tex: &str, error: &ParseError) -> MathError {
    let says = |parts: &[&str]| parts.iter().any(|part| error.message.contains(part));
    let kind = if says(&["Undefined control sequence", "No such environment"]) {
        MathErrorKind::UnknownCommand
    } else if says(&["Recursion limit"]) {
        MathErrorKind::TooDeep
    } else if says(&["limit exceeded", "Too many expansions"]) {
        MathErrorKind::TooLarge
    } else if says(&["Double su"]) {
        MathErrorKind::DoubleScript
    } else if let Some(place) = lonely(tex) {
        return MathError::placed(MathErrorKind::MissingBrace, place, tex);
    } else if says(&["Mismatch", "\\right", "\\end", "Expected ]"]) {
        MathErrorKind::MissingBrace
    } else if says(&[
        "Expected group",
        "argument",
        "end of input",
        "Expected delimiter",
    ]) {
        MathErrorKind::MissingArgument
    } else {
        MathErrorKind::Syntax
    };
    // A place within a command that stands for others counts there, not in this text.
    let place = error.loc.as_ref().map(|loc| loc.start..loc.end);
    match place.filter(|place| tex.get(place.clone()).is_some()) {
        Some(place) => MathError::placed(kind, place, tex),
        None => MathError::new(kind),
    }
}
