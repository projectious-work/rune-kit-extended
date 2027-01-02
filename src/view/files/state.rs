//! The state of a file manager, and what it asks the host for.

use std::fmt;

use rune::TextEdit;

use crate::model::base::{Applied, Id, Loadable, ModelError, Presence, RequestId, Spot};
use crate::model::viewers::{FileEntry, FileList, FileNameFault, FileOrder};
use crate::view::patterns::people::with_presence;
use crate::view::patterns::{Crumb, Fold};

/// What the user wants from the host. The host answers an event with a request by
/// [`FileManagerState::show`] or [`FileManagerState::finish`]. The paths behind the identities are
/// the host's, and so is the check whether the user may do it.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum FileManagerEvent {
    /// Show the entries of a folder. Answer with [`FileManagerState::show`].
    OpenFolder {
        /// The request to answer.
        request: RequestId,
        /// The folder.
        folder: Id,
    },
    /// Open a file, in whatever way the host does.
    OpenFile(Id),
    /// Make a folder. Answer with [`FileManagerState::finish`].
    CreateFolder {
        /// The request to answer.
        request: RequestId,
        /// The folder to make it in.
        folder: Id,
        /// Its name.
        name: String,
    },
    /// Give an entry another name. Answer with [`FileManagerState::finish`].
    Rename {
        /// The request to answer.
        request: RequestId,
        /// The entry.
        entry: Id,
        /// Its new name.
        name: String,
    },
    /// Move entries to another folder. Answer with [`FileManagerState::finish`].
    Move {
        /// The request to answer.
        request: RequestId,
        /// The entries.
        entries: Vec<Id>,
        /// The folder to move them to.
        folder: Id,
    },
    /// Delete entries; the user confirmed it. Answer with [`FileManagerState::finish`].
    Delete {
        /// The request to answer.
        request: RequestId,
        /// The entries.
        entries: Vec<Id>,
    },
}

/// The debug output holds no names.
impl fmt::Debug for FileManagerEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, request) = match self {
            FileManagerEvent::OpenFolder { request, .. } => ("OpenFolder", Some(request)),
            FileManagerEvent::OpenFile(_) => ("OpenFile", None),
            FileManagerEvent::CreateFolder { request, .. } => ("CreateFolder", Some(request)),
            FileManagerEvent::Rename { request, .. } => ("Rename", Some(request)),
            FileManagerEvent::Move { request, .. } => ("Move", Some(request)),
            FileManagerEvent::Delete { request, .. } => ("Delete", Some(request)),
        };
        let mut out = f.debug_struct(name);
        if let Some(request) = request {
            out.field("request", &request.0);
        }
        out.finish_non_exhaustive()
    }
}

/// A question in front of the list.
#[derive(Clone, Default)]
pub(super) enum Asking {
    #[default]
    Nothing,
    /// The name of a new folder, or the new name of an entry.
    Name {
        entry: Option<Id>,
        text: Box<TextEdit>,
        fault: Option<FileNameFault>,
    },
    /// Whether to delete the entries, with the name of a single one.
    Delete(Vec<Id>, Option<String>),
}

/// Entries that wait for the folder to move them to.
#[derive(Clone)]
pub(super) struct Waiting {
    pub(super) entries: Vec<Id>,
    pub(super) from: Id,
}

/// The folder that shows, its entries and what the user is about to do. The host keeps it.
#[derive(Clone)]
pub struct FileManagerState {
    path: Vec<Crumb>,
    /// The last folder of the path.
    folder: Id,
    order: (FileOrder, bool),
    pub(super) entries: Loadable<FileList>,
    last: u64,
    opening: Option<RequestId>,
    /// The change that the host works on, and the folder in which it started.
    changing: Option<(RequestId, Id)>,
    pub(super) asking: Asking,
    /// Where a late key of a closed question goes.
    no_name: TextEdit,
    pub(super) waiting: Option<Waiting>,
    pub(super) trouble: Option<String>,
    pub(super) tiles: bool,
    pub(super) focused: bool,
    pub(super) whole_path: bool,
    /// The folder under a drag.
    pub(super) over: Option<Id>,
    /// The line of buttons.
    pub(super) tools: Fold,
    /// The widths of the columns of the sizes and the times, once the user changed one.
    pub(super) widths: Option<[f32; 2]>,
    presence: Presence,
}

