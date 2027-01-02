//! `TransferList`: two lists and the buttons that move items between them (`advanced-inputs`).

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, LiveRegion, ScrollSpec, TextEdit, Tx, TxHandler, col, icon, row,
    text,
};
use rune_kit::{Button, Kit, TextInput};

use super::field_frame::{Frame, frame_setters};
use crate::model::form::{Cursor, Side, TransferEvent, TransferState};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// The rows that a list shows at once; a count, not a size.
const ROWS_SHOWN: f32 = 8.0;
/// The rows that PageUp and PageDown move by.
const PAGE: isize = 8;

/// The search texts of the two lists. The host keeps them next to its [`TransferState`]. Their
/// debug output does not contain the texts.
#[derive(Clone, Default)]
pub struct TransferEdits {
    source: TextEdit,
    chosen: TextEdit,
    /// The list that has the focus.
    focus: Option<Side>,
}

impl fmt::Debug for TransferEdits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransferEdits").finish_non_exhaustive()
    }
}

impl TransferEdits {
    fn of(&self, side: Side) -> &TextEdit {
        match side {
            Side::Source => &self.source,
            Side::Chosen => &self.chosen,
        }
    }

    fn of_mut(&mut self, side: Side) -> &mut TextEdit {
        match side {
            Side::Source => &mut self.source,
            Side::Chosen => &mut self.chosen,
        }
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, TransferEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
struct Link<S> {
    key: Rc<str>,
    state: fn(&S) -> &TransferState,
    edits: fn(&S) -> &TransferEdits,
    edits_mut: fn(&mut S) -> &mut TransferEdits,
    emit: Option<Handler<S>>,
    moved: Rc<str>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            moved: Rc::clone(&self.moved),
            ..*self
        }
    }
}

fn side_key(key: &str, side: Side) -> String {
    match side {
        Side::Source => format!("{key}/source"),
        Side::Chosen => format!("{key}/chosen"),
    }
}

fn row_key(key: &str, state: &TransferState, side: Side, at: usize) -> String {
    let list = side_key(key, side);
    match state.item(side, at) {
        Some(item) => format!("{list}/item/{}", item.id.key_part()),
        None => format!("{list}/gone/{at}"),
    }
}

impl<S: 'static> Link<S> {
    fn report(&self, s: &mut S, event: TransferEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Reports a move and says how many items are chosen now.
    fn move_items(&self, s: &mut S, event: TransferEvent, tx: &mut Tx) {
        let before = (self.state)(s).len(Side::Chosen);
        self.report(s, event, tx);
        let state = (self.state)(s);
        if state.len(Side::Chosen) != before {
            let count = state.chosen().len().to_string();
            let said = fill(&self.moved, &[("count", &count)]);
            tx.announce(said, LiveRegion::Polite);
        }
    }

    /// The keys of one list. `true` if the key was one of them.
    fn key(&self, s: &mut S, side: Side, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if event.is_command('a') {
            let state = (self.state)(s);
            if state.marked_shown(side) < state.movable_shown(side) {
                self.report(s, TransferEvent::MarkedAll(side), tx);
            }
            return true;
        }
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.state)(s);
        let current = state.item(side, state.cursor(side)).map(|i| i.id.clone());
        let to = match &event.key {
            Key::Up => Cursor::By(-1),
            Key::Down => Cursor::By(1),
            Key::PageUp => Cursor::By(-PAGE),
            Key::PageDown => Cursor::By(PAGE),
            Key::Home => Cursor::First,
            Key::End => Cursor::Last,
            Key::Text(t) if t == " " => {
                let movable = current.filter(|_| state.movable_shown(side) > 0);
                if let Some(id) = movable {
                    self.report(s, TransferEvent::Toggled(side, id), tx);
                }
                return true;
            }
            Key::Enter => {
                if state.marked_shown(side) > 0 {
                    self.move_items(s, TransferEvent::MoveMarked(side), tx);
                } else if let Some(id) = current {
                    self.move_items(s, TransferEvent::Move(side, id), tx);
                }
                return true;
            }
            _ => return false,
        };
        self.cursor(s, side, to, tx);
        true
    }

    fn cursor(&self, s: &mut S, side: Side, to: Cursor, tx: &mut Tx) {
        let state = (self.state)(s);
        let (at, last) = (state.cursor(side), state.len(side).saturating_sub(1));
        let next = match to {
            Cursor::By(by) => at.saturating_add_signed(by).min(last),
            Cursor::First => 0,
            Cursor::Last => last,
        };
        if next == at {
            return;
        }
        self.report(s, TransferEvent::Cursor(side, to), tx);
        let state = (self.state)(s);
        let list = format!("{}/list", side_key(&self.key, side));
        let row = row_key(&self.key, state, side, state.cursor(side));
        tx.scroll_into_view_in(list, row);
    }
}

