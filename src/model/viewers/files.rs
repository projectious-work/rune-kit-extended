//! Files and folders as a list to sort and to choose from (`file-manager`).

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

use crate::model::base::{Id, ModelError};

/// The most entries of one folder.
const ENTRIES: usize = 200_000;
/// The longest name that is accepted, in bytes; file systems allow no more.
const NAME_BYTES: usize = 255;

/// A file or folder of the host. Its debug output holds no name.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct FileEntry {
    /// Unique in the folder, and stable while the entry is renamed.
    pub id: Id,
    /// The name as the user knows it.
    pub name: String,
    /// Whether it holds other entries.
    pub folder: bool,
    /// The size in bytes, where the host knows it.
    pub size: Option<u64>,
    /// When it was changed: a number that grows with time, and its text for the user.
    pub changed: Option<(i64, String)>,
    /// Whether the user may only look at it.
    pub read_only: bool,
}

impl fmt::Debug for FileEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileEntry")
            .field("id", &self.id)
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

impl FileEntry {
    /// A file.
    pub fn file(id: impl Into<String>, name: impl Into<String>, size: u64) -> FileEntry {
        FileEntry {
            size: Some(size),
            folder: false,
            ..FileEntry::folder(id, name)
        }
    }

    /// A folder.
    pub fn folder(id: impl Into<String>, name: impl Into<String>) -> FileEntry {
        FileEntry {
            id: Id::new(id),
            name: name.into(),
            folder: true,
            size: None,
            changed: None,
            read_only: false,
        }
    }

    /// When it was changed. `order` grows with time, such as milliseconds; `text` is for the user.
    #[must_use]
    pub fn changed(mut self, order: i64, text: impl Into<String>) -> FileEntry {
        self.changed = Some((order, text.into()));
        self
    }

    /// The user may only look at it.
    #[must_use]
    pub fn read_only(mut self) -> FileEntry {
        self.read_only = true;
        self
    }
}

/// What the entries are ordered by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileOrder {
    /// The name; numbers in it count as numbers.
    #[default]
    Name,
    /// The size.
    Size,
    /// When they were changed.
    Changed,
}

/// Why a name cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum FileNameFault {
    /// Nothing but blanks.
    #[error("the name is empty")]
    Empty,
    /// It would leave the folder, or holds a sign that no file name may have.
    #[error("the name holds a sign that a file name must not have")]
    Sign,
    /// More than 255 bytes.
    #[error("the name is too long")]
    TooLong,
    /// Another entry of the folder has it.
    #[error("the name is taken")]
    Taken,
}

/// The entries of one folder, folders first, and which of them are chosen.
#[derive(Clone, Default)]
pub struct FileList {
    entries: Vec<FileEntry>,
    order: FileOrder,
    descending: bool,
    chosen: BTreeSet<Id>,
    cursor: usize,
    anchor: usize,
}

impl fmt::Debug for FileList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileList")
            .field("entries", &self.entries.len())
            .field("chosen", &self.chosen.len())
            .finish_non_exhaustive()
    }
}

impl FileList {
    /// The entries of a folder.
    ///
    /// # Errors
    ///
    /// More than 200,000 entries, or an identity that occurs twice.
    pub fn new(entries: Vec<FileEntry>) -> Result<FileList, ModelError> {
        let mut list = FileList::default();
        list.replace(entries)?;
        Ok(list)
    }

    /// Takes the new entries of the same folder. What is chosen stays chosen where it still is.
    ///
    /// # Errors
    ///
    /// The same as for [`FileList::new`]; nothing changes then.
    pub fn replace(&mut self, entries: Vec<FileEntry>) -> Result<(), ModelError> {
        if entries.len() > ENTRIES {
            return Err(ModelError::LimitExceeded {
                limit: "file_entries",
            });
        }
        let mut seen = BTreeSet::new();
        if let Some(twice) = entries.iter().find(|e| !seen.insert(&e.id)) {
            return Err(ModelError::DuplicateId {
                id: twice.id.clone(),
            });
        }
        self.chosen.retain(|id| seen.contains(id));
        self.entries = entries;
        self.sort();
        Ok(())
    }

    /// The entries in the order in which they show.
    pub fn entries(&self) -> &[FileEntry] {
        &self.entries
    }

    /// Orders the entries, and whether backwards.
    pub fn set_order(&mut self, order: FileOrder, descending: bool) {
        self.descending = descending;
        self.order = order;
        self.sort();
    }

