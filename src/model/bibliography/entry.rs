//! The works and what is known about them.

use std::collections::HashMap;

use super::date::EntryDate;
use super::latex::{is_verbatim, plain, verbatim};
use super::names::{Person, people};
use crate::model::base::{Id, ModelError};

/// What a work is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EntryKind {
    /// An article in a journal.
    Article,
    /// A whole book.
    Book,
    /// A part of a book with a title of its own.
    Chapter,
    /// A paper in the proceedings of a conference.
    Paper,
    /// A book that somebody edited, or proceedings.
    Collection,
    /// A thesis; the field `type` says which.
    Thesis,
    /// A report or manual of an institution.
    Report,
    /// A page on the web.
    Online,
    /// Data.
    Dataset,
    /// A program.
    Software,
    /// Anything else.
    Other,
}

impl EntryKind {
    /// The kind of a type in the notation of BibTeX or BibLaTeX; an unknown one is `Other`.
    pub fn read(name: &str) -> EntryKind {
        match name.to_ascii_lowercase().as_str() {
            "article" | "periodical" | "suppperiodical" => EntryKind::Article,
            "book" | "mvbook" | "booklet" => EntryKind::Book,
            "inbook" | "bookinbook" | "suppbook" | "incollection" | "suppcollection"
            | "inreference" => EntryKind::Chapter,
            "inproceedings" | "conference" => EntryKind::Paper,
            "collection" | "mvcollection" | "proceedings" | "mvproceedings" | "reference"
            | "mvreference" => EntryKind::Collection,
            "thesis" | "phdthesis" | "mastersthesis" => EntryKind::Thesis,
            "report" | "techreport" | "manual" => EntryKind::Report,
            "online" | "electronic" | "www" => EntryKind::Online,
            "dataset" => EntryKind::Dataset,
            "software" => EntryKind::Software,
            _ => EntryKind::Other,
        }
    }

    /// The type in the notation of BibLaTeX.
    pub fn name(self) -> &'static str {
        match self {
            EntryKind::Article => "article",
            EntryKind::Book => "book",
            EntryKind::Chapter => "incollection",
            EntryKind::Paper => "inproceedings",
            EntryKind::Collection => "collection",
            EntryKind::Thesis => "thesis",
            EntryKind::Report => "report",
            EntryKind::Online => "online",
            EntryKind::Dataset => "dataset",
            EntryKind::Software => "software",
            EntryKind::Other => "misc",
        }
    }
}

/// The name that BibLaTeX gives to a field of BibTeX.
fn canonical(name: &str) -> &str {
    match name {
        "journal" => "journaltitle",
        "address" => "location",
        "school" => "institution",
        "archiveprefix" => "eprinttype",
        "primaryclass" => "eprintclass",
        name => name,
    }
}

/// A field that is no name and no date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Field {
    pub(super) name: String,
    /// As people read it.
    pub(super) text: String,
    /// As the file had it.
    pub(super) source: Option<String>,
}

/// A work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    key: String,
    kind: EntryKind,
    /// The type as the file had it.
    pub(super) type_name: String,
    pub(super) authors: Vec<Person>,
    pub(super) editors: Vec<Person>,
    /// Whether the authors and the editors end with `and others`.
    pub(super) others: [bool; 2],
    pub(super) date: EntryDate,
    pub(super) fields: Vec<Field>,
}

/// The most people of an entry that are kept; the others are `and others`.
const PEOPLE: usize = 5_000;

impl Entry {
    /// A work without anything known about it. Citations name it by `key`.
    pub fn new(key: impl Into<String>, kind: EntryKind) -> Entry {
        Entry {
            key: key.into(),
            kind,
            type_name: kind.name().into(),
            authors: Vec::new(),
            editors: Vec::new(),
            others: [false; 2],
            date: EntryDate::default(),
            fields: Vec::new(),
        }
    }

    /// Adds an author.
    #[must_use]
    pub fn author(mut self, person: Person) -> Entry {
        self.authors.push(person);
        self
    }

    /// Adds an editor.
    #[must_use]
    pub fn editor(mut self, person: Person) -> Entry {
        self.editors.push(person);
        self
    }

    /// When the work came out, as [`EntryDate::read`] takes it.
    #[must_use]
    pub fn date(mut self, date: &str) -> Entry {
        self.date = EntryDate::read(date);
        self
    }

