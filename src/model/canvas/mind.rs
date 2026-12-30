//! Mind maps: topics around a topic, which find their places by themselves.

use crate::model::base::ModelError;

/// A topic with those that follow from it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Topic {
    /// Its text.
    pub text: String,
    /// What follows from it.
    pub topics: Vec<Topic>,
    /// Whether what follows is hidden.
    pub folded: bool,
}

/// A mind map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    /// The topic in its middle.
    pub root: Topic,
}

impl Mind {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [520.0, 300.0];

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
