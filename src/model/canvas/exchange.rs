//! Drawings from and to the open file format of Excalidraw (`.excalidraw`).
//!
//! What a canvas has and the format has not, such as another shape or a table, is written so that
//! Excalidraw shows something like it, with the exact values beside it in `customData`, which
//! Excalidraw keeps and [`read_excalidraw`] finds again.

mod base64;
mod colors;
mod lines;
mod objects;
mod read;
mod records;
mod tables;
#[cfg(test)]
mod tests;
mod write;

use std::collections::BTreeMap;

use serde_json::Value;

use super::drawing::{Canvas, CanvasImage, IMAGES};
use super::element::{CanvasColor, Element};
use crate::model::base::{Id, ModelError};

/// The most bytes of a text that is read: pictures as base64, and as much room for the rest.
const BYTES: usize = IMAGES / 3 * 4 + 64_000_000;
/// The most values in a text that is read, so that a small text cannot take much memory.
const VALUES: usize = 4_000_000;
/// The most kinds of losses that are told apart.
const KINDS: usize = 100;
/// The name under which the exact values stand.
const OWN: &str = "runeKitExtended";
/// What wrote a file.
const SOURCE: &str = "https://github.com/projectious-work/rune-kit-extended";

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
    /// What was left out or simplified, by name.
    pub losses: Vec<Loss>,
}

/// Counts what is left out.
#[derive(Default)]
struct Losses(BTreeMap<String, usize>);

impl Losses {
    fn add(&mut self, what: &str) {
        // A name that is none does not get into a message.
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_');
        let known = !what.is_empty() && what.len() <= 40 && what.chars().all(plain);
        let what = if known { what } else { "?" };
        if self.0.len() < KINDS || self.0.contains_key(what) {
            *self.0.entry(what.to_owned()).or_default() += 1;
        }
    }

    fn list(self) -> Vec<Loss> {
        let all = self.0.into_iter();
        all.map(|(what, count)| Loss { what, count }).collect()
    }
}

/// Reads a JSON text of others within the limits. An error never repeats a part of it.
pub(super) fn parse(text: &str) -> Result<Value, ModelError> {
    if text.len() > BYTES {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_file",
        });
    }
    // Ordinary words on the clipboard are no drawing.
    if !text.trim_start().starts_with('{') {
        return Err(ModelError::InvalidDomain);
    }
    let (mut quoted, mut escaped, mut values) = (false, false, 0_usize);
    for byte in text.bytes() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b',' | b':' | b'[' | b'{' if !quoted => values += 1,
            _ => {}
        }
    }
    if values > VALUES {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_file",
        });
    }
    serde_json::from_str(text).map_err(|_| ModelError::InvalidDomain)
}

/// Reads a drawing: a file, or what Excalidraw puts on the clipboard.
///
/// Elements that a canvas does not know are left out, or stand as a rectangle where others may hold on
/// to them; [`Opened::losses`] names both. Colors of the palette of Excalidraw become those of the
/// theme.
///
/// # Errors
///
/// `invalid_domain` for text that is no such drawing, and `limit_exceeded` or `non_finite` for one
/// beyond the limits of a canvas.
pub fn read_excalidraw(text: &str) -> Result<Opened, ModelError> {
    let root = parse(text)?;
    read::drawing(&root)
}

/// Writes a drawing as a file that Excalidraw opens. [`read_excalidraw`] gives the same drawing again.
pub fn write_excalidraw(canvas: &Canvas) -> String {
    write::drawing(canvas).to_string()
}

/// Writes a drawing as Excalidraw puts it on the clipboard, without a ground.
pub fn write_clipboard(canvas: &Canvas) -> String {
    write::clipboard(canvas)
}

/// Reads elements that stand without pictures, as in a library.
pub(super) fn elements_of(values: &[Value]) -> Result<Vec<Element>, ModelError> {
    let mut losses = Losses::default();
    let elements = read::elements(values, &mut losses)?;
    for element in &elements {
        element.check()?;
    }
    Ok(elements)
}

/// The elements as a file has them.
pub(super) fn values_of(elements: &[Element]) -> Vec<Value> {
    write::elements(elements.iter())
}

/// A drawing as the value of a file.
pub(super) fn drawing_value(canvas: &Canvas) -> Value {
    write::drawing(canvas)
}

/// The drawing in the value of a file.
pub(super) fn drawing_of(value: &Value) -> Result<Opened, ModelError> {
    read::drawing(value)
}

/// A picture as an entry of a file.
pub(super) fn file_value(id: &Id, image: &CanvasImage) -> Value {
    write::file(id, image)
}

/// The picture of such an entry.
pub(super) fn file_of(value: &Value) -> Result<(Id, CanvasImage), ModelError> {
    read::file(value)
}

/// A color as own data have it: a name of the theme or numbers.
pub(super) fn color_text(color: CanvasColor) -> String {
    colors::own(color)
}

/// The color of such a text.
pub(super) fn color_of(text: &str) -> Option<CanvasColor> {
    colors::from_own(text)
}

/// Reads the file of a library, which has the limits of a drawing.
pub(super) fn library_of(text: &str) -> Result<Value, ModelError> {
    parse(text)
}

/// What wrote a file.
pub(super) fn source() -> &'static str {
    SOURCE
}
