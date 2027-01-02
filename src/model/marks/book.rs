//! The marks of one view and what happens to them.

use std::collections::HashSet;
use std::fmt;

use super::file::{is_too_large, size};
use super::{MARKS, Mark, MarkNote, MarkSpot, check_spots};
use crate::model::base::{Id, ModelError};

/// What someone does with the marks. The host checks whether they may, and stores it. Its debug
/// output contains no words.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum MarkChange {
    /// Makes a mark.
    Add(Mark),
    /// Puts a mark on something else.
    Place {
        /// Which mark.
        mark: Id,
        /// The new places.
        spots: Vec<MarkSpot>,
    },
    /// Gives a mark another label or color.
    Style {
        /// Which mark.
        mark: Id,
        /// What it is for.
        label: String,
        /// The color.
        tint: u8,
    },
    /// Writes a comment.
    Note {
        /// Which mark.
        mark: Id,
        /// The comment.
        note: MarkNote,
    },
    /// Changes the words of a comment.
    Rewrite {
        /// Which mark.
        mark: Id,
        /// Which comment.
        note: Id,
        /// The new words.
        text: String,
    },
    /// Takes a comment away. The mark stays.
    Erase {
        /// Which mark.
        mark: Id,
        /// Which comment.
        note: Id,
    },
    /// Says that a mark is done, or that it goes on.
    Resolve {
        /// Which mark.
        mark: Id,
        /// Whether it is done.
        resolved: bool,
    },
    /// Takes a mark away with its comments.
    Remove(Id),
}

impl MarkChange {
    /// The mark that it is about.
    pub fn mark(&self) -> &Id {
        match self {
            MarkChange::Add(mark) => &mark.id,
            MarkChange::Remove(mark)
            | MarkChange::Place { mark, .. }
            | MarkChange::Style { mark, .. }
            | MarkChange::Note { mark, .. }
            | MarkChange::Rewrite { mark, .. }
            | MarkChange::Erase { mark, .. }
            | MarkChange::Resolve { mark, .. } => mark,
        }
    }
}

impl fmt::Debug for MarkChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            MarkChange::Add(_) => "Add",
            MarkChange::Place { .. } => "Place",
            MarkChange::Style { .. } => "Style",
            MarkChange::Note { .. } => "Note",
            MarkChange::Rewrite { .. } => "Rewrite",
            MarkChange::Erase { .. } => "Erase",
            MarkChange::Resolve { .. } => "Resolve",
            MarkChange::Remove(_) => "Remove",
        };
        f.debug_tuple(name).field(self.mark()).finish()
    }
}

/// The size of a book after one of its marks gave way to another one.
fn resized(
    all: [usize; 2],
    old: Option<&Mark>,
    new: Option<&Mark>,
) -> Result<[usize; 2], ModelError> {
    let (old, new) = (old.map_or([0; 2], size), new.map_or([0; 2], size));
    let all = [0, 1].map(|at| (all[at] + new[at]).saturating_sub(old[at]));
    if new != [0; 2] && is_too_large(all) {
        return Err(ModelError::LimitExceeded { limit: "mark_file" });
    }
    Ok(all)
}

/// The marks of one view, such as of one file, in the order in which they were made.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkBook {
    marks: Vec<Mark>,
    /// How much of a file they take, so that a file of them can always be read again.
    size: [usize; 2],
}

impl MarkBook {
    /// No marks.
    pub fn new() -> MarkBook {
        MarkBook::default()
    }

    /// These marks, such as from the store of the host. A mark without a number, or with one that an
    /// earlier mark has, gets the next free one.
    ///
    /// # Errors
    ///
    /// `duplicate_id`, `limit_exceeded`, `non_finite` and `invalid_domain` for marks that cannot be.
    pub fn of(marks: Vec<Mark>) -> Result<MarkBook, ModelError> {
        if marks.len() > MARKS {
            return Err(ModelError::LimitExceeded { limit: "marks" });
        }
        let mut ids = HashSet::new();
        for mark in &marks {
            mark.check()?;
            if !ids.insert(&mark.id) {
                return Err(ModelError::DuplicateId {
                    id: mark.id.clone(),
                });
            }
        }
        let mut book = MarkBook {
            marks,
            size: [0; 2],
        };
        let mut next = book.next_number();
        let mut used = HashSet::new();
        for mark in &mut book.marks {
            if mark.number == 0 || !used.insert(mark.number) {
                mark.number = next;
                used.insert(next);
                next = next.saturating_add(1);
            }
        }
        for mark in &book.marks {
            book.size = resized(book.size, None, Some(mark))?;
        }
        Ok(book)
    }

    /// The marks.
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// A mark by its identity.
    pub fn get(&self, id: &Id) -> Option<&Mark> {
        self.marks.iter().find(|mark| mark.id == *id)
    }

    /// The number that the next mark gets.
    pub fn next_number(&self) -> u32 {
        let most = self.marks.iter().map(|mark| mark.number).max();
        most.unwrap_or(0).saturating_add(1)
    }

    /// Does what someone did.
    ///
    /// # Errors
    ///
    /// `unknown_id` for a mark or comment that is not there, and the errors of [`MarkBook::of`].
    /// Then nothing changes.
    pub fn apply(&mut self, change: &MarkChange) -> Result<(), ModelError> {
        let at = self.marks.iter().position(|m| m.id == *change.mark());
        let mut mark = match (change, at) {
            (MarkChange::Add(mark), None) => {
                if self.marks.len() >= MARKS {
                    return Err(ModelError::LimitExceeded { limit: "marks" });
                }
                mark.check()?;
                let mut mark = mark.clone();
                let taken = self.marks.iter().any(|m| m.number == mark.number);
                if mark.number == 0 || taken {
                    mark.number = self.next_number();
                }
                self.size = resized(self.size, None, Some(&mark))?;
                self.marks.push(mark);
                return Ok(());
            }
            (MarkChange::Add(mark), Some(_)) => {
                return Err(ModelError::DuplicateId {
                    id: mark.id.clone(),
                });
            }
            (MarkChange::Remove(_), Some(at)) => {
                self.size = resized(self.size, Some(&self.marks[at]), None)?;
                self.marks.remove(at);
                return Ok(());
            }
            (change, None) => {
                return Err(ModelError::UnknownId {
                    id: change.mark().clone(),
                });
            }
            (_, Some(at)) => self.marks[at].clone(),
        };
        let own = |mark: &Mark, note: &Id| {
            let at = mark.notes.iter().position(|n| n.id == *note);
            at.ok_or_else(|| ModelError::UnknownId { id: note.clone() })
        };
        match change {
            MarkChange::Add(_) | MarkChange::Remove(_) => {}
            MarkChange::Place { spots, .. } => {
                check_spots(spots)?;
                mark.spots.clone_from(spots);
            }
            MarkChange::Style { label, tint, .. } => {
                mark.label.clone_from(label);
                mark.tint = *tint;
            }
            MarkChange::Note { note, .. } => mark.notes.push(note.clone()),
            MarkChange::Rewrite { note, text, .. } => {
                let at = own(&mark, note)?;
                mark.notes[at].text.clone_from(text);
                mark.notes[at].edited = true;
            }
            MarkChange::Erase { note, .. } => {
                let at = own(&mark, note)?;
                mark.notes.remove(at);
            }
            MarkChange::Resolve { resolved, .. } => mark.resolved = *resolved,
        }
        mark.check()?;
        if let Some(at) = at {
            self.size = resized(self.size, Some(&self.marks[at]), Some(&mark))?;
            self.marks[at] = mark;
        }
        Ok(())
    }
}
