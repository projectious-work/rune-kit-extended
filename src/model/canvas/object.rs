//! Objects with a content of their own: notes, cards, tables, records, mind maps, and places for views
//! of the host.

use super::{Card, Mind, Note, Records, Table};
use crate::model::base::ModelError;

/// The most bytes of the data of a [`Slot`].
const DATA: usize = 1_000_000;

/// A place on the canvas that the host fills with a view of its own, such as a chart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    /// What the host calls this kind of view.
    pub kind: String,
    /// What the host needs to build it, in a form that the host chooses, such as JSON.
    pub data: String,
    /// What the view shows, for those who do not see it.
    pub name: String,
}

/// An object with a content of its own.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Object {
    /// A sticky note.
    Note(Note),
    /// A card for something to do.
    Card(Card),
    /// A table of texts.
    Table(Table),
    /// Records as a table, as columns of cards or as a time line.
    Records(Records),
    /// A mind map.
    Mind(Mind),
    /// A view of the host.
    Slot(Slot),
}

impl Object {
    /// The size that a new one has, in points of the drawing.
    pub fn usual_size(&self) -> [f32; 2] {
        match self {
            Object::Note(_) => Note::USUAL,
            Object::Card(_) => Card::USUAL,
            Object::Table(table) => table.extent(),
            Object::Records(_) => Records::USUAL,
            Object::Mind(_) => Mind::USUAL,
            Object::Slot(_) => [480.0, 320.0],
        }
    }

    pub(super) fn check(&self) -> Result<(), ModelError> {
        match self {
            Object::Note(note) => note.check(),
            Object::Card(card) => card.check(),
            Object::Table(table) => table.check(),
            Object::Records(records) => records.check(),
            Object::Mind(mind) => mind.check(),
            Object::Slot(slot) if slot.kind.len() + slot.data.len() + slot.name.len() > DATA => {
                Err(ModelError::LimitExceeded {
                    limit: "canvas_slot",
                })
            }
            Object::Slot(_) => Ok(()),
        }
    }
}
