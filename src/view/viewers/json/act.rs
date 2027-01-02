//! What the user does to the data of a tree: each change goes to the host as an event, and the tree
//! shows what the host made of it.

use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use rune::{Key, KeyEvent, LiveRegion, PointerPress, TextEdit, Tx};

use super::Link;
use super::state::{Field, JsonTreeEvent, Note, Opened, Part};
use crate::model::base::effort::slow_code;
use crate::model::viewers::{
    JsonChange, JsonDocument, JsonEdit, JsonKind, JsonRefusal, is_number, quote,
};
use crate::view::messages::JsonEditMessages;

/// The most letters that a field in a row takes; longer texts open in the dialog.
const LETTERS: usize = super::LETTERS;
/// The most bytes of a text that can be changed in the tree.
pub(super) const BYTES: usize = 100_000;

/// What can be done to a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Deed {
    Value,
    Name,
    /// Inside of a list or an object, and otherwise below.
    Add,
    Inside,
    Below,
    Duplicate,
    Kind(JsonKind),
    Up,
    Down,
    Out,
    In,
    Remove,
}

/// What the host does with the changes.
pub(super) type Send<S> = Rc<dyn Fn(&mut S, JsonTreeEvent, &mut Tx)>;

/// How a view changes the data.
pub(super) struct Hands<S> {
    pub(super) send: Send<S>,
    pub(super) words: Rc<JsonEditMessages>,
    pub(super) locked: bool,
    /// The steps of undo of the host.
    pub(super) steps: Option<[usize; 2]>,
}

impl<S> Clone for Hands<S> {
    fn clone(&self) -> Hands<S> {
        Hands {
            send: Rc::clone(&self.send),
            words: Rc::clone(&self.words),
            ..*self
        }
    }
}

/// Where an entry would go by a key or by the menu: what gets it, and the place there.
fn way(document: &JsonDocument, value: usize, deed: Deed) -> Option<(usize, usize)> {
    let (holder, place) = (document.holder(value)?, document.place(value)?);
    match deed {
        Deed::Up => Some((holder, place.checked_sub(1)?)),
        Deed::Down => (place + 1 < document.count(holder)).then_some((holder, place + 2)),
        Deed::Out => Some((document.holder(holder)?, document.place(holder)? + 1)),
        Deed::In => {
            let above = document.before(value)?;
            is_branch(document, above).then(|| (above, document.count(above)))
        }
        _ => None,
    }
}

pub(super) fn is_branch(document: &JsonDocument, value: usize) -> bool {
    let kind = document.kind(value);
    matches!(kind, Some(JsonKind::List | JsonKind::Object))
}

/// Whether something can be done to a value, other than for the size of what results.
pub(super) fn possible(document: &JsonDocument, value: usize, deed: Deed) -> bool {
    let kind = document.kind(value);
    match deed {
        Deed::Value => !is_branch(document, value) && kind != Some(JsonKind::Null),
        Deed::Name => document.name(value).is_some(),
        Deed::Add => value > 0 || is_branch(document, value),
        Deed::Inside => is_branch(document, value),
        Deed::Below | Deed::Duplicate | Deed::Remove => value > 0,
        Deed::Kind(JsonKind::List | JsonKind::Object) => true,
        Deed::Kind(_) => document.count(value) == 0,
        Deed::Up | Deed::Down | Deed::Out | Deed::In => way(document, value, deed).is_some(),
    }
}

/// What one of the two buttons for the steps does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Back {
    Undo,
    Redo,
}