    /// Adds a field in plain text, such as `title`, `journal`, `volume`, `pages`, `publisher`, `doi`
    /// or `url`. The names are those of BibTeX or BibLaTeX.
    #[must_use]
    pub fn with(mut self, name: &str, text: impl Into<String>) -> Entry {
        let name = name.to_ascii_lowercase();
        self.fields.push(Field {
            name: canonical(&name).into(),
            text: text.into(),
            source: None,
        });
        self
    }

    /// The name in citations.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// What the work is.
    pub fn kind(&self) -> EntryKind {
        self.kind
    }

    /// Who wrote it.
    pub fn authors(&self) -> &[Person] {
        &self.authors
    }

    /// Who edited it.
    pub fn editors(&self) -> &[Person] {
        &self.editors
    }

    /// When it came out.
    pub fn issued(&self) -> &EntryDate {
        &self.date
    }

    /// The plain text of a field of the entry itself; [`Bibliography::field`] also looks into the work
    /// that contains it.
    pub fn field(&self, name: &str) -> Option<&str> {
        let name = canonical(name);
        let found = self.fields.iter().find(|field| field.name == name);
        found.map(|f| f.text.as_str()).filter(|t| !t.is_empty())
    }

    /// Takes a field of a file. The first one of a name counts.
    pub(super) fn take(&mut self, name: &str, source: String, month: &mut Option<u8>) -> bool {
        let name = canonical(name);
        if self.fields.iter().any(|field| field.name == name) {
            return false;
        }
        match name {
            "author" => (self.authors, self.others[0]) = people(&source, PEOPLE),
            "editor" => (self.editors, self.others[1]) = people(&source, PEOPLE),
            "date" => self.date = EntryDate::read(&plain(&source)),
            "year" if self.date.is_empty() => self.date = EntryDate::read(&plain(&source)),
            "month" => *month = super::date::month(&plain(&source)),
            _ => {}
        }
        let text = match name {
            "author" | "editor" => String::new(),
            name if is_verbatim(name) => verbatim(&source),
            _ => plain(&source),
        };
        self.fields.push(Field {
            name: name.into(),
            text,
            source: Some(source),
        });
        true
    }
}

/// The works that a text can cite.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bibliography {
    entries: Vec<Entry>,
    places: HashMap<String, usize>,
}

impl Bibliography {
    /// No works yet.
    pub fn new() -> Bibliography {
        Bibliography::default()
    }

    /// Adds a work. A key that is there already changes nothing.
    pub fn add(&mut self, entry: Entry) -> Result<(), ModelError> {
        if self.places.contains_key(&entry.key) {
            return Err(ModelError::DuplicateId {
                id: Id::new(entry.key),
            });
        }
        self.places.insert(entry.key.clone(), self.entries.len());
        self.entries.push(entry);
        Ok(())
    }

    /// The works in the order in which they came.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The work with this key.
    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(*self.places.get(key)?)
    }

    /// The work that contains another one, such as the book of a chapter: the field `crossref`.
    pub fn container(&self, entry: &Entry) -> Option<&Entry> {
        let parent = self.get(entry.field("crossref")?)?;
        (parent.key != entry.key).then_some(parent)
    }

    /// The plain text of a field, also from the work that contains this one.
    pub fn field<'a>(&'a self, entry: &'a Entry, name: &str) -> Option<&'a str> {
        entry.field(name).or_else(|| {
            let parent = self.container(entry)?;
            match canonical(name) {
                "booktitle" | "journaltitle" => parent.field("title"),
                "title" | "subtitle" | "doi" | "url" | "eprint" | "pages" | "note" | "crossref"
                | "type" => None,
                name => parent.field(name),
            }
        })
    }

    pub(super) fn date<'a>(&'a self, entry: &'a Entry) -> &'a EntryDate {
        let parent = self.container(entry).filter(|_| entry.date.is_empty());
        parent.map_or(&entry.date, |parent| &parent.date)
    }

    /// The editors, and whether there are more of them.
    pub(super) fn editors<'a>(&'a self, entry: &'a Entry) -> (&'a [Person], bool) {
        let parent = self.container(entry).filter(|_| entry.editors.is_empty());
        let of = parent.unwrap_or(entry);
        (&of.editors, of.others[1])
    }
}
