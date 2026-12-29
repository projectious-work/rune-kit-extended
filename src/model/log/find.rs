//! Finds a text whatever the case of its letters.

use std::ops::Range;

/// The text in small letters, letter by letter. A letter that has no single small one stays, so that
/// each place can be found again in the text.
fn small(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut all = c.to_lowercase();
    match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

/// The most letters of a query. What is longer is searched for by its start.
pub(crate) const LETTERS: usize = 200;

/// What the user looks for, ready to compare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Query {
    letters: Vec<char>,
    /// For each letter, how many of the first ones also end there. A search goes on with them when
    /// the next letter does not fit, and never reads the text twice.
    again: Vec<usize>,
}

impl Query {
    pub(super) fn new(text: &str) -> Query {
        let letters: Vec<_> = text.trim().chars().take(LETTERS).map(small).collect();
        let mut again = Vec::with_capacity(letters.len());
        let mut fit = 0;
        for (at, c) in letters.iter().enumerate() {
            while fit > 0 && letters[fit] != *c {
                fit = again[fit - 1];
            }
            if at > 0 && letters[fit] == *c {
                fit += 1;
            }
            again.push(fit);
        }
        Query { letters, again }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    pub(super) fn is_in(&self, text: &str) -> bool {
        !self.all_in(text, 1).is_empty()
    }

    fn all_in(&self, text: &str, most: usize) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        if self.is_empty() || most == 0 {
            return found;
        }
        let mut fit = 0;
        for (at, c) in text.char_indices() {
            let wanted = small(c);
            while fit > 0 && self.letters[fit] != wanted {
                fit = self.again[fit - 1];
            }
            if self.letters[fit] == wanted {
                fit += 1;
            }
            if fit == self.letters.len() {
                let end = at + c.len_utf8();
                let start = text[..end].char_indices().rev().nth(fit - 1);
                found.push(start.map_or(0, |(start, _)| start)..end);
                if found.len() == most {
                    break;
                }
                fit = 0;
            }
        }
        found
    }
}

/// The first `most` places of `query` in `text`, in bytes, whatever the case. An empty query is
/// nowhere.
pub fn matches(text: &str, query: &str, most: usize) -> Vec<Range<usize>> {
    Query::new(query).all_in(text, most)
}
