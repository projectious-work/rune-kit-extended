//! Module `model.marks`: marks on anything that a view shows (`marks`).
//!
//! A [`Mark`] is a numbered point, a circle, a line under words, a colored ground or a frame, with
//! comments. Its [`MarkSpot`]s name what it is on in the terms of the view, such as a page, a cell or
//! some words, and not where that was on the screen. So it stays with its thing while the view is
//! scrolled, enlarged, sorted or changed. The host stores marks, such as with [`write_marks`] or
//! each one with [`write_mark`].
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended::model::marks::{
//!     Mark, MarkAnchor, MarkBook, MarkChange, MarkKind, MarkSpot, read_marks, write_marks,
//! };
//!
//! // A frame on the third page of a contract, where someone is to sign.
//! let spot = MarkSpot::new(MarkAnchor::Page(2)).area([0.1, 0.8, 0.4, 0.08]);
//! let frame = Mark::new(Id::new("m1"), MarkKind::Frame, spot).labelled("Signature of the client");
//! let mut book = MarkBook::new();
//! book.apply(&MarkChange::Add(frame))?;
//! assert_eq!(book.marks()[0].number, 1);
//! assert_eq!(read_marks(&write_marks(&book))?, book);
//! # Ok::<(), rune_kit_extended::model::base::ModelError>(())
//! ```

mod book;
mod file;
mod spot;
#[cfg(test)]
mod tests;

use std::fmt;

pub use book::{MarkBook, MarkChange};
pub use file::{MARK_FORMAT, read_mark, read_marks, write_mark, write_marks};
pub use spot::{MarkAnchor, MarkSpot, MarkWords};

use crate::model::base::{Id, ModelError};
use crate::model::time::Instant;

/// The most marks of one view.
pub const MARKS: usize = 5_000;
/// The most places of one mark.
pub const MARK_SPOTS: usize = 200;
/// The most comments of one mark.
pub const MARK_NOTES: usize = 200;
/// The most bytes of a comment, and of the words that a place remembers.
pub const MARK_TEXT: usize = 10_000;
/// The most bytes of a name, a label, a key or an identity.
pub const MARK_NAME: usize = 1_000;
/// The number of colors that a mark can have; the theme says which they are.
pub const MARK_TINTS: u8 = 6;

/// How a mark looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MarkKind {
    /// A round sign with the number of the mark.
    Pin,
    /// A line around it.
    Circle,
    /// A line under it.
    Underline,
    /// A colored ground.
    Highlight,
    /// A box with a label, such as for a signature.
    Frame,
}

impl MarkKind {
    /// All of them, in the order of the tools.
    pub const ALL: [MarkKind; 5] = [
        MarkKind::Pin,
        MarkKind::Circle,
        MarkKind::Underline,
        MarkKind::Highlight,
        MarkKind::Frame,
    ];

    /// The name in a file.
    pub fn name(self) -> &'static str {
        match self {
            MarkKind::Pin => "pin",
            MarkKind::Circle => "circle",
            MarkKind::Underline => "underline",
            MarkKind::Highlight => "highlight",
            MarkKind::Frame => "frame",
        }
    }

    /// The kind with this name in a file.
    pub fn named(name: &str) -> Option<MarkKind> {
        MarkKind::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// A comment on a mark. Its debug output does not contain the name and the words.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MarkNote {
    /// The identity, unique in its mark.
    pub id: Id,
    /// Who wrote it, by the identity that the host gives them.
    pub by: Id,
    /// Their name when they wrote it.
    pub name: String,
    /// When, if the host said the time.
    pub when: Option<Instant>,
    /// The words, without any markup.
    pub text: String,
    /// Whether the words were changed later.
    pub edited: bool,
}

impl MarkNote {
    /// A comment.
    pub fn new(id: Id, by: Id, name: impl Into<String>, text: impl Into<String>) -> MarkNote {
        MarkNote {
            id,
            by,
            name: name.into(),
            when: None,
            text: text.into(),
            edited: false,
        }
    }

    /// With the time at which it was written.
    #[must_use]
    pub fn at(mut self, when: Instant) -> MarkNote {
        self.when = Some(when);
        self
    }

