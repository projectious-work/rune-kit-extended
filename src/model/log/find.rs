//! Finds a text whatever the case of its letters.

use std::ops::Range;

/// The text in small letters, letter by letter. A letter that has no single small one stays, so that
/// each place can be found again in the text.
fn small(c: char) -> char {
    let mut all = c.to_lowercase();
    match (all.next(), all.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

/// The most letters of a query. What is longer is searched for by its start.
const LETTERS: usize = 200;

/// What the user looks for, ready to compare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Query(Vec<char>);

impl Query {
    pub(super) fn new(text: &str) -> Query {
        Query(text.trim().chars().take(LETTERS).map(small).collect())
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The end of the query in `rest`, if `rest` starts with it.
    fn at(&self, rest: &str) -> Option<usize> {
        let mut letters = rest.char_indices();
        for wanted in &self.0 {
            let (_, c) = letters.next()?;
            if small(c) != *wanted {
                return None;
            }
        }
        Some(letters.next().map_or(rest.len(), |(at, _)| at))
    }

    pub(super) fn is_in(&self, text: &str) -> bool {
        !self.is_empty()
            && text
                .char_indices()
                .any(|(at, _)| self.at(&text[at..]).is_some())
    }

    fn all_in(&self, text: &str, most: usize) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut from = 0;
        while found.len() < most && !self.is_empty() {
            let next = text[from..].char_indices().find_map(|(at, _)| {
                let start = from + at;
                Some(start..start + self.at(&text[start..])?)
            });
            let Some(range) = next else { break };
            from = range.end;
            found.push(range);
        }
        found
    }
}

/// The first `most` places of `query` in `text`, in bytes, whatever the case. An empty query is
/// nowhere.
pub fn matches(text: &str, query: &str, most: usize) -> Vec<Range<usize>> {
    Query::new(query).all_in(text, most)
}
