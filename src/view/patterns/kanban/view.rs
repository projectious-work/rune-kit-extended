//! The elements of a board. Each column lists only the cards that are in view (`KAN-013`).

use crate::view::tokens::Readable;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Cursor, Drag, El, GrowthSpec, ScrollPos, ScrollSpec, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use super::input::{Act, Link};
use super::model::{BoardColumn, Geometry};
use super::parts::{self, Marks, Stand};
use super::state::{BoardEvent, BoardState, Notice};
use crate::model::base::{Id, effort};
use crate::view::messages::{Messages, SwimlaneMessages, fill};
use crate::view::patterns::{StatePanel, people};
use crate::view::tokens::{caption, measures};

/// Cards in columns. The host owns the board; the handler gets what the user did.
#[must_use = "build gives the element"]
pub struct KanbanBoard<S> {
    link: Link<S>,
}

impl<S: 'static> KanbanBoard<S> {
    /// The board of the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &BoardState,
        state_mut: fn(&mut S) -> &mut BoardState,
    ) -> KanbanBoard<S> {
        KanbanBoard {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
                editable: false,
                locked: Rc::default(),
                closed: Rc::default(),
                geometry: Geometry::default(),
                messages: Rc::default(),
                lanes: Rc::default(),
            },
        }
    }

    /// Lets the user move cards. Off unless set.
    pub fn editable(mut self, editable: bool) -> KanbanBoard<S> {
        self.link.editable = editable;
        self
    }

    /// The cards that cannot be moved.
    pub fn locked(mut self, ids: impl IntoIterator<Item = Id>) -> KanbanBoard<S> {
        self.link.locked = Rc::new(ids.into_iter().collect::<BTreeSet<_>>());
        self
    }

    /// The columns that take no card from another one; their own cards can leave them and change
    /// their order. A host whose answer depends on the card asks [`BoardState::holding`] which one
    /// the user moves. This is no authorization: the host checks each proposal.
    pub fn closed(mut self, columns: impl IntoIterator<Item = Id>) -> KanbanBoard<S> {
        self.link.closed = Rc::new(columns.into_iter().collect::<BTreeSet<_>>());
        self
    }

    /// Reports what the user did, once for each action.
    pub fn on_event(mut self, f: impl Fn(&mut S, BoardEvent, &mut Tx) + 'static) -> KanbanBoard<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element. It fills the room that it gets.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.geometry = parts::geometry(kit);
        self.link.messages = Rc::new(kit.ext::<Messages>().into_owned());
        self.link.lanes = Rc::new(kit.ext::<SwimlaneMessages>().into_owned());
        let state = (self.link.get)(s);
        let count = state.board.columns().len();
        self.link
            .geometry
            .fit(state.across[1], count, parts::COLUMNS);
        let toolbar = self.link.editable.then(|| self.toolbar(state, kit));
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(measures(kit).space.group)
            .children(toolbar)
            .children(self.notice(state, kit))
            .child(self.surface(state, kit))
    }

    /// The focusable area with the columns, which takes the keys and the drag.
    fn surface(&self, state: &BoardState, kit: &Kit) -> El {
        let board = &state.board;
        let messages = &self.link.messages;
        let mut summary = fill(
            &messages.kanban_summary,
            &[
                ("cards", &board.len().to_string()),
                ("columns", &board.columns().len().to_string()),
            ],
        );
        if !board.lanes().is_empty() {
            let lanes = board.lanes().len().to_string();
            let lanes = fill(&self.link.lanes.summary, &[("lanes", &lanes)]);
            summary = format!("{summary}, {lanes}");
        }
        let key = format!("{}/board", state.key);
        let surface = col()
            .key(key)
            .role("application")
            .label(messages.kanban_board.clone())
            .description(summary)
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch();
        if board.columns().is_empty() {
            let empty = StatePanel::empty(format!("{}/empty", state.key))
                .title(messages.kanban_no_columns.clone());
            return surface.child(empty.build(kit));
        }
        let (keys, drags, scrolls) = (self.link.clone(), self.link.clone(), self.link.clone());
        let columns: Vec<El> = if board.lanes().is_empty() {
            let columns = board.columns().iter().enumerate();
            let columns = columns.map(|(number, column)| self.column(state, kit, number, column));
            columns.collect()
        } else {
            vec![self.link.lanes(state, kit)]
        };
        let strip = row()
            .key(format!("{}/strip", state.key))
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .items_stretch()
            .gap(self.link.geometry.between)
            .scroll_x()
            .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                let across = &mut (scrolls.get_mut)(s).across;
                // Another width gives the columns another one (`KAN-063`).
                let same = (across[1] - at.viewport[0]).abs() < 0.5;
                *across = [at.offset[0], at.viewport[0]];
                if same {
                    tx.live_only();
                }
            })
            .children(columns);
        let selected = state.selected.as_ref();
        let selected = selected
            .filter(|id| !state.is_hidden(id))
            .map(|id| self.link.card_key(state, id));
        let mut surface = surface
            .focusable(true)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, tx))
            .child(strip);
        if let Some(selected) = selected {
            surface = surface.active_descendant(selected);
        }
        let (Some(grab), Some(held)) = (&state.grab, &state.held) else {
            return surface;
        };
        let Some(card) = board.card(&grab.card).filter(|_| grab.moved) else {
            return surface;
        };
        let at = [grab.at[0] - grab.grip[0], grab.at[1] - grab.grip[1]];
        let floating = parts::floating(kit, self.link.geometry, messages, card, at)
            .key(format!("{}/held", state.key));
        surface
            .cursor(if held.barred.is_some() {
                Cursor::NotAllowed
            } else {
                Cursor::Grabbing
            })
            .child(floating)
    }

    fn column(&self, state: &BoardState, kit: &Kit, number: usize, column: &BoardColumn) -> El {
        let board = &state.board;
        let count = board.count(number);
        let stand = self.link.stand(state, column);
        let here = stand == Stand::Target;
        let after = self.link.count_with_held(state, number);
        let (said, over) = parts::count_text(&self.link.messages, after, column.limit);
        let part = column.id.key_part();
        let closed = self.link.closed.contains(&column.id);
        let mut name = format!("{}, {said}", column.title);
        if closed {
            name = format!("{name}, {}", self.link.lanes.closed);
        }
        let list = col()
            .key(format!("{}/list/{part}", state.key))
            .role("listbox")
            .label(name)
            .w_full();
        let list = if count == 0 {
            if state.room().is_some_and(|r| r.0 == number) {
                list.child(parts::room(kit))
            } else {
                list.child(parts::slot(kit, here))
                    .child(parts::no_cards(kit, &self.link.messages))
            }
        } else {
            self.rows(state, kit, number, list)
        };
        parts::column_box(kit, self.link.geometry.column, over, stand)
            .key(format!("{}/column/{part}", state.key))
            .child(self.link.header(state, kit, column, after))
            .child(list.opacity(stand.opacity(kit)))
    }

    /// The scrolled list of a column: a row for each card and one for the end.
    fn rows(&self, state: &BoardState, kit: &Kit, number: usize, list: El) -> El {
        let count = state.board.count(number);
        let column = state.board.columns()[number].id.clone();
        let part = column.key_part().into_owned();
        let (keys, rows, scrolls) = (self.link.clone(), self.link.clone(), self.link.clone());
        let (kit, tail) = (kit.clone(), format!("{}/tail/{part}", state.key));
        let geometry = self.link.geometry;
        let room = state.room().filter(|r| r.0 == number).map(|r| r.1);
        let mut content = col()
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows_version(state.revision)
            .virtual_rows(
                count + 1,
                geometry.row(),
                move |s: &S, i| {
                    let state = (keys.get)(s);
                    match state.board.card_in(number, i) {
                        Some(card) => format!("{}/row/{}", state.key, card.id.key_part()).into(),
                        None => tail.clone().into(),
                    }
                },
                move |s: &S, i| rows.row_of(s, &kit, number, i),
            );
        if let Some(room) = room {
            // The end of the column is already as high as the room.
            let height = move |_: &S, i| {
                let rows = if i == room && i < count { 2.0 } else { 1.0 };
                Some(rows * geometry.row())
            };
            content = content
                .virtual_row_heights(height)
                .virtual_row_heights_version((state.revision, room));
        }
        col()
            .key(format!("{}/scroll/{part}", state.key))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                let offset = [at.offset[1], at.viewport[1]];
                (scrolls.get_mut)(s).down.insert(column.clone(), offset);
                tx.live_only();
            })
            .child(list.child(content))
    }

    /// The buttons that move a card without a drag (`KAN-022`).
    fn toolbar(&self, state: &BoardState, kit: &Kit) -> El {
        let messages = &self.link.messages;
        let holding = state.held.is_some() && state.grab.is_none();
        let entries: Vec<(&str, &String, Act)> = if holding {
            let mut all = vec![
                ("left", &messages.kanban_left, Act::Left),
                ("up", &messages.kanban_up, Act::Up),
                ("down", &messages.kanban_down, Act::Down),
                ("right", &messages.kanban_right, Act::Right),
            ];
            if !state.board.lanes().is_empty() {
                all.push(("lane-up", &self.link.lanes.lane_up, Act::LaneUp));
                all.push(("lane-down", &self.link.lanes.lane_down, Act::LaneDown));
            }
            all.push(("drop", &messages.kanban_drop, Act::Drop));
            all.push(("cancel", &messages.kanban_cancel, Act::Cancel));
            all
        } else {
            vec![("move", &messages.kanban_move, Act::PickUp)]
        };
        let selected = state.selected.as_ref();
        let live = holding || selected.is_some_and(|card| !state.is_hidden(card));
        let buttons = entries.into_iter().map(|(name, label, act)| {
            let link = self.link.clone();
            let button = Button::new(label.clone())
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(!live)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.act(s, act, tx);
                }));
            button
                .build(kit)
                .key(format!("{}/toolbar/{name}", state.key))
        });
        let said = self
            .link
            .said(state)
            .filter(|_| holding)
            .unwrap_or_default();
        let layout = measures(kit);
        row()
            .key(format!("{}/toolbar", state.key))
            .role("toolbar")
            .label(messages.kanban_toolbar.clone())
            .self_stretch()
            .min_h(layout.size.row)
            .items_center()
            .flex_wrap()
            .gap(layout.space.related)
            .children(buttons.collect::<Vec<_>>())
            .child(
                text(said)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .wrap()
                    .min_w(0.0)
                    .shrink(),
            )
    }

    /// Why a card was not moved, until it is dismissed. Its role makes it heard at once.
    fn notice(&self, state: &BoardState, kit: &Kit) -> Option<El> {
        let messages = &self.link.messages;
        let title = |id: &Id| {
            state
                .board
                .card(id)
                .map_or_else(String::new, |c| effort::name(&c.title).into_owned())
        };
        let said = match state.notice.as_ref()? {
            Notice::Rejected { card, reason } => fill(
                &messages.kanban_rejected,
                &[("title", &title(card)), ("reason", reason)],
            ),
            Notice::Locked(card) => fill(&messages.kanban_is_locked, &[("title", &title(card))]),
            Notice::Waiting(card) => fill(&messages.kanban_is_waiting, &[("title", &title(card))]),
            Notice::Closed { card, column } => self.link.closed_text(state, card, column),
            Notice::Changed => messages.kanban_changed.clone(),
        };
        let said = effort::brief(said);
        let dismiss = self.link.clone();
        let dismiss = Button::new(messages.kanban_dismiss.clone())
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                dismiss.dismiss(s, tx);
            }))
            .build(kit)
            .key(format!("{}/notice/dismiss", state.key));
        let line = text(said.clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.danger.fg)
            .wrap()
            .min_w(0.0)
            .a11y_hidden();
        let message = col()
            .key(format!("{}/notice", state.key))
            .role("alert")
            .label(said)
            .grow(1.0)
            .min_w(0.0)
            .child(line);
        let layout = measures(kit);
        Some(
            row()
                .self_stretch()
                .items_center()
                .gap(layout.space.related)
                .child(message)
                .child(dismiss),
        )
    }
}

