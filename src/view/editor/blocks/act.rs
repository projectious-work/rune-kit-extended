//! How the controls reach the host, and what the user can do.

use std::rc::Rc;

use rune::edit::Mark;
use rune::{TextEdit, Tx, TxHandler};

use super::choice::Entry;
use super::field::Field;
use super::state::{BlockEditorState, Typed};
use super::view::BlockEditorEvent;
use crate::model::base::Id;
use crate::model::editor::{
    BlockDocument, BlockId, BlockKind, BlockPlace, RichText, StyledRange, TextStyle,
};
use crate::view::document::LinkTarget;

type Handler<S> = Rc<dyn Fn(&mut S, BlockEditorEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) state: fn(&S) -> &BlockEditorState,
    pub(super) state_mut: fn(&mut S) -> &mut BlockEditorState,
    pub(super) emit: Option<Handler<S>>,
    pub(super) schemes: Rc<[String]>,
    /// Whether the host gives pictures, and whether it knows names.
    pub(super) images: bool,
    pub(super) mentions: bool,
    /// A picture for a story: it shows every control, and none does anything.
    pub(super) still: bool,
    /// Whether the user may comment.
    pub(super) comments: bool,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            state: self.state,
            state_mut: self.state_mut,
            emit: self.emit.clone(),
            schemes: Rc::clone(&self.schemes),
            images: self.images,
            mentions: self.mentions,
            still: self.still,
            comments: self.comments,
        }
    }
}