with_presence!(FileManagerState);

impl fmt::Debug for FileManagerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FileManagerState")
            .field("depth", &self.path.len())
            .field("opening", &self.opening)
            .field("changing", &self.changing.as_ref().map(|(r, _)| r))
            .finish_non_exhaustive()
    }
}

fn listed(
    entries: Loadable<Vec<FileEntry>>,
    (order, descending): (FileOrder, bool),
) -> Result<Loadable<FileList>, ModelError> {
    Ok(match entries {
        Loadable::Loading => Loadable::Loading,
        Loadable::Empty => Loadable::Empty,
        Loadable::Failed(reason) => Loadable::Failed(reason),
        Loadable::Ready(entries) if entries.is_empty() => Loadable::Empty,
        Loadable::Ready(entries) => {
            let mut list = FileList::new(entries)?;
            list.set_order(order, descending);
            Loadable::Ready(list)
        }
    })
}

impl FileManagerState {
    /// The state for a folder. `root` is the outermost folder that the user may see.
    ///
    /// # Errors
    ///
    /// Too many entries, or an identity that occurs twice.
    pub fn new(
        root: Crumb,
        entries: Loadable<Vec<FileEntry>>,
    ) -> Result<FileManagerState, ModelError> {
        let order = (FileOrder::Name, false);
        Ok(FileManagerState {
            folder: root.id.clone(),
            path: vec![root],
            order,
            entries: listed(entries, order)?,
            last: 0,
            opening: None,
            changing: None,
            asking: Asking::Nothing,
            no_name: TextEdit::default(),
            waiting: None,
            trouble: None,
            tiles: false,
            focused: false,
            whole_path: false,
            over: None,
            tools: Fold::default(),
            widths: None,
            presence: Presence::default(),
        })
    }

    /// Where the user is, for the others: the entry that they rename, or the one of the cursor.
    pub fn spot(&self) -> Option<Spot> {
        if let Asking::Name {
            entry: Some(entry), ..
        } = &self.asking
        {
            return Some(Spot::at(entry.clone()).writing(true));
        }
        let list = self.list().filter(|_| self.focused)?;
        list.entries()
            .get(list.cursor())
            .map(|entry| Spot::at(entry.id.clone()))
    }

    /// The folders from the root to the one that shows.
    pub fn path(&self) -> &[Crumb] {
        &self.path
    }

    /// The identity of the folder that shows.
    pub fn folder(&self) -> &Id {
        &self.folder
    }

    /// The entries that show, once they are there.
    pub fn list(&self) -> Option<&FileList> {
        match &self.entries {
            Loadable::Ready(list) => Some(list),
            _ => None,
        }
    }

    pub(super) fn list_mut(&mut self) -> Option<&mut FileList> {
        match &mut self.entries {
            Loadable::Ready(list) => Some(list),
            _ => None,
        }
    }

    /// Whether the host works on a change.
    pub fn is_changing(&self) -> bool {
        self.changing.is_some()
    }

    /// Whether the entries show as tiles instead of rows.
    pub fn tiles(&self) -> bool {
        self.tiles
    }

    /// Shows the entries as tiles or as rows.
    pub fn set_tiles(&mut self, on: bool) {
        self.tiles = on;
    }

    /// The entries of the folder that an event asked for.
    ///
    /// # Errors
    ///
    /// Too many entries, or an identity that occurs twice. The request stays open then.
    pub fn show(
        &mut self,
        request: RequestId,
        entries: Loadable<Vec<FileEntry>>,
    ) -> Result<Applied, ModelError> {
        if self.opening != Some(request) {
            return Ok(Applied::Stale);
        }
        self.entries = listed(entries, self.order)?;
        if !matches!(self.entries, Loadable::Loading) {
            self.opening = None;
        }
        Ok(Applied::Accepted)
    }

