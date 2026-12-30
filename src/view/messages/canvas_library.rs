//! `CanvasLibraryMessages`: the texts of the library of drawings beside a canvas.

use rune_kit::{Kit, KitExt};

use crate::model::canvas::{Library, Starter};

/// The texts of the library of drawings and the names of those that come with this crate, in English by
/// default. The `Kit` carries them, so a host replaces them once with `Kit::with_ext`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasLibraryMessages {
    /// The name of the panel.
    pub title: String,
    /// The label of the search.
    pub search: String,
    /// How many drawings a search finds; knows `{count}`.
    pub found: String,
    /// The button that adds what is chosen on the canvas.
    pub add: String,
    /// Says why it is off.
    pub add_needs: String,
    /// The button that asks for a library file.
    pub open: String,
    /// The button that asks where to save the library.
    pub save: String,
    /// Says why it is off.
    pub save_needs: String,
    /// The switch to rename and delete drawings.
    pub edit: String,
    /// Shown while drawings are edited and none is chosen.
    pub choose: String,
    /// The label of the name of the chosen drawing.
    pub name: String,
    /// The button that deletes the chosen drawing.
    pub delete: String,
    /// The button that brings a deleted drawing back.
    pub undo: String,
    /// Says what was deleted; knows `{name}`.
    pub deleted: String,
    /// Says how many drawings of a file are new; knows `{count}`.
    pub read: String,
    /// Says that a file cannot be read.
    pub foreign: String,
    /// Says that nothing more fits.
    pub full: String,
    /// Says that pictures alone cannot be added.
    pub pictures: String,
    /// The name of a drawing without one; knows `{number}`.
    pub unnamed: String,
    /// The title of an empty library.
    pub empty: String,
    /// What to do about it.
    pub empty_detail: String,
    /// The button that adds the drawings of this crate.
    pub starter: String,
    /// The title of a search without a result.
    pub nothing: String,
    /// The button that ends such a search.
    pub reset: String,
    /// The button that shows more drawings; knows `{count}`.
    pub more: String,
    /// The names of the drawings of [`Starter`], in the order of `Starter::ALL`.
    pub drawings: [String; 18],
}

impl Default for CanvasLibraryMessages {
    fn default() -> CanvasLibraryMessages {
        CanvasLibraryMessages {
            title: "Library".into(),
            search: "Search the library".into(),
            found: "Found: {count}".into(),
            add: "Add selection".into(),
            add_needs: "Select something on the canvas first".into(),
            open: "Open library file".into(),
            save: "Save library file".into(),
            save_needs: "The library is empty".into(),
            edit: "Edit drawings".into(),
            choose: "Choose a drawing to rename or delete it.".into(),
            name: "Name".into(),
            delete: "Delete".into(),
            undo: "Undo".into(),
            deleted: "Deleted: {name}".into(),
            read: "New drawings: {count}".into(),
            foreign: "This file is not a library that can be read.".into(),
            full: "The library is full. Delete drawings to make room.".into(),
            pictures: "A library cannot hold pictures.".into(),
            unnamed: "Drawing {number}".into(),
            empty: "No drawings yet".into(),
            empty_detail: "Select something on the canvas.".into(),
            starter: "Add starter set".into(),
            nothing: "Nothing found".into(),
            reset: "Clear search".into(),
            more: "Show more ({count})".into(),
            drawings: Starter::ALL.map(|drawing| drawing.name().into()),
        }
    }
}

impl CanvasLibraryMessages {
    /// The drawings that come with this crate, with their names in these texts.
    pub fn library(&self) -> Library {
        Library::starter_named(|drawing| {
            let mut all = Starter::ALL.iter().zip(&self.drawings);
            let own = all.find(|(other, _)| **other == drawing);
            own.map_or_else(|| drawing.name().to_owned(), |(_, name)| name.clone())
        })
    }
}

impl KitExt for CanvasLibraryMessages {
    fn derive(_: &Kit) -> CanvasLibraryMessages {
        CanvasLibraryMessages::default()
    }
}
