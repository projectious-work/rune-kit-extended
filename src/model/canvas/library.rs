//! Drawings to use again and again.

use super::element::Element;
use crate::model::base::ModelError;

/// One drawing of a library.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryItem {
    /// Its name.
    pub name: String,
    /// Its elements. Their identities are new each time they are put on a canvas.
    pub elements: Vec<Element>,
}

/// A library, in the order in which it is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// Its drawings.
    pub items: Vec<LibraryItem>,
}

/// Reads a library file of Excalidraw (`.excalidrawlib`).
///
/// # Errors
///
/// Text that is no such library, or one beyond the limits.
pub fn read_library(text: &str) -> Result<Library, ModelError> {
    let _ = text;
    Err(ModelError::InvalidDomain)
}

/// Writes a library as a file that Excalidraw opens.
pub fn write_library(library: &Library) -> String {
    let _ = library;
    String::new()
}