    fn check(&self) -> Result<(), ModelError> {
        let names = [self.id.as_str(), self.by.as_str(), &self.name];
        short(&names)?;
        if self.text.len() > MARK_TEXT {
            return Err(ModelError::LimitExceeded { limit: "mark_text" });
        }
        Ok(())
    }
}

impl fmt::Debug for MarkNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("MarkNote");
        out.field("id", &self.id).finish_non_exhaustive()
    }
}

/// A mark with its comments. Its debug output contains no words and no names.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct Mark {
    /// The identity, unique in its [`MarkBook`].
    pub id: Id,
    /// The number that people call it by, from 1. With 0 the book gives the next one.
    pub number: u32,
    /// How it looks.
    pub kind: MarkKind,
    /// What it is on, at least one place. Words over two paragraphs have two.
    pub spots: Vec<MarkSpot>,
    /// What a frame is for; empty without one.
    pub label: String,
    /// The color, below [`MARK_TINTS`].
    pub tint: u8,
    /// Who made it, by the identity that the host gives them.
    pub by: Id,
    /// When, if the host said the time.
    pub when: Option<Instant>,
    /// Whether it is done.
    pub resolved: bool,
    /// The comments from the first to the last; none for a mark that says enough.
    pub notes: Vec<MarkNote>,
}

impl Mark {
    /// A mark on one place, without a comment.
    pub fn new(id: Id, kind: MarkKind, spot: MarkSpot) -> Mark {
        Mark {
            id,
            number: 0,
            kind,
            spots: vec![spot],
            label: String::new(),
            tint: 0,
            by: Id::new(""),
            when: None,
            resolved: false,
            notes: Vec::new(),
        }
    }

    /// With a further place, such as the next paragraph of the same words.
    #[must_use]
    pub fn also(mut self, spot: MarkSpot) -> Mark {
        self.spots.push(spot);
        self
    }

    /// With what it is for.
    #[must_use]
    pub fn labelled(mut self, label: impl Into<String>) -> Mark {
        self.label = label.into();
        self
    }

    /// With another color, below [`MARK_TINTS`].
    #[must_use]
    pub fn tinted(mut self, tint: u8) -> Mark {
        self.tint = tint;
        self
    }

    /// With who made it and when.
    #[must_use]
    pub fn made(mut self, by: Id, when: Option<Instant>) -> Mark {
        (self.by, self.when) = (by, when);
        self
    }

    /// With a comment after those that it has.
    #[must_use]
    pub fn noted(mut self, note: MarkNote) -> Mark {
        self.notes.push(note);
        self
    }

    /// What it is on, as people read it: the label, or else the words of its places.
    pub fn about(&self) -> String {
        if !self.label.is_empty() {
            return self.label.clone();
        }
        let words = self.spots.iter().map(MarkSpot::about);
        words
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Checks what a stranger could have written.
    fn check(&self) -> Result<(), ModelError> {
        short(&[self.id.as_str(), self.by.as_str(), &self.label])?;
        if self.spots.is_empty() || self.tint >= MARK_TINTS {
            return Err(ModelError::InvalidDomain);
        }
        check_spots(&self.spots)?;
        if self.notes.len() > MARK_NOTES {
            return Err(ModelError::LimitExceeded {
                limit: "mark_notes",
            });
        }
        for (at, note) in self.notes.iter().enumerate() {
            note.check()?;
            if self.notes[..at].iter().any(|other| other.id == note.id) {
                return Err(ModelError::DuplicateId {
                    id: note.id.clone(),
                });
            }
        }
        Ok(())
    }
}

impl fmt::Debug for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mark")
            .field("id", &self.id)
            .field("number", &self.number)
            .field("kind", &self.kind)
            .field("spots", &self.spots)
            .field("notes", &self.notes.len())
            .finish_non_exhaustive()
    }
}

fn check_spots(spots: &[MarkSpot]) -> Result<(), ModelError> {
    if spots.is_empty() {
        return Err(ModelError::InvalidDomain);
    }
    if spots.len() > MARK_SPOTS {
        return Err(ModelError::LimitExceeded {
            limit: "mark_spots",
        });
    }
    spots.iter().try_for_each(MarkSpot::check)
}

fn short(names: &[&str]) -> Result<(), ModelError> {
    if names.iter().any(|name| name.len() > MARK_NAME) {
        return Err(ModelError::LimitExceeded { limit: "mark_name" });
    }
    Ok(())
}
