//! Takes out of a text what steers a terminal, and shows what a reader could miss.

use crate::model::form::revealed;

/// The spaces that a tab becomes.
const TAB: &str = "    ";

/// Whether nothing has to change: what almost every line is.
fn plain(text: &str) -> bool {
    text.bytes()
        .all(|b| b == b'\n' || (b' '..=b'~').contains(&b))
}

/// Stands where a text for the terminal was taken out, such as a title or the address of a link.
/// Someone could hide words from the reader in it.
const HIDDEN: &str = "‹…›";

/// The length of a sequence such as a color in `rest`, which follows its escape character and `[`:
/// parameters, signs between, one final character. `None` if it is not finished or none at all.
fn control(rest: &str) -> Option<usize> {
    let params = rest.bytes().take_while(|b| (b'0'..=b'?').contains(b));
    let params = params.count();
    let between = rest[params..].bytes();
    let between = between.take_while(|b| (b' '..=b'/').contains(b)).count();
    let last = rest.as_bytes().get(params + between)?;
    (b'@'..=b'~').contains(last).then_some(params + between + 1)
}

/// The length of a text for the terminal in `rest` and of its end sign. `None` if the line ends or
/// another sequence begins before.
fn string(rest: &str) -> Option<(usize, usize)> {
    let end = rest.find(['\n', '\r', '\u{7}', '\u{1b}'])?;
    match &rest[end..] {
        sign if sign.starts_with('\u{7}') => Some((end, 1)),
        sign if sign.starts_with("\u{1b}\\") => Some((end, 2)),
        _ => None,
    }
}

/// How much of `rest` belongs to the escape character before it (ECMA-48), and whether it held
/// words. Of a sequence that is not finished only the start goes: the words behind it are the
/// reader's.
fn sequence(rest: &str) -> (usize, bool) {
    match rest.chars().next() {
        Some('[') => (1 + control(&rest[1..]).unwrap_or(0), false),
        Some(']' | 'P' | 'X' | '^' | '_') => match string(&rest[1..]) {
            // The end of a link has no address.
            Some((words, sign)) => (1 + words + sign, !matches!(&rest[1..=words], "" | "8;;")),
            None => (1, false),
        },
        // Such as the choice of a character set: signs between, one final character.
        Some(_) => {
            let between = rest.bytes().take_while(|b| (b' '..=b'/').contains(b));
            let between = between.count();
            let last = rest.as_bytes().get(between);
            let ends = last.is_some_and(|b| (b'0'..=b'~').contains(b));
            (if ends { between + 1 } else { 0 }, false)
        }
        None => (0, false),
    }
}

/// The text without sequences for a terminal, with one kind of line break and with spaces for tabs.
fn unsteered(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['\u{1b}', '\r', '\t']) {
        out.push_str(&rest[..at]);
        let sign = rest.as_bytes()[at];
        rest = &rest[at + 1..];
        match sign {
            b'\t' => out.push_str(TAB),
            b'\r' => {
                rest = rest.strip_prefix('\n').unwrap_or(rest);
                out.push('\n');
            }
            _ => {
                let (length, hidden) = sequence(rest);
                rest = &rest[length..];
                if hidden {
                    out.push_str(HIDDEN);
                }
            }
        }
    }
    out.push_str(rest);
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
