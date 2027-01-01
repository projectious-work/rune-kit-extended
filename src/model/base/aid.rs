//! What the models of the notations share to say what can stand at a caret (`notation-source`).

use std::ops::Range;

use super::source::{MOST_AIDED, SourceHint, SourceOption};

/// Says a text by its English form in the language of the user.
pub(crate) type Say<'a> = &'a dyn Fn(&str) -> String;

/// Where the caret stands in a template.
const CARET: char = '‸';

/// An option in a table: how it shows, what it means, and what it puts in, in which `‸` is the caret.
pub(crate) type Entry = (&'static str, &'static str, &'static str);

/// The options for a caret, as they are collected.
pub(crate) struct Aid<'a> {
    /// The text before the caret.
    pub(crate) before: &'a str,
    say: Say<'a>,
    options: Vec<SourceOption>,
}

impl<'a> Aid<'a> {
    /// Help for the byte `caret` of a text; none for a long text or a caret within a letter.
    pub(crate) fn at(text: &'a str, caret: usize, say: Say<'a>) -> Option<Aid<'a>> {
        let before = text.get(..caret).filter(|_| text.len() <= MOST_AIDED)?;
        Some(Aid {
            before,
            say,
            options: Vec::new(),
        })
    }

    /// The line up to the caret.
    pub(crate) fn line(&self) -> &'a str {
        self.before.rsplit('\n').next().unwrap_or_default()
    }

    /// The bytes before the caret whose letters all fit: the word that is being typed.
    pub(crate) fn word(&self, fits: impl Fn(char) -> bool) -> Range<usize> {
        self.before.trim_end_matches(fits).len()..self.before.len()
    }

    /// The place of the caret, for what follows the typed letters.
    pub(crate) fn here(&self) -> Range<usize> {
        self.before.len()..self.before.len()
    }

    /// Offers something in place of the bytes `typed`.
    pub(crate) fn add(&mut self, typed: &Range<usize>, label: &str, means: &str, insert: &str) {
        let means = if means.is_empty() {
            String::new()
        } else {
            (self.say)(means)
        };
        self.add_said(typed, label, means, insert);
    }

    /// The same with a meaning that is not a text of the library, such as a title.
    pub(crate) fn add_said(
        &mut self,
        typed: &Range<usize>,
        label: &str,
        means: String,
        insert: &str,
    ) {
        let (before, after) = insert.split_once(CARET).unwrap_or((insert, ""));
        let option = SourceOption::new(label, means, typed.clone(), format!("{before}{after}"));
        self.options.push(option.back(after.len()));
    }

    /// Offers all of a table.
    pub(crate) fn all(&mut self, typed: &Range<usize>, table: &[Entry]) {
        for (label, means, insert) in table {
            self.add(typed, label, means, insert);
        }
    }

    /// The same, set apart from what stands before it by a space where there is none.
    pub(crate) fn all_apart(&mut self, typed: &Range<usize>, table: &[Entry]) {
        let last = self.before[..typed.start].chars().next_back();
        let gap = last.is_some_and(|c| !c.is_whitespace());
        for (label, means, insert) in table {
            if gap {
                self.add(typed, label, means, &format!(" {insert}"));
            } else {
                self.add(typed, label, means, insert);
            }
        }
    }

    /// What was offered.
    pub(crate) fn done(self) -> Vec<SourceOption> {
        self.options
    }
}

/// The lines of a help from a table: how something is written, and what it means.
pub(crate) fn hints(lines: &[(&str, &str)], say: Say<'_>) -> Vec<SourceHint> {
    let hint = |(write, means): &(&str, &str)| SourceHint::new(*write, say(means));
    lines.iter().map(hint).collect()
}

/// The bytes of the word at a line and a character in it, both counted from 1. A place beyond the
/// text is its end.
pub(crate) fn at_place(text: &str, line: usize, column: usize) -> Range<usize> {
    let lines = text.split_inclusive('\n');
    let from: usize = lines.take(line.saturating_sub(1)).map(str::len).sum();
    let rest = text[from..].split('\n').next().unwrap_or_default();
    let within = rest.char_indices().nth(column.saturating_sub(1));
    word_from(text, from + within.map_or(rest.len(), |(at, _)| at))
}

/// The bytes of a whole line, counted from 1, without the spaces around it.
pub(crate) fn whole_line(text: &str, line: usize) -> Range<usize> {
    let lines = text.split_inclusive('\n');
    let from: usize = lines.take(line.saturating_sub(1)).map(str::len).sum();
    let rest = text[from..].split('\n').next().unwrap_or_default();
    let from = from + rest.len() - rest.trim_start().len();
    from..from + rest.trim().len()
}

/// The word that begins at a byte, or the sign there.
pub(crate) fn word_from(text: &str, from: usize) -> Range<usize> {
    let rest = &text[from..];
    let fits = |c: char| c.is_alphanumeric() || c == '_';
    let word = rest.len() - rest.trim_start_matches(fits).len();
    let sign = rest.chars().next().filter(|c| *c != '\n');
    from..from + word.max(sign.map_or(0, char::len_utf8))
}

/// A name without its spaces around it and not longer than a line of the list shows.
pub(crate) fn short(name: &str) -> String {
    const MOST: usize = 60;
    let name = name.trim();
    match name.char_indices().nth(MOST) {
        Some((end, _)) => format!("{}…", &name[..end]),
        None => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_leaves_the_caret_at_its_sign() {
        let say = |text: &str| text.to_owned();
        let mut aid = Aid::at("ab x", 2, &say).unwrap();
        let typed = aid.word(char::is_alphabetic);
        aid.add(&typed, "abc", "", "abc(‸)");
        let option = aid.done().remove(0);
        assert_eq!((option.replace, option.caret), (0..2, 4));
        assert_eq!(option.insert, "abc()");
        assert!(Aid::at("é", 1, &say).is_none());
    }

    #[test]
    fn places_never_split_a_letter() {
        let text = "é = 1\n  ünd so";
        assert_eq!(&text[at_place(text, 2, 3)], "ünd");
        assert_eq!(&text[whole_line(text, 2)], "ünd so");
        for (line, column) in [(1, 99), (9, 9), (0, 0), (2, 99)] {
            assert!(text.get(at_place(text, line, column)).is_some());
        }
    }
}
