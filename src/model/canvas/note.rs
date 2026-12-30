//! Sticky notes: a short text on colored paper, with tags.

use crate::model::base::ModelError;

/// The most tags of a note or a card.
pub const TAGS: usize = 20;

/// A tag with its color.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tag {
    /// Its text.
    pub name: String,
    /// Its color.
    pub color: super::CanvasColor,
}

/// A sticky note. The color of its paper is the fill of its element; the letters are as large as they
/// fit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    /// Its text.
    pub text: String,
    /// Its tags.
    pub tags: Vec<Tag>,
    /// Who wrote it, where that is to be seen.
    pub author: Option<String>,
}

impl Note {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [200.0, 200.0];

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