/// Two lists with a search each. Arrow keys move in a list, Space marks, Enter moves.
///
/// ```
/// # use rune_kit_extended::model::form::{TransferItem, TransferState};
/// # use rune_kit_extended::view::patterns::{TransferEdits, TransferList};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     team: TransferState,
///     edits: TransferEdits,
/// }
/// let items = vec![TransferItem::new("anna", "Anna")];
/// let app = App { team: TransferState::new(items)?, edits: TransferEdits::default() };
/// let element = TransferList::new(
///     "team",
///     "Team",
///     |app: &App| &app.team,
///     |app: &App| &app.edits,
///     |app: &mut App| &mut app.edits,
/// )
/// .on_event(|app, event, _| {
///     let _changed = app.team.apply(&event);
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct TransferList<S> {
    frame: Frame,
    state: fn(&S) -> &TransferState,
    edits: fn(&S) -> &TransferEdits,
    edits_mut: fn(&mut S) -> &mut TransferEdits,
    emit: Option<Handler<S>>,
}

impl<S: 'static> TransferList<S> {
    /// The lists of the host's state.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &TransferState,
        edits: fn(&S) -> &TransferEdits,
        edits_mut: fn(&mut S) -> &mut TransferEdits,
    ) -> TransferList<S> {
        TransferList {
            frame: Frame::new(key, label),
            state,
            edits,
            edits_mut,
            emit: None,
        }
    }

    frame_setters!();

    /// Reports what the user does. The host applies it with [`TransferState::apply`]. Without it
    /// the lists are disabled.
    pub fn on_event(mut self, f: impl Fn(&mut S, TransferEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let link = Link {
            key: self.frame.key.as_str().into(),
            state: self.state,
            edits: self.edits,
            edits_mut: self.edits_mut,
            emit: self.emit.filter(|_| !self.frame.disabled),
            moved: messages.transfer_moved.as_str().into(),
        };
        let space = measures(kit).space;
        let lists = row()
            .w_full()
            // In a narrow width the lists stand below each other, the buttons between them.
            .flex_wrap()
            .gap(space.related)
            .items_center()
            .child(pane(s, kit, &messages, &link, Side::Source))
            .child(buttons(s, kit, &messages, &link))
            .child(pane(s, kit, &messages, &link, Side::Chosen));
        let group = lists.role("group").label(self.frame.shown_label(&messages));
        self.frame.wrap(kit, &messages, None, group)
    }
}

/// One list with its heading and search.
fn pane<S: 'static>(s: &S, kit: &Kit, messages: &Messages, link: &Link<S>, side: Side) -> El {
    let space = measures(kit).space;
    let state = (link.state)(s);
    let name = match side {
        Side::Source => &messages.transfer_source,
        Side::Chosen => &messages.transfer_chosen,
    };
    let count = state.len(side).to_string();
    let heading = fill(
        &messages.transfer_heading,
        &[("list", name), ("count", &count)],
    );
    let search = fill(&messages.transfer_search, &[("list", name)]);
    let key = side_key(&link.key, side);
    let input = TextInput::new((link.edits)(s).of(side))
        .width(None)
        .leading_icon(kit.glyph.search)
        .label(search.clone())
        .placeholder(search);
    let input = if link.emit.is_some() {
        let (edits, changes) = (link.edits_mut, link.clone());
        input
            .on_edit(move |s: &mut S| edits(s).of_mut(side))
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let query = edits(s).of_mut(side).text.clone();
                changes.report(s, TransferEvent::Searched(side, query), tx);
                let list = format!("{}/list", side_key(&changes.key, side));
                tx.scroll_to_instant(list, 0.0, 0.0);
            })
    } else {
        input.disabled(true)
    };
    col()
        .grow(1.0)
        .flex_basis(PANE)
        .shrink()
        .min_w(0.0)
        .gap(space.control)
        .child(
            text(heading)
                .readable(kit)
                .key(format!("{key}/heading"))
                .font(caption(kit))
                .color(kit.c.text_muted),
        )
        .child(input.build(kit).key(format!("{key}/search")))
        .child(list(s, kit, link, side, name))
}

/// The least width of a list that stands beside the other.
const PANE: f32 = 180.0;