impl<S: 'static> Link<S> {
    /// Whether the document can be changed, or looks so.
    pub(super) fn writes(&self) -> bool {
        self.still || self.emit.is_some()
    }

    /// What a control does. The gallery of a story has a state of another type, which a handler for
    /// `S` would not take.
    pub(super) fn press(&self, f: impl Fn(&mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            TxHandler::any(|_| {})
        } else {
            TxHandler::new(f)
        }
    }

    pub(super) fn emit(&self, s: &mut S, event: BlockEditorEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Changes the blocks and puts the caret where the change says; `false` if there was nothing to
    /// do.
    pub(super) fn act(
        &self,
        s: &mut S,
        tx: &mut Tx,
        change: impl FnOnce(&mut BlockDocument) -> Option<BlockPlace>,
    ) -> bool {
        let state = (self.state_mut)(s);
        let Some(place) = state.act(change) else {
            return false;
        };
        let waited = state.close_choice();
        state.go(place, tx);
        self.cancel(s, waited, tx);
        self.emit(s, BlockEditorEvent::Changed, tx);
        true
    }

    /// As [`Link::act`], for what leaves the words alone: the caret stays in them. In a table it goes
    /// to the cell that the change says.
    pub(super) fn act_on(
        &self,
        s: &mut S,
        tx: &mut Tx,
        change: impl FnOnce(&mut BlockDocument) -> Option<BlockPlace>,
    ) -> bool {
        let before = (self.state)(s).place();
        self.act(s, tx, |document| {
            let place = change(document)?;
            let stays = |b: &BlockPlace| b.block == place.block && place.cell.is_none();
            Some(before.filter(stays).unwrap_or(place))
        })
    }

    /// Undoes, or does again.
    pub(super) fn step(&self, s: &mut S, back: bool, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let before = state.version;
        let place = state.step(back);
        if state.version == before {
            return;
        }
        let waited = state.close_choice();
        if let Some(place) = place {
            state.go(place, tx);
        }
        self.cancel(s, waited, tx);
        self.emit(s, BlockEditorEvent::Changed, tx);
    }

    pub(super) fn comment(&self, s: &mut S, tx: &mut Tx) {
        if let Some(place) = (self.state)(s).selected_place() {
            for edit in (self.state_mut)(s).fields.values_mut() {
                edit.focused = false;
            }
            self.emit(s, BlockEditorEvent::CommentWanted(place), tx);
        }
    }

    pub(super) fn save(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        if self.emit.is_none() || !state.can_save() {
            return;
        }
        let document = state.document.clone();
        let (request, replaced) = state.save();
        self.cancel(s, replaced, tx);
        self.emit(s, BlockEditorEvent::Save { request, document }, tx);
    }

    fn cancel(&self, s: &mut S, request: Option<crate::model::base::RequestId>, tx: &mut Tx) {
        if let Some(request) = request {
            self.emit(s, BlockEditorEvent::Cancelled(request), tx);
        }
    }

    /// The user typed, pasted or dropped something in a field.
    pub(super) fn typed(&self, s: &mut S, field: Field, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        state.active = Some(field);
        match state.typed(field) {
            Typed::Same => return,
            Typed::Blocks(place) => {
                state.go(place, tx);
            }
            Typed::Text => {
                if let Some(place) = state.shortcut(field) {
                    state.go(place, tx);
                } else {
                    let spot = tx.input_caret(&field.key(&state.key));
                    state.look_for_sign(field, spot, self.mentions);
                }
            }
        }
        self.emit(s, BlockEditorEvent::Changed, tx);
        self.follow_choice(s, tx);
    }

    /// The caret moved.
    pub(super) fn moved(&self, s: &mut S, field: Field, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        state.active = Some(field);
        let reached = state.reached();
        if state.choice.is_some() && state.query().is_none() {
            self.follow_choice(s, tx);
        }
        if let Some(id) = reached {
            self.emit(s, BlockEditorEvent::PlaceReached(id), tx);
        }
        self.told(s, tx);
    }

    /// Reports where the user is, if there are others to know it.
    pub(super) fn told(&self, s: &mut S, tx: &mut Tx) {
        if (self.state)(s).shared.is_some() {
            self.emit(s, BlockEditorEvent::Moved, tx);
        }
    }

    /// Closes the list if the caret left its word, or asks the host for the names of the new word.
    fn follow_choice(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let Some(choice) = state.choice else {
            return;
        };
        let Some(query) = state.query() else {
            let waited = state.close_choice();
            return self.cancel(s, waited, tx);
        };
        if let Some(choice) = &mut state.choice {
            choice.active = 0;
        }
        if choice.mentions {
            let (request, replaced) = state.ask();
            self.cancel(s, replaced, tx);
            self.emit(s, BlockEditorEvent::MentionsWanted { request, query }, tx);
        }
    }

    pub(super) fn close_choice(&self, s: &mut S, tx: &mut Tx) {
        let waited = (self.state_mut)(s).close_choice();
        self.cancel(s, waited, tx);
    }

    /// Takes an entry of the open list: it comes in place of the sign and what stands behind it.
    pub(super) fn choose(&self, s: &mut S, entry: Entry, tx: &mut Tx) {
        let state = (self.state)(s);
        let (Some(choice), Some(query)) = (state.choice, state.query()) else {
            return;
        };
        let field = choice.field;
        let range = choice.start..choice.start + 1 + query.len();
        let kind = match entry {
            Entry::Kind(kind) => kind,
            Entry::Name(name) => {
                let label = RichText::new(format!("@{}", name.name)).one_line();
                let mention = mention(&label, name.id);
                self.act(s, tx, |document| {
                    replace(document, field, &range, &mention, " ")
                });
                return;
            }
            Entry::Mention => {
                let sign = RichText::new("@");
                if self.act(s, tx, |document| {
                    replace(document, field, &range, &sign, "")
                }) {
                    let spot = choice.spot;
                    (self.state_mut)(s).look_for_sign(field, spot, true);
                    self.follow_choice(s, tx);
                }
                return;
            }
        };
        let picture = matches!(kind, BlockKind::Image { .. });
        let done = self.act(s, tx, |document| {
            let place = replace(document, field, &range, &RichText::default(), "")?;
            let there = document.get(field.block)?.kind == kind;
            let new = document.set_kind(field.block, kind);
            match new {
                Some(new) if new.block != field.block || new.cell.is_some() => Some(new),
                _ if there || new.is_some() => Some(place),
                _ => None,
            }
        });
        if done && picture {
            self.want_image(s, tx);
        }
    }

    /// Asks the host for the picture of the block with the caret.
    pub(super) fn want_image(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let Some(block) = state.active() else {
            return;
        };
        let (request, replaced) = state.want_image(block);
        self.cancel(s, replaced, tx);
        self.emit(s, BlockEditorEvent::ImageWanted(request), tx);
    }

    /// Puts a block of a kind where the caret is.
    pub(super) fn insert(&self, s: &mut S, kind: BlockKind, tx: &mut Tx) {
        let Some(block) = (self.state)(s).active() else {
            return;
        };
        let picture = matches!(kind, BlockKind::Image { .. });
        let done = self.act(s, tx, |document| document.set_kind(block, kind));
        if done && picture {
            self.want_image(s, tx);
        }
    }

    /// Gives the selected words a format, or takes it from them.
    pub(super) fn mark(&self, s: &mut S, mark: Mark, tx: &mut Tx) {
        self.edit(s, tx, |edit| edit.toggle_mark(mark));
    }

    /// Changes the field with the caret.
    fn edit(&self, s: &mut S, tx: &mut Tx, change: impl FnOnce(&mut TextEdit)) {
        let state = (self.state_mut)(s);
        let Some(field) = state.active else { return };
        let Some(edit) = state.fields.get_mut(&field).filter(|e| e.is_rich()) else {
            return;
        };
        change(edit);
        if matches!(state.typed(field), Typed::Text) {
            self.emit(s, BlockEditorEvent::Changed, tx);
        }
    }

    /// Writes letters at the caret, as if the user typed them.
    pub(super) fn write(&self, s: &mut S, field: Field, words: &str, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        if let Some(edit) = state.fields.get_mut(&field) {
            edit.insert(words);
        }
        if matches!(state.typed_as(field, true), Typed::Text) {
            self.emit(s, BlockEditorEvent::Changed, tx);
        }
    }

    /// Writes an `@` at the caret and opens the list of names, behind a space if it needs one.
    pub(super) fn write_sign(&self, s: &mut S, field: Field, tx: &mut Tx) {
        let state = (self.state)(s);
        let Some(edit) = state.fields.get(&field).filter(|e| e.is_rich()) else {
            return;
        };
        let before = edit.text[..edit.range().0].chars().next_back();
        let sign = if before.is_some_and(|c| !c.is_whitespace()) {
            " @"
        } else {
            "@"
        };
        self.close_choice(s, tx);
        self.write(s, field, sign, tx);
        let spot = tx.input_caret(&field.key(&(self.state)(s).key));
        (self.state_mut)(s).look_for_sign(field, spot, true);
        self.follow_choice(s, tx);
    }

    /// Opens the box for the address of a link.
    pub(super) fn open_link(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let edit = state.active.and_then(|field| state.fields.get(&field));
        let Some(edit) = edit.filter(|e| e.is_rich()) else {
            return;
        };
        let address = edit.active_link().unwrap_or_default().to_owned();
        state.menu = None;
        state.link = Some((TextEdit::new(address), false));
        tx.focus(format!("{}/link-box/address", state.key), tx.by_keys());
    }

    /// Gives the selected words the address, or writes it where nothing is selected.
    pub(super) fn set_link(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state_mut)(s);
        let Some((typed, refused)) = &mut state.link else {
            return;
        };
        let address = typed.text.trim().to_owned();
        if address.is_empty() {
            return;
        }
        if LinkTarget::read(&address, &self.schemes).is_none() {
            *refused = true;
            return;
        }
        self.edit(s, tx, |edit| {
            let (from, to) = edit.range();
            if from == to && edit.active_link().is_none() {
                edit.insert(&address);
                edit.set_selection(from, from + address.len());
                edit.set_link(Some(&address));
                edit.set_selection(from + address.len(), from + address.len());
            } else {
                edit.set_link(Some(&address));
            }
        });
        self.close_link(s, tx);
    }

    pub(super) fn remove_link(&self, s: &mut S, tx: &mut Tx) {
        self.edit(s, tx, |edit| edit.set_link(None));
        self.close_link(s, tx);
    }

    /// Reports the address of the link at the caret.
    pub(super) fn follow_link(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.state)(s);
        let edit = state.active.and_then(|field| state.fields.get(&field));
        let address = edit.and_then(TextEdit::active_link).unwrap_or_default();
        let target = LinkTarget::read(address, &self.schemes);
        self.close_link(s, tx);
        if let Some(target) = target {
            self.emit(s, BlockEditorEvent::Link(target), tx);
        }
    }

    pub(super) fn close_link(&self, s: &mut S, tx: &mut Tx) {
        (self.state_mut)(s).link = None;
        self.refocus(s, tx);
    }

    /// Gives the focus back to the field with the caret.
    pub(super) fn refocus(&self, s: &S, tx: &mut Tx) {
        let state = (self.state)(s);
        if let Some(field) = state.active {
            tx.focus(field.key(&state.key), false);
        }
    }

    /// Ticks a task, or takes the tick away.
    pub(super) fn tick(&self, s: &mut S, block: BlockId, tx: &mut Tx) -> bool {
        let document = &(self.state)(s).document;
        let Some(BlockKind::Task(done)) = document.get(block).map(|b| b.kind.clone()) else {
            return false;
        };
        let state = (self.state_mut)(s);
        let place = state.place().filter(|p| p.block == block);
        // Whoever ticks with the pointer writes elsewhere; the caret stays there.
        let stays = place.or_else(|| state.place());
        let done = state.act(|document| {
            let new = document.set_kind(block, BlockKind::Task(!done))?;
            Some(stays.unwrap_or(new))
        });
        if done.is_some() {
            self.emit(s, BlockEditorEvent::Changed, tx);
        }
        done.is_some()
    }
}

/// The name of someone as a mention.
fn mention(label: &RichText, id: Id) -> RichText {
    let range = 0..label.text().len();
    let style = TextStyle::Mention(id);
    RichText::with_styles(label.text(), vec![StyledRange { range, style }])
}

/// Puts words and `after` in place of a part of a field; gives the place behind them.
pub(super) fn replace(
    document: &mut BlockDocument,
    field: Field,
    range: &std::ops::Range<usize>,
    words: &RichText,
    after: &str,
) -> Option<BlockPlace> {
    let block = document.get(field.block)?;
    let old = match (&block.kind, field.cell) {
        (BlockKind::Table(table), Some((row, column))) => table.cell(row, column)?,
        _ => &block.text,
    };
    let mut new = old.slice(0..range.start);
    new.push(words);
    new.push(&after.into());
    let at = new.text().len();
    new.push(&old.slice(range.end..old.text().len()));
    super::state::set_text(document, field, new);
    Some(field.at(at))
}