    /// Ends a change: with all entries that the folder, in which it started, holds now, or with
    /// the reason why it failed, for the user.
    ///
    /// # Errors
    ///
    /// Too many entries, or an identity that occurs twice.
    pub fn finish(
        &mut self,
        request: RequestId,
        result: Result<Vec<FileEntry>, String>,
    ) -> Result<Applied, ModelError> {
        let folder = match &self.changing {
            Some((open, folder)) if *open == request => folder.clone(),
            _ => return Ok(Applied::Stale),
        };
        if let (Ok(entries), Some(waiting)) = (&result, &mut self.waiting)
            && waiting.from == folder
        {
            // What was deleted meanwhile cannot move any more.
            waiting
                .entries
                .retain(|id| entries.iter().any(|e| e.id == *id));
            if waiting.entries.is_empty() {
                self.waiting = None;
            }
        }
        match result {
            // The user may have gone on to another folder.
            Ok(entries) if folder == *self.folder() && self.opening.is_none() => {
                match &mut self.entries {
                    Loadable::Ready(list) if !entries.is_empty() => list.replace(entries)?,
                    _ => self.entries = listed(Loadable::Ready(entries), self.order)?,
                }
            }
            Ok(_) => {}
            Err(reason) => self.trouble = Some(reason),
        }
        self.changing = None;
        Ok(Applied::Accepted)
    }

    fn request(&mut self) -> RequestId {
        self.last += 1;
        RequestId(self.last)
    }

    /// Shows another folder by its whole path, such as when the host starts with a deep one. The
    /// host passes the entries to [`FileManagerState::show`]. `None` if the path is empty.
    pub fn open(&mut self, path: Vec<Crumb>) -> Option<RequestId> {
        self.folder = path.last()?.id.clone();
        self.path = path;
        self.whole_path = false;
        self.trouble = None;
        self.asking = Asking::Nothing;
        self.entries = Loadable::Loading;
        let request = self.request();
        self.opening = Some(request);
        Some(request)
    }

    fn opened(&mut self, path: Vec<Crumb>) -> Option<FileManagerEvent> {
        let request = self.open(path)?;
        Some(FileManagerEvent::OpenFolder {
            request,
            folder: self.folder().clone(),
        })
    }

    /// Opens an entry of the list.
    pub(super) fn enter(&mut self, id: &Id) -> Option<FileManagerEvent> {
        let list = self.list()?;
        let entry = list.entries().get(list.place(id)?)?;
        if !entry.folder {
            return Some(FileManagerEvent::OpenFile(id.clone()));
        }
        let mut path = self.path.clone();
        path.push(Crumb {
            id: id.clone(),
            label: entry.name.clone(),
        });
        self.opened(path)
    }

    /// Goes back to a folder of the path, or asks for the current one again.
    pub(super) fn go_to(&mut self, id: &Id) -> Option<FileManagerEvent> {
        let at = self.path.iter().position(|crumb| crumb.id == *id)?;
        self.opened(self.path.get(..=at)?.to_vec())
    }

    /// Goes to the folder that holds the current one.
    pub(super) fn go_up(&mut self) -> Option<FileManagerEvent> {
        let above = self.path.len().checked_sub(2)?;
        let id = self.path.get(above)?.id.clone();
        self.go_to(&id)
    }

    /// Whether a change can start now.
    pub(super) fn can_change(&self) -> bool {
        self.changing.is_none() && !matches!(self.entries, Loadable::Loading | Loadable::Failed(_))
    }

    fn changes(&mut self) -> RequestId {
        let request = self.request();
        self.changing = Some((request, self.folder().clone()));
        self.trouble = None;
        request
    }

    /// The chosen entries that the user may change.
    pub(super) fn changeable(&self) -> Vec<&FileEntry> {
        let chosen = self.list().map(FileList::chosen).unwrap_or_default();
        chosen.into_iter().filter(|e| !e.read_only).collect()
    }

    /// Asks for a name: of a new folder, or of the one chosen entry.
    pub(super) fn ask_name(&mut self, new: bool) -> bool {
        if !self.can_change() {
            return false;
        }
        let (entry, name) = if new {
            (None, String::new())
        } else {
            match self.changeable().as_slice() {
                [one] => (Some(one.id.clone()), one.name.clone()),
                _ => return false,
            }
        };
        let mut text = TextEdit::default();
        text.insert(&name);
        // The ending stays when the user types at once.
        let stem = name.rfind('.').filter(|at| *at > 0).unwrap_or(name.len());
        text.set_selection(0, stem);
        self.asking = Asking::Name {
            entry,
            text: Box::new(text),
            fault: None,
        };
        true
    }

    /// The text of the field for a name. Without a question it goes nowhere.
    pub(super) fn name_edit(&mut self) -> &mut TextEdit {
        match &mut self.asking {
            Asking::Name { text, .. } => text,
            _ => &mut self.no_name,
        }
    }

