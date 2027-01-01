//! What the texts of the drawings share: lines of names, signs and texts in quotes (`edit-beside`).
//!
//! Each line says one part. `#` begins a comment. A name with other letters stands in quotes, in which
//! `\"` is a quote, `\\` a backslash and `\n` the end of a line. A formula between two dollar signs stands
//! there as it is, such as `"$\nu_e$"`; a dollar sign that begins none is `\$`.

use std::ops::Range;

use super::super::base::{SourceMistake, SourceOption};

/// The most bytes of the text of a drawing.
pub const MOST_NOTATION_BYTES: usize = 200_000;

/// Why the text of a drawing cannot be read. The text itself is not part of the error (`RKA-060`).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{words} (at byte {})", at.start)]
pub struct NotationError {
    /// The bytes that it is about. An empty range is a place where something is missing.
    pub at: Range<usize>,
    /// What is wrong, in English; the texts of the drawings have it in other languages.
    pub words: &'static str,
}

impl NotationError {
    pub(super) fn new(at: Range<usize>, words: &'static str) -> NotationError {
        NotationError { at, words }
    }

    /// The error for an editor. `say` gives the words in the language of the user, such as
    /// [`DrawingMessages::say`](crate::view::messages::DrawingMessages::say).
    pub fn mistake(&self, say: &dyn Fn(&str) -> String) -> SourceMistake {
        SourceMistake::new(self.at.clone(), say(self.words))
    }
}

/// What a word of a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Letters without quotes, such as a name, a word of the notation or a number.
    Plain,
    /// A text in quotes.
    Quoted,
    /// `->`, `:` or `,`.
    Sign,
}

/// A word of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Word {
    pub(super) kind: Kind,
    /// Without the quotes.
    pub(super) text: String,
    pub(super) at: Range<usize>,
}

impl Word {
    pub(super) fn is(&self, sign: &str) -> bool {
        self.kind != Kind::Quoted && self.text == sign
    }

    /// The name, if it is none of the signs.
    pub(super) fn name(&self) -> Option<&str> {
        (self.kind != Kind::Sign).then_some(self.text.as_str())
    }
}

/// The lines of a text that say something, each with its words and its bytes.
pub(super) struct Line {
    pub(super) words: Vec<Word>,
    pub(super) at: Range<usize>,
}

/// Takes a text apart.
pub(super) fn lines(text: &str) -> Result<Vec<Line>, NotationError> {
    if text.len() > MOST_NOTATION_BYTES {
        let end = text.len()..text.len();
        return Err(NotationError::new(end, "This text is too long."));
    }
    let mut out = Vec::new();
    let mut from = 0;
    for line in text.split_inclusive('\n') {
        let words = words(line, from)?;
        let end = from + line.trim_end().len();
        if !words.is_empty() {
            out.push(Line {
                words,
                at: from..end,
            });
        }
        from += line.len();
    }
    Ok(out)
}

/// The words of one line, which begins at the byte `from`.
fn words(line: &str, from: usize) -> Result<Vec<Word>, NotationError> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = line[at..].chars().next() {
        let begin = at;
        let (kind, text) = match c {
            _ if c.is_whitespace() || c == '\u{feff}' => {
                at += c.len_utf8();
                continue;
            }
            '#' => break,
            '"' => (Kind::Quoted, quoted(line, &mut at, from)?),
            ':' | ',' => {
                at += 1;
                (Kind::Sign, c.to_string())
            }
            _ if line[at..].starts_with("->") => {
                at += 2;
                (Kind::Sign, "->".to_owned())
            }
            _ => {
                at += plain(&line[at..]);
                (Kind::Plain, line[begin..at].to_owned())
            }
        };
        out.push(Word {
            kind,
            text,
            at: from + begin..from + at,
        });
    }
    Ok(out)
}

/// How many bytes the letters without quotes have that begin here.
fn plain(rest: &str) -> usize {
    let mut end = 0;
    for (at, c) in rest.char_indices() {
        let ends = c.is_whitespace() || matches!(c, '"' | ':' | ',' | '#' | '\u{feff}');
        if ends || (at > 0 && rest[at..].starts_with("->")) {
            break;
        }
        end = at + c.len_utf8();
    }
    end
}

pub(super) fn quoted(line: &str, at: &mut usize, from: usize) -> Result<String, NotationError> {
    let begin = *at;
    let mut text = String::new();
    let mut next = begin + 1;
    while let Some(c) = line[next..].chars().next() {
        if let Some(formula) = formula(&line[next..]) {
            text.push_str(formula);
            next += formula.len();
            continue;
        }
        next += c.len_utf8();
        match c {
            '"' => {
                *at = next;
                return Ok(text);
            }
            '\n' => break,
            '\\' => {
                let Some(sign) = line[next..].chars().next().filter(|c| *c != '\n') else {
                    break;
                };
                next += sign.len_utf8();
                text.push(match sign {
                    'n' => '\n',
                    'r' => '\r',
                    _ => sign,
                });
            }
            _ => text.push(c),
        }
    }
    let end = begin + line[begin..].trim_end().len();
    let at = from + begin..from + end;
    Err(NotationError::new(at, "Nothing closes this quote."))
}

