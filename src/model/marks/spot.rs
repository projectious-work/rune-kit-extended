//! What a mark is on.

use std::fmt;
use std::ops::Range;

use super::{MARK_SPOTS, MARK_TEXT, short};
use crate::model::base::{Id, ModelError};

/// How much of the text before and after some words helps to find them again, in characters.
const AROUND: usize = 32;
/// How far an area may reach beyond its thing, in shares of it.
const BEYOND: f32 = 1_000.0;
/// The same where the sides may be units of the data.
const BEYOND_VALUE: f32 = 1e15;

/// The thing in a view that a mark is on. The view finds it again by its identity, wherever it
/// shows now.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum MarkAnchor {
    /// The view as a whole. For a picture this is the picture.
    Whole,
    /// An element by its key, without the key of the view before it. Every view has this.
    Element(String),
    /// A page of a document, from 0.
    Page(usize),
    /// A cell of a table.
    Cell {
        /// The identity of the row.
        row: Id,
        /// The identity of the column.
        column: Id,
    },
    /// Something with an identity: a node, a task, an appointment, a block of text, a formula.
    Item {
        /// What it is, such as `node`; the view says which names it has.
        kind: String,
        /// Its identity.
        id: Id,
    },
    /// A value of a chart.
    Value {
        /// The identity of the series.
        series: Id,
        /// The place on the axis of the series.
        at: f64,
        /// Which of the values of the series at this place, from 0 in the order of the data.
        nth: usize,
    },
}

impl MarkAnchor {
    /// Something with an identity.
    pub fn item(kind: impl Into<String>, id: Id) -> MarkAnchor {
        MarkAnchor::Item {
            kind: kind.into(),
            id,
        }
    }

    /// The first value of a series at a place on its axis.
    pub fn value(series: Id, at: f64) -> MarkAnchor {
        MarkAnchor::Value { series, at, nth: 0 }
    }

    fn check(&self) -> Result<(), ModelError> {
        match self {
            MarkAnchor::Whole | MarkAnchor::Page(_) => Ok(()),
            MarkAnchor::Element(key) => short(&[key]),
            MarkAnchor::Cell { row, column } => short(&[row.as_str(), column.as_str()]),
            MarkAnchor::Item { kind, id } => short(&[kind, id.as_str()]),
            MarkAnchor::Value { at, .. } if !at.is_finite() => {
                Err(ModelError::NonFinite { index: 0 })
            }
            MarkAnchor::Value { series, .. } => short(&[series.as_str()]),
        }
    }
}

impl fmt::Debug for MarkAnchor {
    /// Without keys and identities, which may contain words of the user.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarkAnchor::Whole => f.write_str("Whole"),
            MarkAnchor::Element(_) => f.write_str("Element"),
            MarkAnchor::Page(page) => f.debug_tuple("Page").field(page).finish(),
            MarkAnchor::Cell { .. } => f.write_str("Cell"),
            MarkAnchor::Item { kind, .. } => f.debug_tuple("Item").field(kind).finish(),
            MarkAnchor::Value { .. } => f.write_str("Value"),
        }
    }
}

/// Some words in the text of a thing. Its debug output does not contain them.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MarkWords {
    /// The bytes of the words when they were marked.
    pub range: Range<usize>,
    /// The words.
    pub quote: String,
    /// What stood before them, at most 32 characters.
    pub before: String,
    /// What stood after them, at most 32 characters.
    pub after: String,
}

impl MarkWords {
    /// The words in these bytes of a text, without spaces at their ends. `None` if there are none.
    /// More than [`MARK_TEXT`] bytes are cut.
    pub fn new(text: &str, range: Range<usize>) -> Option<MarkWords> {
        if range.is_empty() {
            return None;
        }
        let start = text.floor_char_boundary(range.start);
        let end = text.ceil_char_boundary(range.end.min(text.len()));
        let words = text.get(start..end)?;
        let start = start + (words.len() - words.trim_start().len());
        let words = words.trim();
        let words = words[..words.floor_char_boundary(MARK_TEXT)].trim_end();
        if words.is_empty() {
            return None;
        }
        let end = start + words.len();
        let first = text[..start].char_indices().rev().nth(AROUND - 1);
        let last = text[end..].char_indices().nth(AROUND);
        Some(MarkWords {
            range: start..end,
            quote: words.to_owned(),
            before: text[first.map_or(0, |(at, _)| at)..start].to_owned(),
            after: text[end..last.map_or(text.len(), |(at, _)| end + at)].to_owned(),
        })
    }