/// The list box, of which only the rows in view are built.
fn list<S: 'static>(s: &S, kit: &Kit, link: &Link<S>, side: Side, name: &str) -> El {
    let layout = measures(kit);
    let state = (link.state)(s);
    let height = layout.size.row;
    let count = state.len(side);
    let (keys, rows) = (link.clone(), link.clone());
    let kit_of_rows = kit.clone();
    let get = link.state;
    // Rows in view are built from the state of the window's host, which a story does not have. What
    // fits without scrolling and takes no input needs no such rows.
    let whole = link.emit.is_none() && count as f32 <= ROWS_SHOWN;
    let lines = col().w_full();
    let lines = if whole {
        lines.children((0..count).map(|at| line(s, kit, link, side, at).h(height)))
    } else {
        lines.growth(GrowthSpec::default()).virtual_rows(
            count,
            height,
            move |s: &S, at| row_key(&keys.key, get(s), side, at).into(),
            move |s: &S, at| line(s, &kit_of_rows, &rows, side, at).h(height),
        )
    };
    let key = side_key(&link.key, side);
    let cursor = (count > 0).then(|| row_key(&link.key, state, side, state.cursor(side)));
    let mut list = col()
        .key(format!("{key}/list"))
        .role("listbox")
        .label(name.to_string())
        .multiselectable(true)
        .h(ROWS_SHOWN * height)
        .self_stretch()
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(lines);
    if link.emit.is_some() {
        let keys = link.clone();
        let edits_mut = link.edits_mut;
        list = list
            .focusable(true)
            .active_descendant(cursor.unwrap_or_default())
            .on_key(move |s: &mut S, event, tx| keys.key(s, side, event, tx))
            .on_focus_change(move |s: &mut S, focused, _| {
                let held = &mut (edits_mut)(s).focus;
                if focused {
                    *held = Some(side);
                } else if *held == Some(side) {
                    *held = None;
                }
            });
    } else {
        list = list.disabled(true);
    }
    list
}

fn line<S: 'static>(s: &S, kit: &Kit, link: &Link<S>, side: Side, at: usize) -> El {
    let layout = measures(kit);
    let state = (link.state)(s);
    let Some(item) = state.item(side, at) else {
        return col();
    };
    let marked = state.is_marked(side, &item.id);
    let ink = if item.disabled {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let mut sign = row().w(layout.icon.regular).h(layout.icon.regular);
    if marked {
        sign = sign.child(icon(kit.glyph.check, layout.icon.regular).color(kit.c.icon_accent));
    }
    let mut line = row()
        .key(row_key(&link.key, state, side, at))
        .role("option")
        .label(item.label.clone())
        .checked(marked)
        .position_in_set(at + 1, state.len(side))
        .disabled(item.disabled)
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .focusable(false)
        .preserve_focus_on_press(true)
        .child(sign)
        .child(
            text(item.label.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(ink),
        );
    if marked {
        line = line.fill(kit.c.hover);
    }
    // Only the list with the focus shows where its keys act.
    if at == state.cursor(side) && (link.edits)(s).focus == Some(side) {
        line = line.border(layout.shape.line, kit.c.icon_accent);
    }
    if link.emit.is_some() && !item.disabled {
        let (link, id) = (link.clone(), item.id.clone());
        line = line.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            tx.focus(format!("{}/list", side_key(&link.key, side)), false);
            link.report(s, TransferEvent::Toggled(side, id.clone()), tx);
        }));
    }
    line
}

/// The four buttons between the lists.
fn buttons<S: 'static>(s: &S, kit: &Kit, messages: &Messages, link: &Link<S>) -> El {
    let state = (link.state)(s);
    let button = |name: &str, label: &str, count: usize, event: TransferEvent| {
        let button = Button::new(label.to_string()).press_on_return(true);
        let button = if count > 0 && link.emit.is_some() {
            let link = link.clone();
            button.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                link.move_items(s, event.clone(), tx);
            }))
        } else {
            button.disabled(true)
        };
        button.build(kit).key(format!("{}/{name}", link.key))
    };
    let (from, back) = (Side::Source, Side::Chosen);
    col()
        .gap(measures(kit).space.related)
        .items_stretch()
        .child(button(
            "add",
            &messages.transfer_add,
            state.marked_shown(from),
            TransferEvent::MoveMarked(from),
        ))
        .child(button(
            "add-all",
            &messages.transfer_add_all,
            state.movable_shown(from),
            TransferEvent::MoveAll(from),
        ))
        .child(button(
            "remove",
            &messages.transfer_remove,
            state.marked_shown(back),
            TransferEvent::MoveMarked(back),
        ))
        .child(button(
            "remove-all",
            &messages.transfer_remove_all,
            state.movable_shown(back),
            TransferEvent::MoveAll(back),
        ))
}

/// The story: one item marked and one chosen.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_transfer(kit: &Kit) -> El {
    use crate::model::base::Id;
    use crate::model::form::TransferItem;

    struct Story {
        state: TransferState,
        edits: TransferEdits,
    }
    let items = ["Anna", "Bo", "Cy", "Dee"].map(|n| TransferItem::new(n, n));
    let state = TransferState::new(items.into()).and_then(|s| s.with_chosen(&[Id::new("Cy")]));
    let Ok(mut state) = state else {
        return col();
    };
    state.apply(&TransferEvent::Toggled(Side::Source, Id::new("Bo")));
    let story = Story {
        state,
        edits: TransferEdits::default(),
    };
    TransferList::new(
        "transfer",
        "Team",
        |s: &Story| &s.state,
        |s: &Story| &s.edits,
        |s: &mut Story| &mut s.edits,
    )
    .build(&story, kit)
    .inert()
}