/// The formula with both dollar signs that begins here. It holds no quote and no end of a line.
fn formula(text: &str) -> Option<&str> {
    let inside = text.strip_prefix('$')?;
    let end = inside.find(['$', '"', '\n', '\r'])?;
    inside[end..].starts_with('$').then(|| &text[..end + 2])
}

/// A name as it is written: in quotes where it could be read as something else.
pub(super) fn written(name: &str) -> String {
    let simple = !name.is_empty() && plain(name) == name.len();
    if simple && !name.starts_with("->") {
        return name.to_owned();
    }
    quotes(name)
}

/// A text in quotes.
pub(super) fn quotes(text: &str) -> String {
    let mut out = String::from("\"");
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(formula) = formula(rest) {
            out.push_str(formula);
            rest = &rest[formula.len()..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match c {
            '"' | '\\' | '$' => out.extend(['\\', c]),
            // A text stands in one line.
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A number with all digits that it needs to be read as the same one.
pub(super) fn exact(value: f32) -> String {
    // No minus before a zero.
    format!("{}", value + 0.0)
}

/// A number with at most two digits after the point, for what a drag gives.
pub(super) fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// The words of the line before the caret, and the bytes of the one that is being typed; none within a
/// quote or a comment.
pub(super) fn before_caret(text: &str, caret: usize) -> Option<(Vec<Word>, Range<usize>)> {
    let before = text.get(..caret)?;
    let from = before.rfind('\n').map_or(0, |at| at + 1);
    let mut found = words(&before[from..], from).ok()?;
    let typed = found.pop_if(|w| w.kind == Kind::Plain && w.at.end == caret);
    let typed = typed.map_or(caret..caret, |word| word.at);
    // A comment ends the words, but not the line.
    let rest = found.last().map_or(from, |w| w.at.end);
    if typed.is_empty() && before[rest..].contains('#') {
        return None;
    }
    Some((found, typed))
}

/// An option in place of the typed word, with a space before it where one is needed.
pub(super) fn option(
    text: &str,
    typed: &Range<usize>,
    label: &str,
    detail: String,
    insert: &str,
) -> SourceOption {
    let last = text[..typed.start].chars().next_back();
    let gap = last.is_some_and(|c| !c.is_whitespace());
    let gap = if gap && !insert.starts_with([',', ':']) {
        " "
    } else {
        ""
    };
    SourceOption::new(label, detail, typed.clone(), format!("{gap}{insert}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_quotes_are_read_as_they_are_written() {
        for name in [
            "q0",
            "a b",
            "say \"x\"",
            "back\\slash",
            "two\nlines\r",
            "\\n",
            "->",
            "a->b",
            "x:1",
            "",
            "é",
            "#1",
            r"$\nu_e$ and $\\$",
            "$5",
            "$a\n$ \\ $",
            "$ \" $x$",
            "$$",
            "\\$x$",
        ] {
            let line = written(name);
            let words = &lines(&line).unwrap()[0].words;
            assert_eq!((words.len(), words[0].text.as_str()), (1, name), "{line}");
        }
    }

    #[test]
    fn a_formula_in_quotes_stands_as_it_is() {
        let text = r#""$\bar\nu_e$ \\ \$""#;
        let words = &lines(text).unwrap()[0].words;
        assert_eq!(words[0].text, r"$\bar\nu_e$ \ $");
        assert_eq!(quotes(&words[0].text), text);
        assert!(lines(r#""$\nu"#).is_err());
    }

    #[test]
    fn a_line_has_words_with_their_bytes() {
        let read = lines("# all\n\né -> b: \"x y\", 2 # end\n").unwrap();
        assert_eq!(read.len(), 1);
        let texts: Vec<_> = read[0].words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, ["é", "->", "b", ":", "x y", ",", "2"]);
        assert_eq!(read[0].words[2].at, 13..14);
        assert_eq!(lines("a \"b\n").err().unwrap().at, 2..4);
        let long = "a".repeat(MOST_NOTATION_BYTES + 1);
        assert!(lines(&long).is_err());
    }

    #[test]
    fn numbers_are_short() {
        assert_eq!(
            [1.0, 0.25, -0.001, 1.5].map(number),
            ["1", "0.25", "0", "1.5"]
        );
        for value in [1.0 / 3.0, -0.0, 1e-9, 999.999_94] {
            assert_eq!(exact(value).parse::<f32>().unwrap(), value);
        }
    }
}
