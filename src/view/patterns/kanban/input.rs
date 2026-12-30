//! How keys, buttons and the pointer select and move a card. A finished move becomes one
//! proposal (`KAN-020` to `KAN-024`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, LiveRegion, Phase, Tx};

use super::lane_input::{neighbor_in_lanes, step_in_lanes};
use super::model::{Board, Geometry};
use super::state::{BoardEvent, BoardState, Grab, Held, Notice};
use crate::model::base::Id;
use crate::view::messages::{Messages, SwimlaneMessages, fill};

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 3.0;

type Handler<S> = Rc<dyn Fn(&mut S, BoardEvent, &mut Tx)>;

/// The functions through which the handlers reach the host, and what `build` read from the kit.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &BoardState,
    pub(super) get_mut: fn(&mut S) -> &mut BoardState,
    pub(super) emit: Option<Handler<S>>,
    pub(super) editable: bool,
    pub(super) locked: Rc<BTreeSet<Id>>,
    /// The columns that take no card from another one.
    pub(super) closed: Rc<BTreeSet<Id>>,
    pub(super) geometry: Geometry,
    pub(super) messages: Rc<Messages>,
    pub(super) lanes: Rc<SwimlaneMessages>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            emit: self.emit.clone(),
            locked: Rc::clone(&self.locked),
            closed: Rc::clone(&self.closed),
            messages: Rc::clone(&self.messages),
            lanes: Rc::clone(&self.lanes),
            ..*self
        }
    }
}

/// What a button or a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    PickUp,
    Left,
    Right,
    Up,
    Down,
    Top,
    Bottom,
    LaneUp,
    LaneDown,
    Drop,
    Cancel,
}