impl<S: 'static> Link<S> {
    /// How many cards a column has; a held card counts where it would go (`KAN-023`).
    pub(super) fn count_with_held(&self, state: &BoardState, number: usize) -> usize {
        let count = state.board.total(number);
        let Some(held) = &state.held else {
            return count;
        };
        let column = &state.board.columns()[number].id;
        let (from, to) = (held.from == *column, held.to.column == *column);
        count + usize::from(to && !from) - usize::from(from && !to)
    }

    /// How a column stands to the held card.
    pub(super) fn stand(&self, state: &BoardState, column: &BoardColumn) -> Stand {
        match &state.held {
            None => Stand::Idle,
            Some(held) if held.barred.as_ref() == Some(&column.id) => Stand::Barred,
            Some(held) if self.bars(held, &column.id) => Stand::Closed,
            // Over a closed column the card has no target, only the place that it goes back to.
            Some(held) if held.to.column == column.id && held.barred.is_none() => Stand::Target,
            Some(_) => Stand::Idle,
        }
    }

    /// The header of a column.
    pub(super) fn header(
        &self,
        state: &BoardState,
        kit: &Kit,
        column: &BoardColumn,
        count: usize,
    ) -> El {
        let lock = self.closed.contains(&column.id);
        let bars = matches!(self.stand(state, column), Stand::Closed | Stand::Barred);
        let closed = bars.then_some(self.lanes.closed.as_str());
        parts::header(kit, &self.messages, column, count, (lock, closed))
    }

    /// One row of a column, or the end of the column.
    fn row_of(&self, s: &S, kit: &Kit, number: usize, at: usize) -> El {
        let state = (self.get)(s);
        let board = &state.board;
        let held = state.held.as_ref();
        let marked = held.is_some_and(|h| {
            h.barred.is_none()
                && board.cell_of(&h.to) == Some(number)
                && board.row_of(&h.to) == Some(at)
        });
        let slot = if state.room() == Some((number, at)) {
            let room = parts::room(kit);
            if at < board.count(number) {
                room.child(parts::slot(kit, false))
            } else {
                room
            }
        } else {
            parts::slot(kit, marked)
        };
        let Some(card) = board.card_in(number, at) else {
            return col().w_full().child(slot);
        };
        let target = state.proposal_of(&card.id).and_then(|p| {
            let at = board.cell_of(&p.change.to)?;
            Some(board.columns()[at].title.as_str())
        });
        let others = people::said(kit, state.presence.at(&card.id));
        let marks = Marks {
            others: others.as_deref(),
            selected: state.selected.as_ref() == Some(&card.id),
            held: held.is_some_and(|h| h.card == card.id),
            locked: self.locked.contains(&card.id),
            waiting: target,
        };
        let there = state.presence.at(&card.id);
        let face = parts::card(kit, &self.messages, card, marks)
            .children(people::over(kit, there, measures(kit).shape.control))
            .key(self.card_key(state, &card.id))
            .position_in_set(at + 1, board.count(number));
        col().w_full().child(slot).child(face)
    }
}
