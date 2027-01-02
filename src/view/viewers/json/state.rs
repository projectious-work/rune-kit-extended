//! The state of a tree of structured data: what shows, what is being changed, and the steps of undo.

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rune::{PointerPress, TextEdit};

use crate::model::viewers::{JsonDocument, JsonEdit, JsonLimits, JsonTree};
use crate::view::messages::JsonEditMessages;
use crate::view::patterns::Fold;

/// The most edits that can be undone.
const STEPS: usize = 100;

/// What the user does to the data in a [`JsonTreeView`](super::JsonTreeView).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum JsonTreeEvent {
    /// A change of the data.
    Edit(JsonEdit),
    /// The user wants the last change taken back.
    Undo,
    /// The user wants the change again that was last taken back.
    Redo,
}

/// Something to say in the line below the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Note {
    BadNumber,
    NameTaken,
    TooLarge,
    OnlySource,
}

impl Note {
    pub(super) fn words(self, words: &JsonEditMessages) -> &String {
        match self {
            Note::BadNumber => &words.bad_number,
            Note::NameTaken => &words.name_taken,
            Note::TooLarge => &words.too_large,
            Note::OnlySource => &words.only_source,
        }
    }
}

/// What of an entry a field changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Name,
    Value,
}

/// The open field, in a row or in the dialog.
#[derive(Clone)]
pub(super) struct Field {
    /// Tells this field from the one before, whose events can still come.
    pub(super) id: u64,
    pub(super) value: usize,
    pub(super) part: Part,
    pub(super) edit: TextEdit,
    /// What it held when it opened.
    pub(super) first: String,
    /// Whether it is the dialog.
    pub(super) long: bool,
    /// Whether the field of the value follows that of the name.
    pub(super) fresh: bool,
    pub(super) wrong: bool,
    /// The view closes the field while it is locked, and it can only read the state.
    pub(super) shut: Arc<AtomicBool>,
}

#[cfg(feature = "stories")]
impl Field {
    /// A field in which a number is not complete.
    pub(super) fn story(value: usize) -> Field {
        Field {
            id: 1,
            value,
            part: Part::Value,
            edit: TextEdit::new("20."),
            first: "2048".into(),
            long: false,
            fresh: false,
            wrong: true,
            shut: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// The menu of a row.
#[derive(Clone, Copy)]
pub(super) struct Opened {
    pub(super) value: usize,
    pub(super) at: PointerPress,
    pub(super) kinds: bool,
}

/// Where a dragged entry would go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Before,
    After,
    Inside,
}

/// An edit that was made, with what is needed to go back and forth.
#[derive(Clone)]
struct Past {
    at: usize,
    old: String,
    new: String,
    /// The value to go to after undo, and after redo.
    to: [usize; 2],
}

/// The tree and the search of one view, with its steps of undo. The host keeps it. Its debug output
/// holds no content.
#[derive(Clone)]
pub struct JsonTreeState {
    pub(super) tree: JsonTree,
    pub(super) search: TextEdit,
    pub(super) focused: bool,
    /// The line of buttons.
    pub(super) tools: Fold,
    pub(super) limits: JsonLimits,
    back: VecDeque<Past>,
    ahead: Vec<Past>,
    pub(super) field: Option<Field>,
    /// How many fields have opened.
    pub(super) fields: u64,
    pub(super) menu: Option<Opened>,
    /// The row under a dragged entry, and where at it the entry would go.
    pub(super) aim: Option<(usize, Side)>,
    pub(super) note: Option<Note>,
}

impl fmt::Debug for JsonTreeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonTreeState")
            .field("tree", &self.tree)
            .finish_non_exhaustive()
    }
}

impl JsonTreeState {
    /// The state for a document, with its first level open.
    pub fn new(document: JsonDocument) -> JsonTreeState {
        JsonTreeState {
            tree: JsonTree::new(document),
            search: TextEdit::default(),
            focused: false,
            tools: Fold::default(),
            limits: JsonLimits::default(),
            back: VecDeque::new(),
            ahead: Vec::new(),
            field: None,
            fields: 0,
            menu: None,
            aim: None,
            note: None,
        }
    }