    fn sort(&mut self) {
        let current = self.current().map(|e| e.id.clone());
        let (order, descending) = (self.order, self.descending);
        self.entries.sort_by(|a, b| {
            let by = match order {
                FileOrder::Name => Ordering::Equal,
                FileOrder::Size => a.size.cmp(&b.size),
                FileOrder::Changed => {
                    let at = |e: &FileEntry| e.changed.as_ref().map(|(at, _)| *at);
                    at(a).cmp(&at(b))
                }
            };
            let by = by.then_with(|| by_name(&a.name, &b.name));
            let by = if descending { by.reverse() } else { by };
            // Folders stay first in both directions.
            b.folder.cmp(&a.folder).then(by)
        });
        let at = current.and_then(|id| self.place(&id));
        self.cursor = at.unwrap_or(self.cursor).min(self.last());
        self.anchor = self.cursor;
    }

    fn last(&self) -> usize {
        self.entries.len().saturating_sub(1)
    }

    /// Where an entry shows.
    pub fn place(&self, id: &Id) -> Option<usize> {
        self.entries.iter().position(|e| e.id == *id)
    }

    /// Where the keys act.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The entry where the keys act.
    pub fn current(&self) -> Option<&FileEntry> {
        self.entries.get(self.cursor)
    }

    /// Whether an entry is chosen.
    pub fn is_chosen(&self, id: &Id) -> bool {
        self.chosen.contains(id)
    }

    /// The chosen entries in the order in which they show.
    pub fn chosen(&self) -> Vec<&FileEntry> {
        let all = self.entries.iter();
        all.filter(|e| self.chosen.contains(&e.id)).collect()
    }

    /// Goes to an entry and chooses only it.
    pub fn choose(&mut self, at: usize) {
        self.cursor = at.min(self.last());
        self.anchor = self.cursor;
        self.chosen = self.current().map(|e| e.id.clone()).into_iter().collect();
    }

    /// Goes to an entry and chooses all from the last one chosen alone to it.
    pub fn choose_to(&mut self, at: usize) {
        self.cursor = at.min(self.last());
        let (from, to) = (
            self.anchor.min(self.cursor),
            self.anchor.max(self.cursor) + 1,
        );
        let range = self.entries.get(from..to.min(self.entries.len()));
        let range = range.unwrap_or_default().iter();
        self.chosen = range.map(|e| e.id.clone()).collect();
    }

    /// Goes to an entry and adds it to the chosen ones, or takes it away.
    pub fn toggle(&mut self, at: usize) {
        self.cursor = at.min(self.last());
        self.anchor = self.cursor;
        if let Some(id) = self.current().map(|e| e.id.clone())
            && !self.chosen.remove(&id)
        {
            self.chosen.insert(id);
        }
    }

    /// Goes to an entry without choosing it.
    pub fn go(&mut self, at: usize) {
        self.cursor = at.min(self.last());
        self.anchor = self.cursor;
    }

    /// Chooses all entries.
    pub fn choose_all(&mut self) {
        self.chosen = self.entries.iter().map(|e| e.id.clone()).collect();
    }

    /// Chooses nothing.
    pub fn choose_none(&mut self) {
        self.chosen.clear();
    }

    /// The next entry after the cursor whose name begins with a letter, from the start again after
    /// the last one.
    pub fn next_with(&self, start: &str) -> Option<usize> {
        let start = start.to_lowercase();
        let count = self.entries.len();
        (1..=count).map(|by| (self.cursor + by) % count).find(|at| {
            let name = self.entries.get(*at).map(|e| e.name.to_lowercase());
            name.is_some_and(|name| name.starts_with(&start))
        })
    }

    /// The name without blanks around it, if an entry can have it. `own` is the entry that is
    /// renamed.
    ///
    /// # Errors
    ///
    /// Why the name cannot be used.
    pub fn check_name(&self, name: &str, own: Option<&Id>) -> Result<String, FileNameFault> {
        let name = name.trim();
        if name.is_empty() {
            return Err(FileNameFault::Empty);
        }
        let sign = |c: char| {
            c.is_control()
                || matches!(c, '/' | '\\')
                // Signs that turn the direction of the text or break the line hide the real
                // ending of a name.
                || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        };
        if matches!(name, "." | "..") || name.contains(sign) {
            return Err(FileNameFault::Sign);
        }
        if name.len() > NAME_BYTES {
            return Err(FileNameFault::TooLong);
        }
        // Many file systems do not tell capital from small letters.
        let folded = name.to_lowercase();
        let mut others = self.entries.iter().filter(|e| Some(&e.id) != own);
        if others.any(|e| e.name.to_lowercase() == folded) {
            return Err(FileNameFault::Taken);
        }
        Ok(name.to_owned())
    }
}

