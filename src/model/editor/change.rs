//! `TextChange`: one replacement in a text.

use std::fmt;
use std::ops::Range;

/// Replaces one range of a text. Its debug output does not contain the text.
#[derive(Clone, PartialEq, Eq)]
pub struct TextChange {
    /// The bytes that go.
    pub range: Range<usize>,
    /// What comes in their place.
    pub insert: String,
    /// What is selected afterwards, in bytes of the new text.
    pub select: Range<usize>,
}

impl fmt::Debug for TextChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextChange")
            .field("range", &self.range)
            .field("insert", &self.insert.len())
            .field("select", &self.select)
            .finish()
    }
}

/// `at`, moved back to the start of the letter that it is in, and into the text.
pub(super) fn floor(text: &str, at: usize) -> usize {
    text.floor_char_boundary(at.min(text.len()))
}

/// The range in the text that a caller meant: in order and not within a letter.
pub(super) fn clean(text: &str, range: &Range<usize>) -> Range<usize> {
    let (a, b) = (floor(text, range.start), floor(text, range.end));
    a.min(b)..a.max(b)
}

impl TextChange {
    /// What changed between two texts, as one replacement. The new end is selected. `None` if they
    /// are the same.
    pub fn between(before: &str, after: &str) -> Option<TextChange> {
        if before == after {
            return None;
        }
        let same = |a: &u8, b: &u8| a == b;
        let start = before
            .as_bytes()
            .iter()
            .zip(after.as_bytes())
            .take_while(|(a, b)| same(a, b))
            .count();
        let mut start = start;
        // The bytes before `start` are alike, so a boundary in one text is one in the other
        // unless the letter that follows begins there in only one of them.
        while !before.is_char_boundary(start) || !after.is_char_boundary(start) {
            start -= 1;
        }
        let most = before.len().min(after.len()) - start;
        let mut end = before
            .as_bytes()
            .iter()
            .rev()
            .zip(after.as_bytes().iter().rev())
            .take(most)
            .take_while(|(a, b)| same(a, b))
            .count();
        while !before.is_char_boundary(before.len() - end)
            || !after.is_char_boundary(after.len() - end)
        {
            end -= 1;
        }
        let insert = after[start..after.len() - end].to_owned();
        let caret = after.len() - end;
        Some(TextChange {
            range: start..before.len() - end,
            insert,
            select: caret..caret,
        })
    }

    /// The text after the change. A range outside the text is moved into it.
    pub fn apply(&self, text: &str) -> String {
        let range = clean(text, &self.range);
        let mut out = String::with_capacity(text.len() - range.len() + self.insert.len());
        out.push_str(&text[..range.start]);
        out.push_str(&self.insert);
        out.push_str(&text[range.end..]);
        out
    }

    /// Where a place of the old text is in the new one. A place at the edge of the change stays
    /// before what comes in, or goes behind it if `after` is set. A place in what went is at its
    /// edge.
    pub fn map(&self, at: usize, after: bool) -> usize {
        let Range { start, end } = self.range;
        if at < start || (at == start && !after) {
            at
        } else if at > end || (at == end && after) {
            at - (end - start) + self.insert.len()
        } else if after {
            start + self.insert.len()
        } else {
            start
        }
    }
}

/// Several replacements in one text that become one.
#[derive(Default)]
pub(super) struct Edits(Vec<(Range<usize>, String)>);

impl Edits {
    pub(super) fn replace(&mut self, range: Range<usize>, insert: impl Into<String>) {
        self.0.push((range, insert.into()));
    }

    pub(super) fn extend(&mut self, more: Vec<(Range<usize>, String)>) {
        self.0.extend(more);
    }

    pub(super) fn insert(&mut self, at: usize, insert: impl Into<String>) {
        self.replace(at..at, insert);
    }

    /// Where `at` is afterwards. What comes in at that place stands before it.
    fn moved(&self, at: usize, before: bool) -> usize {
        let mut out = at;
        for (range, insert) in &self.0 {
            if range.start < at || (range.start == at && range.is_empty() && !before) {
                out += insert.len();
                out -= range.end.min(at) - range.start;
            }
        }
        out
    }

    /// One change that does all of them. `select` is in the old text; what comes in at its edges
    /// stays outside. `None` if there is nothing to do.
    pub(super) fn into_change(mut self, text: &str, select: &Range<usize>) -> Option<TextChange> {
        self.0.sort_by_key(|(range, _)| (range.start, range.end));
        let start = self.0.first()?.0.start;
        let end = self.0.iter().map(|(range, _)| range.end).max()?;
        let mut insert = String::new();
        let mut at = start;
        for (range, new) in &self.0 {
            insert.push_str(&text[at..range.start.max(at)]);
            insert.push_str(new);
            at = at.max(range.end);
        }
        let from = self.moved(select.start, false);
        let to = if select.is_empty() {
            from
        } else {
            self.moved(select.end, true)
        };
        Some(TextChange {
            range: start..end,
            insert,
            select: from..to.max(from),
        })
    }
}
