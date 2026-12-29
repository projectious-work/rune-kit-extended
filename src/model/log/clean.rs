//! Takes out of a text what steers a terminal, and shows what a reader could miss.

use std::iter::Peekable;
use std::str::Chars;

use crate::model::form::revealed;

/// The spaces that a tab becomes.
const TAB: &str = "    ";

/// Whether nothing has to change: what almost every line is.
fn plain(text: &str) -> bool {
    text.bytes()
        .all(|b| b == b'\n' || (b' '..=b'~').contains(&b))
}

/// Skips the rest of a sequence that began with an escape character (ECMA-48).
fn skip(rest: &mut Peekable<Chars<'_>>) {
    match rest.next() {
        // Such as a color: parameters, then one final character.
        Some('[') => {
            while let Some(&c) = rest.peek() {
                // A line break or a further escape ends what was never finished.
                if c == '\n' || c == '\u{1b}' {
                    break;
                }
                rest.next();
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        }
        // Such as a title or a link: a text up to its end sign.
        Some(']' | 'P' | 'X' | '^' | '_') => {
            while let Some(&c) = rest.peek() {
                if c == '\n' {
                    break;
                }
                rest.next();
                if c == '\u{7}' {
                    break;
                }
                if c == '\u{1b}' {
                    rest.next_if_eq(&'\\');
                    break;
                }
            }
        }
        _ => {}
    }
}

/// The text without sequences for a terminal, with one kind of line break and with spaces for tabs.
fn unsteered(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '\u{1b}' => skip(&mut rest),
            '\r' => {
                rest.next_if_eq(&'\n');
                out.push('\n');
            }
            '\t' => out.push_str(TAB),
            _ => out.push(c),
        }
    }
    out
}

/// The text as a log shows and copies it. Spaces at the start stay, because they show the structure
/// of a stack trace; line breaks and spaces at the end go.
pub(super) fn clean(text: &str) -> String {
    if plain(text) {
        return text.trim_end().to_owned();
    }
    let text = unsteered(text);
    let text = text.trim_end_matches([' ', '\n']);
    let inner = text.trim_start_matches([' ', '\n']);
    let mut out = text[..text.len() - inner.len()].to_owned();
    out.push_str(&revealed(inner));
    out
}

/// A short text in one line.
pub(super) fn one_line(text: &str) -> String {
    clean(text).replace('\n', " ").trim().to_owned()
}