impl<S: 'static> Link<S> {
    /// How the tree can be changed now.
    fn open_hands(&self) -> Option<&Hands<S>> {
        self.hands.as_ref().filter(|hands| !hands.locked)
    }

    pub(super) fn tree_key(&self) -> String {
        format!("{}/tree", self.key)
    }

    fn document<'s>(&self, s: &'s S) -> &'s JsonDocument {
        (self.get)(s).tree.document()
    }

    fn keep_focus(&self, tx: &mut Tx) {
        let ring = tx.by_keys();
        tx.focus(self.tree_key(), ring);
    }

    /// Gives the focus to the tree, unless a button that was pressed with a key can be pressed again.
    fn give_focus(&self, part: Option<&str>, stays: bool, tx: &mut Tx) {
        let button = part.map(|part| format!("{}/{part}", self.key));
        let here = button.is_some() && tx.focused() == button.as_deref();
        if !(here && stays && tx.by_keys()) {
            self.keep_focus(tx);
        }
    }

    /// Lets the host take an edit. Whether its state holds the result then.
    fn report(&self, s: &mut S, edit: &JsonEdit, said: &str, tx: &mut Tx) -> bool {
        let Some(hands) = self.open_hands() else {
            return false;
        };
        (hands.send)(s, JsonTreeEvent::Edit(edit.clone()), tx);
        if self.document(s).source() != edit.document().source() {
            return false;
        }
        (self.get_mut)(s).tree.reveal(edit.value());
        tx.announce(said.to_owned(), LiveRegion::Polite);
        true
    }

    /// Makes a change. The value to go to, if the host took it.
    fn change(&self, s: &mut S, change: &JsonChange, said: &str, tx: &mut Tx) -> Option<usize> {
        let state = (self.get)(s);
        match state.tree.document().change(change, &state.limits) {
            Ok(edit) => {
                let held = self.report(s, &edit, said, tx);
                if held {
                    self.show(s, tx);
                }
                held.then(|| edit.value())
            }
            Err(JsonRefusal::Limit(_)) => {
                (self.get_mut)(s).note = Some(Note::TooLarge);
                None
            }
            Err(_) => None,
        }
    }

    /// The name that an entry gets in a list or an object it comes into.
    pub(super) fn name_in(&self, document: &JsonDocument, value: usize, holder: usize) -> String {
        let own = document.name(value).map(|name| name.into_owned());
        let new = || {
            self.hands
                .as_ref()
                .map(|hands| hands.words.new_name.clone())
        };
        let wanted = own.or_else(new).unwrap_or_default();
        document.free_name(holder, &wanted)
    }

    /// Does something to a value. `part` is the button that was pressed for it.
    pub(super) fn act(&self, s: &mut S, value: usize, deed: Deed, part: Option<&str>, tx: &mut Tx) {
        if !self.settle(s, tx) {
            return self.keep_focus(tx);
        }
        let Some(hands) = self.open_hands() else {
            return;
        };
        let words = Rc::clone(&hands.words);
        (self.get_mut)(s).note = None;
        let document = self.document(s);
        if !possible(document, value, deed) {
            return;
        }
        match deed {
            Deed::Name => return self.open(s, value, Part::Name, false, tx),
            Deed::Value => return self.edit_value(s, value, tx),
            Deed::Add | Deed::Inside | Deed::Below => {
                let inside = deed != Deed::Below && is_branch(document, value);
                return self.add(s, value, inside, &words, tx);
            }
            _ => {}
        }
        let (change, said) = match deed {
            Deed::Duplicate => {
                let (holder, place) = match (document.holder(value), document.place(value)) {
                    (Some(holder), Some(place)) => (holder, place + 1),
                    _ => return,
                };
                let name = self.name_in(document, value, holder);
                let text = document.raw(value).to_owned();
                let change = JsonChange::Add {
                    holder,
                    place,
                    name,
                    text,
                };
                (change, &words.added)
            }
            Deed::Kind(kind) => (JsonChange::Kind { value, kind }, &words.changed),
            Deed::Remove => (JsonChange::Remove { value }, &words.removed),
            _ => {
                let Some((holder, place)) = way(document, value, deed) else {
                    return;
                };
                let name = self.name_in(document, value, holder);
                let change = JsonChange::Move {
                    value,
                    holder,
                    place,
                    name,
                };
                (change, &words.moved)
            }
        };
        self.change(s, &change, said, tx);
        let now = (self.get)(s).tree.current();
        let stays = possible(self.document(s), now, deed);
        self.give_focus(part, stays, tx);
    }

    /// Takes a dragged entry to another place.
    pub(super) fn drop_to(
        &self,
        s: &mut S,
        value: usize,
        (holder, place): (usize, usize),
        tx: &mut Tx,
    ) {
        let Some(hands) = self.open_hands() else {
            return;
        };
        let said = hands.words.moved.clone();
        // The value has its number still, because a field changes no order.
        if !self.settle(s, tx) {
            return self.keep_focus(tx);
        }
        let name = self.name_in(self.document(s), value, holder);
        let change = JsonChange::Move {
            value,
            holder,
            place,
            name,
        };
        self.change(s, &change, &said, tx);
        self.keep_focus(tx);
    }

    /// Adds an entry with an empty text, and opens the field for what comes first.
    fn add(&self, s: &mut S, value: usize, inside: bool, words: &JsonEditMessages, tx: &mut Tx) {
        let document = self.document(s);
        let (holder, place) = if inside {
            (value, document.count(value))
        } else {
            match (document.holder(value), document.place(value)) {
                (Some(holder), Some(place)) => (holder, place + 1),
                _ => return,
            }
        };
        let change = JsonChange::Add {
            holder,
            place,
            name: document.free_name(holder, &words.new_name),
            text: quote(""),
        };
        let named = document.kind(holder) == Some(JsonKind::Object);
        match self.change(s, &change, &words.added, tx) {
            Some(new) if named => self.open(s, new, Part::Name, true, tx),
            Some(new) => self.open(s, new, Part::Value, false, tx),
            None => self.keep_focus(tx),
        }
    }

    /// Changes a value the way that fits its kind.
    pub(super) fn edit_value(&self, s: &mut S, value: usize, tx: &mut Tx) {
        let Some(hands) = self.open_hands() else {
            return;
        };
        let document = self.document(s);
        match document.kind(value) {
            Some(JsonKind::Text | JsonKind::Number) => self.open(s, value, Part::Value, false, tx),
            Some(JsonKind::Bool) => {
                let text = (document.raw(value) != "true").to_string();
                let said = hands.words.changed.clone();
                self.change(s, &JsonChange::Value { value, text }, &said, tx);
                self.keep_focus(tx);
            }
            Some(JsonKind::Null) => self.menu_at_row(s, value, tx),
            _ => {}
        }
    }

    /// Opens the field for a name or a value, or the dialog for what has no room in a row.
    fn open(&self, s: &mut S, value: usize, part: Part, fresh: bool, tx: &mut Tx) {
        let document = self.document(s);
        let content = match (part, document.kind(value)) {
            (Part::Name, _) => match document.name(value) {
                Some(name) => name.into_owned(),
                None => return,
            },
            (Part::Value, Some(JsonKind::Text)) => document.shown(value).into_owned(),
            (Part::Value, _) => document.raw(value).to_owned(),
        };
        let state = (self.get_mut)(s);
        if content.len() > BYTES || slow_code(&content) {
            state.note = Some(Note::OnlySource);
            self.keep_focus(tx);
            return;
        }
        let long = content.chars().nth(LETTERS).is_some() || content.contains(char::is_control);
        let mut edit = TextEdit::new(content);
        edit.set_selection(0, edit.text.len());
        edit.focused = true;
        state.tree.reveal(value);
        state.fields += 1;
        state.field = Some(Field {
            id: state.fields,
            value,
            part,
            first: edit.text.clone(),
            edit,
            long,
            fresh,
            wrong: false,
            shut: Arc::new(AtomicBool::new(false)),
        });
        self.show(s, tx);
    }

    /// The change that a field stands for, or what is wrong with it.
    fn wish(&self, s: &S, field: &Field) -> Result<JsonEdit, JsonRefusal> {
        let (value, content) = (field.value, &field.edit.text);
        let state = (self.get)(s);
        let document = state.tree.document();
        let change = match (field.part, document.kind(value)) {
            (Part::Name, _) => JsonChange::Name {
                value,
                name: content.to_string(),
            },
            (Part::Value, Some(JsonKind::Number)) => {
                if !is_number(content) {
                    return Err(JsonRefusal::Syntax);
                }
                JsonChange::Value {
                    value,
                    text: content.to_string(),
                }
            }
            (Part::Value, _) => JsonChange::Value {
                value,
                text: quote(content),
            },
        };
        if content.len() > BYTES {
            return Err(JsonRefusal::Limit("bytes"));
        }
        document.change(&change, &state.limits)
    }

    /// Takes what the open field holds. What is not allowed keeps it open.
    pub(super) fn commit(&self, s: &mut S, tx: &mut Tx) {
        let Some(mut field) = (self.get_mut)(s).take_field() else {
            return;
        };
        let wish = if field.edit.text == field.first {
            Err(JsonRefusal::Same)
        } else {
            self.wish(s, &field)
        };
        let note = match &wish {
            Err(JsonRefusal::Syntax) => Some(Note::BadNumber),
            Err(JsonRefusal::Taken) => Some(Note::NameTaken),
            Err(JsonRefusal::Limit(_)) => Some(Note::TooLarge),
            _ => None,
        };
        let state = (self.get_mut)(s);
        state.note = note;
        if note.is_some() {
            field.wrong = true;
            state.field = Some(field);
            return;
        }
        let held = match &wish {
            Ok(edit) => self.changed(s, edit, tx),
            Err(_) => true,
        };
        if held {
            self.show(s, tx);
        }
        if held && field.fresh {
            self.open(s, field.value, Part::Value, false, tx);
        } else {
            self.keep_focus(tx);
        }
    }

    fn changed(&self, s: &mut S, edit: &JsonEdit, tx: &mut Tx) -> bool {
        let Some(hands) = self.open_hands() else {
            return false;
        };
        let said = hands.words.changed.clone();
        self.report(s, edit, &said, tx)
    }

    /// The focus went elsewhere: takes what this field in a row holds, if that is allowed.
    pub(super) fn leave(&self, s: &mut S, id: u64, tx: &mut Tx) {
        if (self.get)(s).field.as_ref().is_some_and(|f| f.id == id) {
            self.settle(s, tx);
        }
    }

    /// Takes what the open field in a row holds, if that is allowed, before something else is done. The
    /// focus can go later than that, or not at all while the field is out of view. Whether the values are
    /// still where they were; the current row can be another one.
    pub(super) fn settle(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if state.open_field().is_none_or(|field| field.long) {
            return true;
        }
        let Some(field) = state.take_field() else {
            return true;
        };
        state.note = None;
        let before = state.tree.shared();
        if field.edit.text != field.first
            && let Ok(edit) = self.wish(s, &field)
            && !self.changed(s, &edit, tx)
        {
            return before.source() == self.document(s).source();
        }
        true
    }

    /// Closes the field without a change.
    pub(super) fn cancel(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        (state.field, state.note) = (None, None);
        self.keep_focus(tx);
    }

    /// How many steps there are to undo and redo.
    pub(super) fn steps(&self, s: &S) -> [usize; 2] {
        let host = self.hands.as_ref().and_then(|hands| hands.steps);
        host.unwrap_or_else(|| (self.get)(s).steps())
    }

    /// Lets the host go one step through the history.
    pub(super) fn go_back(&self, s: &mut S, back: Back, part: Option<&str>, tx: &mut Tx) {
        self.settle(s, tx);
        let Some(hands) = self.open_hands() else {
            return;
        };
        let [undo, redo] = self.steps(s);
        let (event, left) = match back {
            Back::Undo => (JsonTreeEvent::Undo, undo),
            Back::Redo => (JsonTreeEvent::Redo, redo),
        };
        if left == 0 {
            return;
        }
        (self.get_mut)(s).note = None;
        let before = (self.get)(s).tree.shared();
        (hands.send)(s, event, tx);
        if before.source() != self.document(s).source() {
            tx.announce(hands.words.changed.clone(), LiveRegion::Polite);
            self.show(s, tx);
        }
        self.give_focus(part, left > 1, tx);
    }

    /// Opens the menu of a row, which becomes the current one.
    pub(super) fn open_menu(&self, s: &mut S, value: usize, at: PointerPress, tx: &mut Tx) {
        if !self.settle(s, tx) {
            return;
        }
        let state = (self.get_mut)(s);
        state.note = None;
        state.tree.reveal(value);
        state.menu = Some(Opened {
            value,
            at,
            kinds: false,
        });
    }

    /// Opens the menu of a row below its left end.
    fn menu_at_row(&self, s: &mut S, value: usize, tx: &mut Tx) {
        (self.get_mut)(s).tree.reveal(value);
        self.show(s, tx);
        let (link, name) = (self.clone(), format!("{}/name/{value}", self.key));
        tx.read_elements(move |s: &mut S, all, tx: &mut Tx| {
            let named = all.iter().find(|e| e.key.as_deref() == Some(&*name));
            if let Some(found) = named {
                let [x, y, _, high] = found.rect;
                link.open_menu(s, value, PointerPress { x, y: y + high }, tx);
            }
        });
    }

    /// Two presses on a row change its name or its value, whichever is under the pointer.
    pub(super) fn press_twice(&self, s: &mut S, value: usize, tx: &mut Tx) {
        let Some(at) = tx.press_point().map(|point| point.window()) else {
            return;
        };
        if self.open_hands().is_none() || (self.get)(s).open_field().is_some() {
            return;
        }
        let link = self.clone();
        tx.read_elements(move |s: &mut S, all, tx: &mut Tx| {
            let left = |part: &str| {
                let key = format!("{}/{part}/{value}", link.key);
                let found = all.iter().find(|e| e.key.as_deref() == Some(&*key));
                found.map(|e| [e.rect[0], e.rect[0] + e.rect[2]])
            };
            let (name, text) = (left("name"), left("text"));
            if name.is_some_and(|[from, to]| (from..=to).contains(&at.x)) {
                link.act(s, value, Deed::Name, None, tx);
            } else if text.is_some_and(|[from, _]| at.x >= from) {
                link.edit_value(s, value, tx);
            }
        });
    }

    /// A key that changes the data. Whether the tree took it.
    pub(super) fn edit_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        if self.hands.is_none() {
            return false;
        }
        let mods = event.mods;
        let command = mods.cmd || mods.ctrl;
        let letter = match &event.key {
            Key::Text(text) if command && !mods.alt => text.to_lowercase(),
            _ => String::new(),
        };
        let value = (self.get)(s).tree.current();
        let back = match (letter.as_str(), mods.shift) {
            ("z", false) => Some(Back::Undo),
            ("z", true) | ("y", false) => Some(Back::Redo),
            _ => None,
        };
        if let Some(back) = back {
            self.go_back(s, back, None, tx);
            return true;
        }
        let plain = !command && !mods.alt && !mods.shift;
        let deed = match &event.key {
            _ if letter == "d" && !mods.shift => Deed::Duplicate,
            Key::Enter if command && !mods.alt && !mods.shift => Deed::Add,
            Key::Insert if plain => Deed::Add,
            Key::Function(2) if plain => Deed::Name,
            Key::Delete | Key::Backspace if plain => Deed::Remove,
            Key::Up if mods.alt && !command && !mods.shift => Deed::Up,
            Key::Down if mods.alt && !command && !mods.shift => Deed::Down,
            Key::Left if mods.alt && !command && !mods.shift => Deed::Out,
            Key::Right if mods.alt && !command && !mods.shift => Deed::In,
            Key::Enter if plain && !is_branch(self.document(s), value) => {
                self.edit_value(s, value, tx);
                return true;
            }
            _ => return false,
        };
        self.act(s, value, deed, None, tx);
        true
    }
}
