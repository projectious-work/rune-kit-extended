//! Drawings from and to the open file format of Excalidraw (`.excalidraw`).

use super::drawing::Canvas;
use crate::model::base::ModelError;

/// Something that a file has and a canvas cannot hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    /// What it is, as the file names it, such as `embeddable`.
    pub what: String,
    /// How often it occurs.
    pub count: usize,
}

/// A drawing that was read, and what is missing in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opened {
    /// The drawing.
    pub canvas: Canvas,
    /// What was left out.
    pub losses: Vec<Loss>,
}

/// Reads a drawing: a file, or what Excalidraw puts on the clipboard.
///
/// # Errors
///
/// Text that is no such drawing, or one beyond the limits of a canvas.
pub fn read_excalidraw(text: &str) -> Result<Opened, ModelError> {
    let _ = text;
    Err(ModelError::InvalidDomain)
}

/// Writes a drawing as a file that Excalidraw opens.
pub fn write_excalidraw(canvas: &Canvas) -> String {
    let _ = canvas;
    String::new()
}