impl<S: 'static> Link<S> {
    pub(super) fn card_key(&self, state: &BoardState, card: &Id) -> String {
        format!("{}/card/{}", state.key, card.key_part())
    }

    pub(super) fn send(&self, s: &mut S, event: BoardEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn keep_focus(&self, s: &S, tx: &mut Tx) {
        tx.focus(format!("{}/board", (self.get)(s).key), false);
    }

    /// Whether a column does not take the held card. The one that it is in always does.
    pub(super) fn bars(&self, held: &Held, column: &Id) -> bool {
        *column != held.from && self.closed.contains(column)
    }

    /// The column beside `column` that takes the held card, past those that are closed. `Err` is
    /// the first closed one where no other follows, or `None` at the edge of the board.
    fn open_beside(
        &self,
        board: &Board,
        held: &Held,
        column: usize,
        right: bool,
    ) -> Result<usize, Option<Id>> {
        let columns = board.columns();
        let way: &mut dyn Iterator<Item = usize> = if right {
            &mut (column + 1..columns.len())
        } else {
            &mut (0..column).rev()
        };
        let mut first = None;
        for at in way {
            let id = &columns[at].id;
            if !self.bars(held, id) {
                return Ok(at);
            }
            first = first.or_else(|| Some(id.clone()));
        }
        Err(first)
    }

    /// Why a card does not go to a closed column.
    pub(super) fn closed_text(&self, state: &BoardState, card: &Id, column: &Id) -> String {
        let board = &state.board;
        let title = board.card(card).map_or("", |c| &c.title);
        let found = board.columns().iter().find(|c| c.id == *column);
        let column = found.map_or("", |c| &c.title);
        let known = [("title", title), ("column", column)];
        fill(&self.lanes.is_closed, &known)
    }

    /// Column and position of the held card, in words.
    pub(super) fn said(&self, state: &BoardState) -> Option<String> {
        let held = state.held.as_ref()?;
        let board = &state.board;
        let (cell, index, others) = board.order_of(&held.to, &held.card)?;
        let lane = board.lane_at(cell);
        let text = match lane {
            Some(_) => &self.lanes.place,
            None => &self.messages.kanban_place,
        };
        Some(fill(
            text,
            &[
                ("title", &board.card(&held.card)?.title),
                ("column", &board.columns()[board.column_at(cell)].title),
                ("lane", lane.map_or("", |l| &l.title)),
                ("at", &(index + 1).to_string()),
                ("count", &(others + 1).to_string()),
            ],
        ))
    }

    fn announce(&self, s: &S, template: &str, tx: &mut Tx) {
        if let Some(value) = self.said((self.get)(s)) {
            tx.announce(fill(template, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    /// Scrolls so that a card or the insertion mark in front of it is in view (`KAN-012`).
    pub(super) fn reveal(&self, s: &mut S, cell: usize, row: usize, tx: &mut Tx) {
        let geometry = self.geometry;
        let state = (self.get_mut)(s);
        let column = state.board.column_at(cell);
        let Some(id) = state.board.columns().get(column).map(|c| c.id.clone()) else {
            return;
        };
        let [left, width] = state.across;
        let from = geometry.left_of(column);
        let to = into_view(left, width, from, geometry.column);
        if to != left {
            state.across[0] = to;
            tx.scroll_to(format!("{}/strip", state.key), to, 0.0);
        }
        if !state.board.lanes().is_empty() {
            self.reveal_line(s, cell, row, tx);
            return;
        }
        let Some([top, height]) = state.down.get(&id).copied() else {
            return;
        };
        let at = row as f32 * geometry.row();
        let to = into_view(top, height, at, geometry.row());
        if to != top {
            state.down.insert(id.clone(), [to, height]);
            let key = format!("{}/scroll/{}", state.key, id.key_part());
            tx.scroll_to(key, 0.0, to);
        }
    }

    /// Selects a card and reports it, if it is another one.
    fn select(&self, s: &mut S, card: Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.selected.as_ref() == Some(&card) || !state.select(&card) {
            return;
        }
        if let Some((column, row)) = state.board.position(&card) {
            self.reveal(s, column, row, tx);
        }
        self.send(s, BoardEvent::CurrentChanged(card), tx);
    }

    /// The card that an arrow goes to from the selected one.
    fn neighbor(&self, state: &BoardState, act: Act) -> Option<Id> {
        let board = &state.board;
        if !board.lanes().is_empty() {
            return neighbor_in_lanes(state, act);
        }
        let columns = board.columns().len();
        let id = |column, row| board.card_in(column, row).map(|c| c.id.clone());
        let Some((column, row)) = state.selected.as_ref().and_then(|s| board.position(s)) else {
            return (0..columns).find_map(|c| id(c, 0));
        };
        let last = board.count(column).saturating_sub(1);
        let beside = |c: usize| (board.count(c) > 0).then(|| id(c, row.min(board.count(c) - 1)));
        match act {
            Act::Up => id(column, row.saturating_sub(1)),
            Act::Down => id(column, (row + 1).min(last)),
            Act::Top => id(column, 0),
            Act::Bottom => id(column, last),
            Act::Left => (0..column).rev().find_map(beside).flatten(),
            Act::Right => (column + 1..columns).find_map(beside).flatten(),
            _ => None,
        }
    }

    /// Takes a card up, or says why it cannot be moved.
    fn pick_up(&self, s: &mut S, card: &Id, tx: &mut Tx) -> bool {
        let locked = self.locked.contains(card);
        let state = (self.get_mut)(s);
        state.notice = None;
        // A card of a folded lane would move unseen.
        if state.is_hidden(card) {
            return false;
        }
        if state.proposal_of(card).is_some() {
            state.notice = Some(Notice::Waiting(card.clone()));
        } else if locked {
            state.notice = Some(Notice::Locked(card.clone()));
        } else if let (Some(to), Some(column)) =
            (state.board.place_of(card), state.board.column_of(card))
        {
            state.held = Some(Held {
                card: card.clone(),
                from: column.id.clone(),
                lane: state.board.lane_of(card).map(|l| l.id.clone()),
                to,
                barred: None,
            });
            self.announce(s, &self.messages.kanban_picked, tx);
            return true;
        }
        false
    }

    /// Changes the place of the held card by one step.
    fn step(&self, s: &mut S, act: Act, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let board = &state.board;
        let Some(held) = &mut state.held else {
            return;
        };
        let Some((column, index, others)) = board.order_of(&held.to, &held.card) else {
            return;
        };
        // The key decides now, not the pointer that may rest over a closed column.
        held.barred = None;
        // Left and right pass closed columns by, and say so where no other follows.
        let next = if matches!(act, Act::Left | Act::Right) {
            let from = board.column_at(column);
            match self.open_beside(board, held, from, act == Act::Right) {
                Ok(next) => Some(next),
                Err(None) => return,
                Err(Some(closed)) => {
                    let card = held.card.clone();
                    let said = self.closed_text(state, &card, &closed);
                    tx.announce(said, LiveRegion::Polite);
                    return;
                }
            }
        } else {
            None
        };
        if !board.lanes().is_empty() {
            let at = (column, index, others);
            let step = match next {
                Some(next) => {
                    let lane = column / board.columns().len();
                    Some((board.cell(lane, next), index))
                }
                None => step_in_lanes(board, &state.lines, at, act),
            };
            let Some((to, index)) = step else {
                return;
            };
            let held_here = board.position(&held.card).is_some_and(|(c, _)| c == to);
            let index = index.min(board.count(to) - usize::from(held_here));
            if let Some(place) = board.place_among(to, index, &held.card) {
                held.to = place;
            }
            let row = board.row_of(&held.to).unwrap_or(0);
            self.reveal(s, to, row, tx);
            self.announce(s, "{value}", tx);
            return;
        }
        let to = next.unwrap_or(column);
        let index = match act {
            Act::Up => index.saturating_sub(1),
            Act::Down => (index + 1).min(others),
            Act::Top => 0,
            Act::Bottom => usize::MAX,
            _ => index,
        };
        // The other column may be shorter.
        let held_here = board.position(&held.card).is_some_and(|(c, _)| c == to);
        let index = index.min(board.count(to) - usize::from(held_here));
        let Some(place) = board.place_among(to, index, &held.card) else {
            return;
        };
        held.to = place;
        let row = board.row_of(&held.to).unwrap_or(0);
        self.reveal(s, to, row, tx);
        self.announce(s, "{value}", tx);
    }

    /// Finishes a move with one proposal, or with none if the card stays.
    fn put_down(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        // The host may have locked the card or turned moving off since it was picked up.
        let held = state.held.as_ref().map(|h| h.card.clone());
        if let Some(card) = held.filter(|c| !self.editable || self.locked.contains(c)) {
            let state = (self.get_mut)(s);
            state.held = None;
            state.notice = Some(Notice::Locked(card));
            return;
        }
        // The pointer let go over a closed column, or the host closed the target meanwhile.
        let barred = |h: &Held| {
            let target = Some(&h.to.column).filter(|c| self.bars(h, c)).cloned();
            Some((h.card.clone(), h.barred.clone().or(target)?))
        };
        if let Some((card, column)) = state.held.as_ref().and_then(barred) {
            let state = (self.get_mut)(s);
            state.held = None;
            state.notice = Some(Notice::Closed { card, column });
            return;
        }
        let said = self.said((self.get)(s));
        let Some(proposal) = (self.get_mut)(s).commit() else {
            return;
        };
        if let Some(value) = said {
            let text = fill(&self.messages.kanban_proposed, &[("value", &value)]);
            tx.announce(text, LiveRegion::Polite);
        }
        self.send(s, BoardEvent::Proposed(proposal), tx);
    }

    fn cancel(&self, s: &mut S, tx: &mut Tx) -> bool {
        if (self.get_mut)(s).held.take().is_none() {
            return false;
        }
        tx.announce(self.messages.kanban_cancelled.clone(), LiveRegion::Polite);
        true
    }

    /// The button that closes a message.
    pub(super) fn dismiss(&self, s: &mut S, tx: &mut Tx) {
        (self.get_mut)(s).notice = None;
        self.keep_focus(s, tx);
    }

    /// What a button or a key does, with a card held or without.
    pub(super) fn act(&self, s: &mut S, act: Act, tx: &mut Tx) {
        self.keep_focus(s, tx);
        let state = (self.get)(s);
        let held = state.held.is_some();
        match act {
            Act::Drop => self.put_down(s, tx),
            Act::Cancel => {
                self.cancel(s, tx);
            }
            Act::PickUp => {
                if let Some(card) = state.selected.clone()
                    && self.pick_up(s, &card, tx)
                    && let Some((column, row)) = (self.get)(s).board.position(&card)
                {
                    self.reveal(s, column, row, tx);
                }
            }
            _ if held => self.step(s, act, tx),
            _ => {
                if let Some(card) = self.neighbor(state, act) {
                    self.select(s, card, tx);
                }
            }
        }
    }

    /// The keys of the board. `false` leaves a key to what is around it.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let state = (self.get)(s);
        let held = state.held.is_some();
        let go = if held { Act::Drop } else { Act::PickUp };
        let act = match &event.key {
            Key::Escape if held => Act::Cancel,
            Key::Escape => return (self.get_mut)(s).notice.take().is_some(),
            Key::Up => Act::Up,
            Key::Down => Act::Down,
            Key::Left => Act::Left,
            Key::Right => Act::Right,
            Key::Home => Act::Top,
            Key::End => Act::Bottom,
            Key::PageUp if !state.board.lanes().is_empty() => Act::LaneUp,
            Key::PageDown if !state.board.lanes().is_empty() => Act::LaneDown,
            Key::Enter if self.editable => go,
            Key::Text(c) if self.editable && c == " " => go,
            Key::Text(c) if self.editable && !held && c.eq_ignore_ascii_case("m") => go,
            _ => return false,
        };
        self.act(s, act, tx);
        true
    }

    /// The card under a point of the surface.
    fn card_under(&self, state: &BoardState, [x, y]: [f32; 2]) -> Option<Id> {
        let geometry = self.geometry;
        let across = x + state.across[0];
        let count = state.board.columns().len();
        let column = geometry.column_at(across, count)?;
        let inside = across - geometry.left_of(column);
        if inside < geometry.inside || inside > geometry.column - geometry.inside {
            return None;
        }
        if !state.board.lanes().is_empty() {
            return self.card_in_lanes(state, column, y);
        }
        let down = y - geometry.list_top();
        let id = &state.board.columns()[column].id;
        let offset = state.down.get(id).map_or(0.0, |d| d[0]);
        if down < 0.0 {
            return None;
        }
        let row = geometry.card_at(down + offset, state.board.count(column))?;
        state.board.card_in(column, row).map(|c| c.id.clone())
    }

    /// Where in its card a point of the surface is, from the corner of the card.
    fn grip(&self, state: &BoardState, [x, y]: [f32; 2]) -> [f32; 2] {
        let geometry = self.geometry;
        let across = x + state.across[0];
        let count = state.board.columns().len();
        let column = geometry.column_at(across, count).unwrap_or(0);
        let down = if state.board.lanes().is_empty() {
            let id = state.board.columns().get(column).map(|c| &c.id);
            let offset = id.and_then(|id| state.down.get(id)).map_or(0.0, |d| d[0]);
            y - geometry.list_top() + offset
        } else {
            self.cell_under(state, column, y).map_or(0.0, |c| c.1)
        };
        [
            across - geometry.left_of(column) - geometry.inside,
            down.rem_euclid(geometry.row()) - geometry.slot,
        ]
    }

    /// Moves the target of the held card to the point, and scrolls near an edge. A closed column is
    /// no target: over it the card would stay where it is.
    fn aim(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let geometry = self.geometry;
        let state = (self.get_mut)(s);
        let room = state.room();
        let board = &state.board;
        let Some(held) = &mut state.held else {
            return;
        };
        let across = drag.x + state.across[0];
        let Some(column) = geometry.column_at(across, board.columns().len()) else {
            return;
        };
        let over = &board.columns()[column].id;
        held.barred = self.bars(held, over).then(|| over.clone());
        if held.barred.is_some() {
            if let Some(home) = board.place_of(&held.card) {
                held.to = home;
            }
            self.scroll_at_edge(s, drag, column, tx);
            return;
        }
        if !board.lanes().is_empty() {
            let y = drag.y;
            if let Some(place) = self.place_in_lanes(state, column, y)
                && let Some(held) = &mut (self.get_mut)(s).held
            {
                held.to = place;
            }
            self.scroll_at_edge(s, drag, column, tx);
            return;
        }
        let id = &board.columns()[column].id;
        let offset = state.down.get(id).map_or(0.0, |d| d[0]);
        let mut down = drag.y - geometry.list_top() + offset;
        // The room that is open now moves the cards below it down; within it nothing changes.
        if let Some((_, row)) = room.filter(|r| r.0 == column) {
            let top = row as f32 * geometry.row();
            down = if down < top {
                down
            } else {
                (down - geometry.row()).max(top)
            };
        }
        let gap = geometry.gap_at(down, board.count(column));
        if let Some(place) = board.place_at_gap(column, gap, &held.card) {
            held.to = place;
        }
        self.scroll_at_edge(s, drag, column, tx);
    }

    /// Scrolls by a part of a row while the pointer moves near an edge of the shown part.
    fn scroll_at_edge(&self, s: &mut S, drag: &Drag, column: usize, tx: &mut Tx) {
        let geometry = self.geometry;
        let near = geometry.row() / 2.0;
        let step = geometry.row() / 4.0;
        let toward = |at: f32, low: f32, high: f32| {
            if at < low + near {
                -step
            } else if at > high - near {
                step
            } else {
                0.0
            }
        };
        let state = (self.get_mut)(s);
        let by = toward(drag.x, 0.0, drag.w);
        if by != 0.0 {
            let end = geometry.left_of(state.board.columns().len()) - geometry.between;
            let to = (state.across[0] + by).min(end - state.across[1]).max(0.0);
            state.across[0] = to;
            tx.scroll_to(format!("{}/strip", state.key), to, 0.0);
        }
        if !state.board.lanes().is_empty() {
            self.scroll_lanes(s, toward(drag.y, geometry.header, drag.h), tx);
            return;
        }
        let by = toward(drag.y, geometry.list_top(), drag.h);
        let id = state.board.columns()[column].id.clone();
        if let (true, Some([top, height])) = (by != 0.0, state.down.get(&id).copied()) {
            let room = state.room().is_some_and(|r| r.0 == column);
            let behind = if room { geometry.row() } else { geometry.slot };
            let end = state.board.count(column) as f32 * geometry.row() + behind;
            let to = (top + by).min(end - height).max(0.0);
            state.down.insert(id.clone(), [to, height]);
            tx.scroll_to(format!("{}/scroll/{}", state.key, id.key_part()), 0.0, to);
        }
    }

    /// A press on a card, its move and its release. A press that does not move selects.
    pub(super) fn drag(&self, s: &mut S, drag: &mut Drag, tx: &mut Tx) {
        let at = [drag.x, drag.y];
        match drag.phase {
            Phase::Down => {
                self.keep_focus(s, tx);
                let card = self.card_under((self.get)(s), at);
                let grip = self.grip((self.get)(s), at);
                let state = (self.get_mut)(s);
                state.held = None;
                state.grab = card.map(|card| Grab {
                    card,
                    press: at,
                    at,
                    grip,
                    moved: false,
                });
            }
            Phase::Move => {
                let Some(grab) = (self.get_mut)(s).grab.as_mut() else {
                    return;
                };
                grab.at = at;
                let far =
                    (at[0] - grab.press[0]).abs() > SLOP || (at[1] - grab.press[1]).abs() > SLOP;
                if !grab.moved && far {
                    grab.moved = true;
                    let card = grab.card.clone();
                    if self.editable {
                        self.pick_up(s, &card, tx);
                    }
                }
                self.aim(s, drag, tx);
            }
            Phase::Up => self.release(s, drag, tx),
        }
    }

    fn release(&self, s: &mut S, drag: &Drag, tx: &mut Tx) {
        let Some(grab) = (self.get_mut)(s).grab.take() else {
            return;
        };
        let outside = drag.x < 0.0 || drag.y < 0.0 || drag.x > drag.w || drag.y > drag.h;
        if drag.cancelled() || (grab.moved && outside) {
            self.cancel(s, tx);
        } else if !grab.moved {
            self.select(s, grab.card, tx);
        } else {
            self.aim(s, drag, tx);
            // The moved card is the selected one, without an event of its own.
            if (self.get)(s).held.is_some() {
                (self.get_mut)(s).selected = Some(grab.card);
            }
            self.put_down(s, tx);
        }
    }
}

/// The offset that shows the part of length `size` at `from`, moving as little as possible.
pub(super) fn into_view(offset: f32, shown: f32, from: f32, size: f32) -> f32 {
    if shown <= 0.0 {
        offset
    } else {
        offset.max(from + size - shown).min(from)
    }
}