    /// Where the words are in a text that may have changed: at their old place, or else where the
    /// text around them is most alike, or else the nearest. `None` if they are gone.
    pub fn find(&self, text: &str) -> Option<Range<usize>> {
        if self.quote.is_empty() {
            return None;
        }
        let alike = |start: usize| {
            let before = text[..start].chars().rev();
            let before = before.zip(self.before.chars().rev());
            let after = text[start + self.quote.len()..].chars();
            let after = after.zip(self.after.chars());
            let same = |(a, b): &(char, char)| a == b;
            before.take_while(same).count() + after.take_while(same).count()
        };
        let all = self.before.chars().count() + self.after.chars().count();
        let stays = text.get(self.range.clone()) == Some(&*self.quote);
        if stays && alike(self.range.start) == all {
            return Some(self.range.clone());
        }
        let far = |start: usize| std::cmp::Reverse(start.abs_diff(self.range.start));
        let places = text.match_indices(&*self.quote).map(|(start, _)| start);
        let start = places.max_by_key(|start| (alike(*start), far(*start)))?;
        Some(start..start + self.quote.len())
    }

    fn check(&self) -> Result<(), ModelError> {
        let long = self.quote.len() > MARK_TEXT || self.range.end > isize::MAX as usize;
        if long || self.before.len().max(self.after.len()) > AROUND * 4 {
            return Err(ModelError::LimitExceeded { limit: "mark_text" });
        }
        if self.range.len() != self.quote.len() || self.quote.is_empty() {
            return Err(ModelError::InvalidDomain);
        }
        Ok(())
    }
}

impl fmt::Debug for MarkWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("MarkWords");
        out.field("range", &self.range).finish_non_exhaustive()
    }
}

/// A place of a mark: a thing, and if need be a part of it. Its debug output contains no words.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct MarkSpot {
    /// The thing.
    pub anchor: MarkAnchor,
    /// The parts of it as left, top, width and height in shares of its box, so that they stay right
    /// at every size. None for the whole thing. Words have one for each line, which only count
    /// where the view cannot find the words themselves. At a value of a chart they are measured
    /// from the value in units of both axes, a factor of ten on a logarithmic one.
    pub areas: Vec<[f32; 4]>,
    /// The words of its text that are meant.
    pub words: Option<MarkWords>,
    /// What stood there when it was marked, such as the value of a cell. Empty where `words` say it.
    pub text: String,
}

impl MarkSpot {
    /// The whole of a thing.
    pub fn new(anchor: MarkAnchor) -> MarkSpot {
        MarkSpot {
            anchor,
            areas: Vec::new(),
            words: None,
            text: String::new(),
        }
    }

    /// With a part of it: left, top, width and height in shares of its box.
    #[must_use]
    pub fn area(mut self, area: [f32; 4]) -> MarkSpot {
        self.areas.push(area);
        self
    }

    /// With words of its text.
    #[must_use]
    pub fn words(mut self, words: MarkWords) -> MarkSpot {
        self.words = Some(words);
        self
    }

    /// With what stands there. More than [`MARK_TEXT`] bytes are cut.
    #[must_use]
    pub fn reading(mut self, text: impl Into<String>) -> MarkSpot {
        self.text = text.into();
        let end = self.text.floor_char_boundary(MARK_TEXT);
        self.text.truncate(end);
        self
    }

    /// What it is on, as people read it.
    pub fn about(&self) -> &str {
        self.words.as_ref().map_or(&self.text, |words| &words.quote)
    }

    /// The box around its parts in shares; the whole thing without any.
    pub fn bounds(&self) -> [f32; 4] {
        let Some((first, rest)) = self.areas.split_first() else {
            return [0.0, 0.0, 1.0, 1.0];
        };
        rest.iter().fold(*first, |[x, y, w, h], [a, b, c, d]| {
            let (left, top) = (x.min(*a), y.min(*b));
            [
                left,
                top,
                (x + w).max(a + c) - left,
                (y + h).max(b + d) - top,
            ]
        })
    }

    pub(super) fn check(&self) -> Result<(), ModelError> {
        self.anchor.check()?;
        if self.areas.len() > MARK_SPOTS {
            return Err(ModelError::LimitExceeded {
                limit: "mark_spots",
            });
        }
        let mut sides = self.areas.iter().flatten();
        if let Some(index) = sides.position(|side| !side.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        let beyond = match self.anchor {
            MarkAnchor::Value { .. } | MarkAnchor::Item { .. } => BEYOND_VALUE,
            _ => BEYOND,
        };
        let out = |[x, y, w, h]: &[f32; 4]| {
            *w < 0.0 || *h < 0.0 || [x, y, w, h].iter().any(|side| side.abs() > beyond)
        };
        if self.areas.iter().any(out) {
            return Err(ModelError::InvalidDomain);
        }
        if self.text.len() > MARK_TEXT {
            return Err(ModelError::LimitExceeded { limit: "mark_text" });
        }
        self.words.as_ref().map_or(Ok(()), MarkWords::check)
    }
}

impl fmt::Debug for MarkSpot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MarkSpot")
            .field("anchor", &self.anchor)
            .field("areas", &self.areas.len())
            .field("words", &self.words)
            .finish_non_exhaustive()
    }
}
