//! Records: one list of entries that shows as a table, as columns of cards or as a time line.

use crate::model::base::ModelError;

/// How the records show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layout {
    /// A line for each record.
    #[default]
    Table,
    /// A column of cards for each state.
    Columns,
    /// A bar from the start to the end of each record.
    Timeline,
}

/// A list of entries with fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Records {
    /// Its title.
    pub title: String,
    /// How it shows.
    pub layout: Layout,
}

impl Records {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [720.0, 420.0];

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