/// Names in the order of people: capital like small letters, and 9 before 10.
fn by_name(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) if p.is_ascii_digit() && q.is_ascii_digit() => {
                let (m, n) = (number(&mut x), number(&mut y));
                // Without zeros in front the longer number is the greater one.
                let by = m.len().cmp(&n.len()).then_with(|| m.cmp(&n));
                if by != Ordering::Equal {
                    return by;
                }
            }
            (Some(p), Some(q)) => {
                let by = p.to_lowercase().cmp(q.to_lowercase());
                if by != Ordering::Equal {
                    return by;
                }
                x.next();
                y.next();
            }
        }
    }
}

fn number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut digits = String::new();
    while let Some(c) = chars.next_if(char::is_ascii_digit) {
        if c != '0' || !digits.is_empty() {
            digits.push(c);
        }
    }
    digits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> FileList {
        FileList::new(vec![
            FileEntry::file("a", "Scan 10.pdf", 5).changed(3, "today"),
            FileEntry::file("b", "scan 9.pdf", 90).changed(1, "in May"),
            FileEntry::folder("c", "Zoo"),
            FileEntry::file("d", "Budget.xlsx", 40).changed(2, "in June"),
        ])
        .unwrap()
    }

    fn names(list: &FileList) -> Vec<&str> {
        list.entries().iter().map(|e| e.name.as_str()).collect()
    }

    #[test]
    fn flm001_folders_come_first_and_numbers_count_as_numbers() {
        let mut list = list();
        assert_eq!(
            names(&list),
            ["Zoo", "Budget.xlsx", "scan 9.pdf", "Scan 10.pdf"]
        );
        list.set_order(FileOrder::Name, true);
        assert_eq!(
            names(&list),
            ["Zoo", "Scan 10.pdf", "scan 9.pdf", "Budget.xlsx"]
        );
        list.set_order(FileOrder::Size, false);
        assert_eq!(
            names(&list),
            ["Zoo", "Scan 10.pdf", "Budget.xlsx", "scan 9.pdf"]
        );
        list.set_order(FileOrder::Changed, false);
        assert_eq!(
            names(&list),
            ["Zoo", "scan 9.pdf", "Budget.xlsx", "Scan 10.pdf"]
        );
    }

    #[test]
    fn flm002_choosing_follows_the_entries() {
        let mut list = list();
        list.choose(1);
        list.choose_to(3);
        assert_eq!(list.chosen().len(), 3);
        list.toggle(2);
        assert_eq!(list.chosen().len(), 2);
        list.set_order(FileOrder::Size, false);
        assert_eq!(list.current().unwrap().name, "scan 9.pdf");
        list.replace(vec![FileEntry::file("d", "Budget.xlsx", 1)])
            .unwrap();
        assert_eq!(list.chosen().len(), 1);
        assert_eq!(list.cursor(), 0);
    }

    #[test]
    fn flm003_a_letter_goes_around() {
        let mut list = list();
        assert_eq!(list.next_with("s"), Some(2));
        list.go(3);
        assert_eq!(list.next_with("S"), Some(2));
        assert_eq!(list.next_with("x"), None);
        assert_eq!(FileList::default().next_with("s"), None);
    }

    #[test]
    fn flm010_a_name_must_fit_the_folder() {
        let list = list();
        let check = |name: &str| list.check_name(name, Some(&Id::new("d")));
        assert_eq!(check("  Plan.txt "), Ok("Plan.txt".into()));
        assert_eq!(check("budget.XLSX"), Ok("budget.XLSX".into()));
        assert_eq!(check(" "), Err(FileNameFault::Empty));
        for name in [
            "..",
            "a/b",
            "a\\b",
            "a\nb",
            "a\u{202e}fdp.exe",
            "a\u{61c}b",
            "a\u{2028}b",
        ] {
            assert_eq!(check(name), Err(FileNameFault::Sign), "{name:?}");
        }
        assert_eq!(check(&"x".repeat(256)), Err(FileNameFault::TooLong));
        assert_eq!(check("zoo"), Err(FileNameFault::Taken));
    }

    #[test]
    fn flm011_too_many_or_equal_entries_are_refused() {
        let twice = vec![FileEntry::folder("a", "A"), FileEntry::folder("a", "B")];
        assert_eq!(FileList::new(twice).unwrap_err().code(), "duplicate_id");
        let many = (0..=ENTRIES).map(|i| FileEntry::file(i.to_string(), "x", 1));
        let error = FileList::new(many.collect()).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
    }
}
