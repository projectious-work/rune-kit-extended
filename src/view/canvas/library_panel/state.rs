//! What a host stores of a library of drawings.

use rune::TextEdit;

use crate::model::base::ModelError;
use crate::model::canvas::{Canvas, ITEM_NAME, Library, LibraryItem, read_library};
use crate::view::messages::{CanvasLibraryMessages, fill};

/// The most letters that are searched for.
const LETTERS: usize = 100;
/// How many drawings show at once, until the user asks for more.
const SHOWN: usize = 100;

/// What the panel says about what happened last.
#[derive(Debug)]
pub(super) enum Note {
    /// This drawing was deleted from this place.
    Deleted(usize, LibraryItem),
    /// So many drawings of a file are new.
    Read(usize),
    /// A file is no library.
    Foreign,
    /// Nothing more fits.
    Full,
    /// Only pictures were to be added.
    Pictures,
}

/// The state of a [`LibraryPanel`](super::LibraryPanel) with its library, which the host stores.
#[derive(Debug)]
pub struct LibraryState {
    pub(super) key: String,
    library: Library,
    pub(super) query: TextEdit,
    pub(super) name: TextEdit,
    pub(super) current: Option<usize>,
    edits: bool,
    pub(super) note: Option<Note>,
    /// How many tiles show at most.
    pub(super) count: usize,
    revision: u64,
    /// Changes when a drawing may have another place, so that the pictures are made again.
    pub(super) places: u64,
}

impl Default for LibraryState {
    /// A panel with the drawings that come with this crate, with English names.
    fn default() -> LibraryState {
        LibraryState::new("library", Library::starter())
    }
}

impl LibraryState {
    /// A panel with this library. `key` starts the keys of its elements.
    pub fn new(key: impl Into<String>, library: Library) -> LibraryState {
        LibraryState {
            key: key.into(),
            library,
            query: TextEdit::new(""),
            name: name_edit(""),
            current: None,
            edits: false,
            note: None,
            count: SHOWN,
            revision: 0,
            places: 0,
        }
    }

    #[allow(dead_code, reason = "for the panels of the canvas itself")]
    pub(in crate::view::canvas) fn set_key(&mut self, key: String) {
        self.key = key;
    }

    /// The library.
    pub fn library(&self) -> &Library {
        &self.library
    }

    /// Shows another library.
    pub fn set_library(&mut self, library: Library) {
        self.library = library;
        self.note = None;
        self.moved();
        self.choose(None);
    }

