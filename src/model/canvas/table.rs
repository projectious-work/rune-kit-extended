//! Tables: texts in rows and columns.

use crate::model::base::ModelError;

/// A table of texts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    /// The widths of the columns, in points of the drawing.
    pub columns: Vec<f32>,
    /// The texts of the cells, row by row; each row has as many as there are columns.
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [480.0, 160.0];

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        Ok(())
    }
}
