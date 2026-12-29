//! The notes that users write on the values of a chart (`chart-notes`).

use std::collections::BTreeSet;

use rune::TextEdit;

use super::{ChartState, Current};
use crate::model::base::{Id, ModelError};

/// The most notes of one chart, and the most characters of one.
pub(in crate::view::charts) const NOTES: usize = 200;
pub(in crate::view::charts) const NOTE_CHARS: usize = 500;

/// What someone wrote on a value of a chart (`NOT-010`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChartNote {
    /// Its identity, unique among the notes of its chart.
    pub id: Id,
    /// The series it is about.
    pub series: Id,
    /// The x of the sample it is about; on an axis of categories the position of one.
    pub x: f64,
    /// What it says.
    pub text: String,
}

/// A note that is being written.
#[derive(Clone, Debug)]
pub(in crate::view::charts) struct Draft {
    pub(in crate::view::charts) at: Current,
    pub(in crate::view::charts) edit: TextEdit,
}

#[derive(Clone, Debug, Default)]
pub(in crate::view::charts) struct Notes {
    pub(in crate::view::charts) all: Vec<ChartNote>,
    pub(in crate::view::charts) draft: Option<Draft>,
}

fn check(notes: &[ChartNote]) -> Result<(), ModelError> {
    if notes.len() > NOTES {
        return Err(ModelError::InvalidDomain);
    }
    let mut seen = BTreeSet::new();
    for (index, note) in notes.iter().enumerate() {
        if !seen.insert(&note.id) {
            return Err(ModelError::DuplicateId {
                id: note.id.clone(),
            });
        }
        if !note.x.is_finite() {
            return Err(ModelError::NonFinite { index });
        }
        if note.text.chars().count() > NOTE_CHARS {
            return Err(ModelError::InvalidDomain);
        }
    }
    Ok(())
}

impl ChartState {
    /// The notes, in the order of their numbers.
    pub fn notes(&self) -> &[ChartNote] {
        &self.notes.all
    }

    /// Replaces the notes, such as those that the host has stored. A note on a value that the
    /// chart does not have is kept and stands in the list only.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a repeated identity, [`ModelError::NonFinite`] for an x
    /// that is not finite, and [`ModelError::InvalidDomain`] for more than 200 notes or a note of
    /// more than 500 characters. Then nothing changes.
    pub fn set_notes(&mut self, notes: Vec<ChartNote>) -> Result<(), ModelError> {
        check(&notes)?;
        self.notes.all = notes;
        Ok(())
    }

    /// The place of a note in the data: its series, and the sample at its x.
    pub(in crate::view::charts) fn noted(&self, note: &ChartNote) -> Option<[usize; 2]> {
        let number = self.position(&note.series)?;
        let samples = &self.spec.all_series()[number].samples;
        let index = samples
            .iter()
            .position(|s| s.x == note.x && self.present(*s))?;
        Some([number, index])
    }

    /// The numbers and texts of the notes on a sample.
    pub(in crate::view::charts) fn notes_on<'a>(
        &'a self,
        series: &'a Id,
        x: f64,
    ) -> impl Iterator<Item = (usize, &'a str)> + 'a {
        let on = move |(_, n): &(usize, &ChartNote)| &n.series == series && n.x == x;
        let all = self.notes.all.iter().enumerate().filter(on);
        all.map(|(i, n)| (i + 1, n.text.as_str()))
    }

    /// Whether one more note has room.
    pub(in crate::view::charts) fn takes_note(&self) -> bool {
        self.notes.all.len() < NOTES
    }

    /// Begins a note on the current value, or else on the first one. Whether it did.
    pub(in crate::view::charts) fn begin_note(&mut self) -> bool {
        if !self.takes_note() || (self.current.is_none() && !self.step(super::Step::Next)) {
            return false;
        }
        self.notes.draft = self.current.clone().map(|at| Draft {
            at,
            edit: TextEdit::new(""),
        });
        self.pointer = None;
        self.notes.draft.is_some()
    }

    /// Leaves the note that is being written. Whether there was one.
    pub(in crate::view::charts) fn drop_note(&mut self) -> bool {
        self.notes.draft.take().is_some()
    }

    /// Adds the note that is being written; nothing without a text.
    pub(in crate::view::charts) fn keep_note(&mut self) -> Option<ChartNote> {
        let draft = self.notes.draft.take()?;
        let text: String = draft.edit.text.trim().chars().take(NOTE_CHARS).collect();
        let number = self.position(&draft.at.series)?;
        let sample = *self.spec.all_series()[number].samples.get(draft.at.index)?;
        if text.is_empty() || !self.takes_note() {
            return None;
        }
        // The first name that is free; one more than there are notes always has one.
        let free = (1..=self.notes.all.len() + 1)
            .map(|n| Id::new(format!("note-{n}")))
            .find(|id| self.notes.all.iter().all(|n| &n.id != id))?;
        let note = ChartNote {
            id: free,
            series: draft.at.series,
            x: sample.x,
            text,
        };
        self.notes.all.push(note.clone());
        Some(note)
    }

    /// Takes a note away. Whether there was one of this identity.
    pub fn remove_note(&mut self, id: &Id) -> bool {
        let before = self.notes.all.len();
        self.notes.all.retain(|n| &n.id != id);
        self.notes.all.len() != before
    }
}