    /// A number that is another one after each change of the library.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Searches in the names.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = TextEdit::new(query.into());
        self.searched();
    }

    /// Whether the drawings are renamed and deleted instead of put on the canvas.
    pub fn edits(&self) -> bool {
        self.edits
    }

    /// Lets the user rename and delete drawings, or put them on the canvas again.
    pub fn set_edits(&mut self, edits: bool) {
        self.edits = edits;
    }

    /// Adds all of a drawing but its pictures, and lets the user name it. Gives whether it was added; if
    /// not, the panel says why.
    pub fn add(&mut self, drawing: &Canvas, name: &str) -> bool {
        let Some(item) = LibraryItem::new(name, drawing) else {
            self.note = Some(Note::Pictures);
            return false;
        };
        if self.library.add(item).is_err() {
            self.note = Some(Note::Full);
            return false;
        }
        self.note = None;
        self.set_query("");
        self.moved();
        self.edits = true;
        self.count = self.count.max(self.library.items.len());
        self.choose(self.library.items.len().checked_sub(1));
        true
    }

    /// Adds the drawings of a library file that are not in this library, and says how many they are.
    ///
    /// # Errors
    ///
    /// Text that is no library, or one that is too large; the panel says so too.
    pub fn read(&mut self, text: &str) -> Result<usize, ModelError> {
        let result = read_library(text).and_then(|library| self.library.merge(library));
        self.note = Some(match &result {
            Ok(count) => Note::Read(*count),
            Err(ModelError::LimitExceeded { .. }) => Note::Full,
            Err(_) => Note::Foreign,
        });
        if result.as_ref().is_ok_and(|count| *count > 0) {
            self.moved();
        }
        result
    }

    /// Adds the drawings of another library. Gives whether one of them is new.
    pub(super) fn merge(&mut self, library: Library) -> bool {
        self.note = None;
        match self.library.merge(library) {
            Ok(count) => {
                self.moved();
                count > 0
            }
            Err(_) => {
                self.note = Some(Note::Full);
                false
            }
        }
    }

    /// Deletes the current drawing, which can be brought back until something else happens.
    pub(super) fn remove(&mut self) -> bool {
        let count = self.library.items.len();
        let Some(at) = self.current.filter(|at| *at < count) else {
            return false;
        };
        let item = self.library.items.remove(at);
        self.note = Some(Note::Deleted(at, item));
        self.moved();
        self.choose(None);
        true
    }

    pub(super) fn bring_back(&mut self) -> bool {
        let Some(Note::Deleted(at, item)) = self.note.take() else {
            return false;
        };
        let at = at.min(self.library.items.len());
        self.library.items.insert(at, item);
        self.moved();
        self.choose(Some(at));
        true
    }

    /// Takes over the name that was typed. Gives whether it is another one.
    pub(super) fn named(&mut self) -> bool {
        let Some(at) = self.current else {
            return false;
        };
        let changed = self.library.rename(at, &self.name.text);
        if changed {
            self.revision += 1;
        }
        changed
    }

    pub(super) fn choose(&mut self, at: Option<usize>) {
        if self.current == at && at.is_some() {
            return;
        }
        self.current = at;
        let item = at.and_then(|at| self.library.items.get(at));
        self.name = name_edit(item.map_or("", |item| &item.name));
    }

    /// Something else is searched for. A pasted book is not.
    pub(super) fn searched(&mut self) {
        if let Some((end, _)) = self.query.text.char_indices().nth(LETTERS) {
            let start = self.query.text[..end].to_owned();
            self.query.replace_text(start);
            self.query.set_selection(end, end);
        }
        self.count = SHOWN;
        self.choose(None);
    }

    pub(super) fn searches(&self) -> bool {
        !self.query.text.trim().is_empty()
    }

    pub(super) fn more(&mut self) {
        self.count += SHOWN;
    }

    fn moved(&mut self) {
        self.revision += 1;
        self.places += 1;
    }

    pub(super) fn part(&self, part: &str) -> String {
        format!("{}/{part}", self.key)
    }

    pub(super) fn tile(&self, at: usize) -> String {
        format!("{}/item/{at}", self.key)
    }

    /// What a drawing is called.
    pub(super) fn called(&self, at: usize, messages: &CanvasLibraryMessages) -> String {
        let name = self.library.items.get(at).map_or("", |item| &item.name);
        called(name, at, messages)
    }

    /// The places of the drawings whose names have every word of the search.
    pub(super) fn shown(&self, messages: &CanvasLibraryMessages) -> Vec<usize> {
        let query = self.query.text.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let all = 0..self.library.items.len();
        all.filter(|at| {
            let name = self.called(*at, messages).to_lowercase();
            words.iter().all(|word| name.contains(word))
        })
        .collect()
    }

    /// What has the focus after a drawing is gone.
    pub(super) fn place(&self, messages: &CanvasLibraryMessages) -> String {
        let none = self.shown(messages).is_empty();
        self.part(if none { "query" } else { "list" })
    }
}

pub(super) fn called(name: &str, at: usize, messages: &CanvasLibraryMessages) -> String {
    if name.is_empty() {
        fill(&messages.unnamed, &[("number", &(at + 1).to_string())])
    } else {
        name.to_owned()
    }
}

fn name_edit(name: &str) -> TextEdit {
    let mut edit = TextEdit::new(name);
    edit.set_max_len(Some(ITEM_NAME));
    edit.set_selection(0, name.len());
    edit
}
