//! Drawings to use again and again.

mod starter;
#[cfg(test)]
mod tests;

pub use starter::Starter;

use serde_json::{Value, json};

use super::drawing::Canvas;
use super::element::{Element, Form};
use super::exchange;
use crate::model::base::ModelError;

/// The most drawings of a library.
const ITEMS: usize = 1_000;
/// The most elements of all of them together.
const ELEMENTS: usize = 20_000;
/// The most letters of a name.
pub const ITEM_NAME: usize = 100;

/// One drawing of a library.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryItem {
    /// Its name.
    pub name: String,
    /// Its elements. Their identities are new each time they are put on a canvas.
    pub elements: Vec<Element>,
}

impl LibraryItem {
    /// A drawing with all elements of a canvas but its pictures, which a library does not hold. None
    /// where nothing is left.
    pub fn new(name: impl Into<String>, canvas: &Canvas) -> Option<LibraryItem> {
        let elements = canvas.elements();
        let elements = elements.filter(|e| !matches!(e.form, Form::Image(_)));
        let elements: Vec<Element> = elements.cloned().collect();
        (!elements.is_empty()).then(|| LibraryItem {
            name: short(&name.into()),
            elements,
        })
    }

    /// The drawing as a canvas, to put it on another one.
    ///
    /// # Errors
    ///
    /// Elements that a canvas refuses, such as two with the same identity.
    pub fn canvas(&self) -> Result<Canvas, ModelError> {
        let mut canvas = Canvas::new();
        canvas.add_all(self.elements.iter().cloned())?;
        Ok(canvas)
    }
}

/// A name in one line and not too long.
fn short(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    words.join(" ").chars().take(ITEM_NAME).collect()
}

/// A library, in the order in which it is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// Its drawings.
    pub items: Vec<LibraryItem>,
}

impl Library {
    /// The drawings that come with this crate, with English names.
    pub fn starter() -> Library {
        Library::starter_named(|drawing| drawing.name().to_owned())
    }

    /// The drawings that come with this crate, with names of the host, such as in another language.
    pub fn starter_named(name: impl Fn(Starter) -> String) -> Library {
        let item = |drawing: Starter| LibraryItem {
            name: name(drawing),
            elements: drawing.elements(),
        };
        Library {
            items: Starter::ALL.into_iter().map(item).collect(),
        }
    }

    /// Adds a drawing after the others.
    ///
    /// # Errors
    ///
    /// More than 1,000 drawings, or more than 20,000 elements together.
    pub fn add(&mut self, item: LibraryItem) -> Result<(), ModelError> {
        self.items.push(item);
        if let Err(error) = self.check() {
            self.items.pop();
            return Err(error);
        }
        Ok(())
    }

    /// Adds those drawings of another library that are not in this one, and gives how many they are.
    ///
    /// # Errors
    ///
    /// As [`Library::add`]; then none is added.
    pub fn merge(&mut self, other: Library) -> Result<usize, ModelError> {
        let own = self.items.len();
        for item in other.items {
            let same = |old: &LibraryItem| old.elements == item.elements;
            if !self.items.iter().any(same) {
                self.items.push(item);
            }
        }
        if let Err(error) = self.check() {
            self.items.truncate(own);
            return Err(error);
        }
        Ok(self.items.len() - own)
    }

    /// Gives a drawing another name. Gives whether it changed.
    pub fn rename(&mut self, at: usize, name: &str) -> bool {
        let name = short(name);
        match self.items.get_mut(at) {
            Some(item) if item.name != name => {
                item.name = name;
                true
            }
            _ => false,
        }
    }

    fn check(&self) -> Result<(), ModelError> {
        let elements: usize = self.items.iter().map(|item| item.elements.len()).sum();
        if self.items.len() > ITEMS || elements > ELEMENTS {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_library",
            });
        }
        Ok(())
    }
}

/// Reads a library file of Excalidraw (`.excalidrawlib`), also one of its first version, in which the
/// drawings have no names. Pictures are left out, as such a file does not hold them.
///
/// # Errors
///
/// `invalid_domain` for text that is no such library, and `limit_exceeded` or `non_finite` for one
/// beyond the limits.
pub fn read_library(text: &str) -> Result<Library, ModelError> {
    let root = exchange::library_of(text)?;
    if root.get("type").and_then(Value::as_str) != Some("excalidrawlib") {
        return Err(ModelError::InvalidDomain);
    }
    let items = root.get("libraryItems").or_else(|| root.get("library"));
    let items = items.and_then(Value::as_array);
    let mut library = Library::default();
    for item in items.ok_or(ModelError::InvalidDomain)? {
        let (name, elements) = match item {
            Value::Array(elements) => (None, Some(elements)),
            item => (
                item.get("name").and_then(Value::as_str),
                item.get("elements").and_then(Value::as_array),
            ),
        };
        let mut elements = exchange::elements_of(elements.ok_or(ModelError::InvalidDomain)?)?;
        elements.retain(|element| !matches!(element.form, Form::Image(_)));
        if elements.is_empty() {
            continue;
        }
        library.items.push(LibraryItem {
            name: short(name.unwrap_or_default()),
            elements,
        });
        // Not only at the end, so that a large file ends early.
        library.check()?;
    }
    Ok(library)
}

/// Writes a library as a file that Excalidraw opens.
pub fn write_library(library: &Library) -> String {
    let item = |(at, item): (usize, &LibraryItem)| {
        json!({
            "id": format!("drawing-{}", at + 1),
            "status": "unpublished",
            // The library has no clock.
            "created": 1,
            "name": item.name,
            "elements": exchange::values_of(&item.elements),
        })
    };
    let items: Vec<Value> = library.items.iter().enumerate().map(item).collect();
    json!({
        "type": "excalidrawlib",
        "version": 2,
        "source": exchange::source(),
        "libraryItems": items,
    })
    .to_string()
}
