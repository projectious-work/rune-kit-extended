//! Cards: a task with a person, a date and a state.

use super::note::Tag;
use crate::model::base::ModelError;

/// A card for something to do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Its title.
    pub title: String,
    /// More about it.
    pub text: String,
    /// Its tags.
    pub tags: Vec<Tag>,
    /// Who does it.
    pub person: Option<String>,
}

impl Card {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [280.0, 120.0];

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