    /// Takes the name that the user typed.
    pub(super) fn take_name(&mut self) -> Option<FileManagerEvent> {
        let Asking::Name { entry, text, .. } = &self.asking else {
            return None;
        };
        let entry = entry.clone();
        let name = match &self.entries {
            Loadable::Ready(list) => list.check_name(&text.text, entry.as_ref()),
            _ => FileList::default().check_name(&text.text, None),
        };
        let name = match name {
            Ok(name) => name,
            Err(why) => {
                if let Asking::Name { fault, .. } = &mut self.asking {
                    *fault = Some(why);
                }
                return None;
            }
        };
        self.asking = Asking::Nothing;
        let same = |id: &Id| {
            let list = self.list()?;
            Some(list.entries().get(list.place(id)?)?.name == name)
        };
        if entry.as_ref().and_then(same) == Some(true) {
            return None;
        }
        let request = self.changes();
        Some(match entry {
            Some(entry) => FileManagerEvent::Rename {
                request,
                entry,
                name,
            },
            None => FileManagerEvent::CreateFolder {
                request,
                folder: self.folder().clone(),
                name,
            },
        })
    }

    /// Asks whether to delete the chosen entries.
    pub(super) fn ask_delete(&mut self) -> bool {
        let entries = self.changeable();
        if entries.is_empty() || !self.can_change() {
            return false;
        }
        let one = match entries.as_slice() {
            [one] => Some(one.name.clone()),
            _ => None,
        };
        let ids = entries.iter().map(|e| e.id.clone()).collect();
        self.asking = Asking::Delete(ids, one);
        true
    }

    pub(super) fn delete(&mut self) -> Option<FileManagerEvent> {
        let Asking::Delete(entries, _) = std::mem::take(&mut self.asking) else {
            return None;
        };
        let request = self.changes();
        Some(FileManagerEvent::Delete { request, entries })
    }

    /// Lets the chosen entries wait for a folder.
    pub(super) fn take_along(&mut self) -> bool {
        let entries: Vec<Id> = self.changeable().iter().map(|e| e.id.clone()).collect();
        if entries.is_empty() {
            return false;
        }
        self.waiting = Some(Waiting {
            entries,
            from: self.folder().clone(),
        });
        true
    }

    /// Whether what waits can move into the folder that shows: not where it is already, and not
    /// into itself.
    pub(super) fn can_put(&self) -> bool {
        self.can_change()
            && self.waiting.as_ref().is_some_and(|w| {
                w.from != *self.folder() && !self.path.iter().any(|c| w.entries.contains(&c.id))
            })
    }

    pub(super) fn put(&mut self) -> Option<FileManagerEvent> {
        if !self.can_put() {
            return None;
        }
        let entries = self.waiting.take()?.entries;
        let folder = self.folder().clone();
        let request = self.changes();
        Some(FileManagerEvent::Move {
            request,
            entries,
            folder,
        })
    }

    /// What a drag that starts at an entry takes with it: all chosen entries, or only it.
    pub(super) fn dragged(&self, id: &Id) -> Vec<Id> {
        let entries: Vec<Id> = self.changeable().iter().map(|e| e.id.clone()).collect();
        if entries.contains(id) {
            entries
        } else {
            vec![id.clone()]
        }
    }

    /// Moves entries of this folder into another one: one of its entries or one of the path.
    pub(super) fn drop_on(&mut self, entries: &[Id], folder: &Id) -> Option<FileManagerEvent> {
        let list = self.list()?;
        let known = entries.iter().all(|id| list.place(id).is_some());
        if !self.can_change() || !known || entries.contains(folder) {
            return None;
        }
        let request = self.changes();
        Some(FileManagerEvent::Move {
            request,
            entries: entries.to_vec(),
            folder: folder.clone(),
        })
    }

    /// What the entries are ordered by, and whether backwards.
    pub fn order(&self) -> (FileOrder, bool) {
        self.order
    }

    /// Orders the entries; the same order again turns it around.
    pub fn order_by(&mut self, order: FileOrder) {
        let turned = self.order.0 == order && !self.order.1;
        self.order = (order, turned);
        if let Some(list) = self.list_mut() {
            list.set_order(order, turned);
        }
    }
}