    /// Sets how large edits in the tree may make the document.
    #[must_use]
    pub fn with_limits(mut self, limits: JsonLimits) -> JsonTreeState {
        self.limits = limits;
        self
    }

    /// What shows of the document.
    pub fn tree(&self) -> &JsonTree {
        &self.tree
    }

    /// The same to change, such as to open some levels.
    pub fn tree_mut(&mut self) -> &mut JsonTree {
        &mut self.tree
    }

    /// Does what an event of the view says. `false` if nothing changed, such as for an edit of another
    /// document.
    pub fn take(&mut self, event: &JsonTreeEvent) -> bool {
        let done = match event {
            JsonTreeEvent::Edit(edit) => self.edit(edit),
            JsonTreeEvent::Undo => {
                let past = self.back.pop_back();
                past.is_some_and(|past| self.go(past, true))
            }
            JsonTreeEvent::Redo => {
                let past = self.ahead.pop();
                past.is_some_and(|past| self.go(past, false))
            }
        };
        if done {
            self.close();
        }
        done
    }

    fn edit(&mut self, edit: &JsonEdit) -> bool {
        let text = self.tree.document().source();
        // An edit that was taken already can fit once more, and changes nothing then.
        if !edit.fits(text) || text == edit.document().source() {
            return false;
        }
        let range = edit.range();
        self.back.push_back(Past {
            at: range.start,
            old: text[range].to_owned(),
            new: edit.by().to_owned(),
            to: [edit.about(), edit.value()],
        });
        if self.back.len() > STEPS {
            self.back.pop_front();
        }
        self.ahead.clear();
        self.tree.take(edit);
        true
    }

    /// Goes one step through the history.
    fn go(&mut self, past: Past, undo: bool) -> bool {
        let (from, by) = if undo {
            (&past.new, &past.old)
        } else {
            (&past.old, &past.new)
        };
        let text = self.tree.document().source();
        let rest = text.get(past.at..).and_then(|t| t.strip_prefix(&**from));
        // What was a document before is one again, whatever its size.
        let all = JsonLimits {
            bytes: usize::MAX,
            values: usize::MAX,
            depth: usize::MAX,
        };
        let document = rest.map(|rest| [&text[..past.at], by, rest].concat());
        let document = document.and_then(|text| JsonDocument::parse(text, &all).ok());
        let Some(document) = document else {
            // The host put another tree into the state.
            self.forget();
            return false;
        };
        self.tree.show(document);
        self.tree.reveal(past.to[usize::from(!undo)]);
        if undo {
            self.ahead.push(past);
        } else {
            self.back.push_back(past);
        }
        true
    }

    /// Shows another document. What has the same path stays open, and the steps of undo go.
    pub fn show(&mut self, document: JsonDocument) {
        self.tree.show(document);
        self.forget();
        self.close();
        self.note = None;
    }

    /// How many edits can be undone and redone.
    pub fn steps(&self) -> [usize; 2] {
        [self.back.len(), self.ahead.len()]
    }

    fn forget(&mut self) {
        self.back.clear();
        self.ahead.clear();
    }

    /// Closes what belongs to the document before.
    fn close(&mut self) {
        (self.field, self.menu, self.aim) = (None, None, None);
    }

    /// The open field.
    pub(super) fn open_field(&self) -> Option<&Field> {
        let open = |field: &&Field| !field.shut.load(Ordering::Relaxed);
        self.field.as_ref().filter(open)
    }

    /// Takes the open field away.
    pub(super) fn take_field(&mut self) -> Option<Field> {
        let open = |field: &Field| !field.shut.load(Ordering::Relaxed);
        self.field.take().filter(open)
    }

    /// The field with this number, as long as it is the last one.
    pub(super) fn field_mut(&mut self, id: u64) -> Option<&mut Field> {
        self.field.as_mut().filter(|field| field.id == id)
    }

    /// The user types, so nothing is wrong for now.
    pub(super) fn typed(&mut self, id: u64) {
        self.note = None;
        if let Some(field) = self.field_mut(id) {
            field.wrong = false;
        }
    }

    /// Closes an open field for good.
    pub(super) fn shut_field(&self) {
        if let Some(field) = &self.field {
            field.shut.store(true, Ordering::Relaxed);
        }
    }
}
