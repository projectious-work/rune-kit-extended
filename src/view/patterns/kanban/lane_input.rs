//! How keys and the pointer go through the lanes of a board (`KAN-052`, `KAN-053`).

use rune::Tx;

use super::input::{Act, Link, into_view};
use super::lines::Lines;
use super::model::{Board, Place};
use super::state::{BoardEvent, BoardState};
use crate::model::base::Id;

/// The card that a key goes to from the selected one. Up and down leave a cell at its ends for the
/// next lane that shows a card of the column.
pub(super) fn neighbor_in_lanes(state: &BoardState, act: Act) -> Option<Id> {
    let (board, lines) = (&state.board, &state.lines);
    let columns = board.columns().len();
    let id = |cell, row| board.card_in(cell, row).map(|c| c.id.clone());
    let Some((cell, row)) = state.selected.as_ref().and_then(|s| board.position(s)) else {
        let open = (0..board.lanes().len()).filter(|&lane| !lines.is_folded(lane));
        let mut cells = open.flat_map(|lane| (0..columns).map(move |c| board.cell(lane, c)));
        return cells.find_map(|cell| id(cell, 0));
    };
    let (lane, column) = (cell / columns, board.column_at(cell));
    let last = |cell| board.count(cell).checked_sub(1);
    let beyond = |after: bool, end: bool| {
        let cells = lines.open_beside(lane, after);
        let mut cells = cells.map(|lane| board.cell(lane, column));
        cells.find_map(|cell| last(cell).and_then(|last| id(cell, if end { last } else { 0 })))
    };
    // A lane that is folded shows no card to go on from.
    if lines.is_folded(lane) {
        return match act {
            Act::Up | Act::LaneUp => beyond(false, act == Act::Up),
            Act::Down | Act::LaneDown => beyond(true, false),
            _ => None,
        };
    }
    let beside = |c: usize| {
        let cell = board.cell(lane, c);
        last(cell).and_then(|last| id(cell, row.min(last)))
    };
    match act {
        Act::Up if row > 0 => id(cell, row - 1),
        Act::Up => beyond(false, true),
        Act::Down => id(cell, row + 1).or_else(|| beyond(true, false)),
        Act::LaneUp => beyond(false, false),
        Act::LaneDown => beyond(true, false),
        Act::Top => id(cell, 0),
        Act::Bottom => id(cell, last(cell)?),
        Act::Left => (0..column).rev().find_map(beside),
        Act::Right => (column + 1..columns).find_map(beside),
        Act::PickUp | Act::Drop | Act::Cancel => None,
    }
}

/// The cell and the place in it that a step of the held card leads to, from its cell, its place
/// there and the number of other cards.
pub(super) fn step_in_lanes(
    board: &Board,
    lines: &Lines,
    (cell, index, others): (usize, usize, usize),
    act: Act,
) -> Option<(usize, usize)> {
    let columns = board.columns().len();
    let (lane, column) = (cell / columns, board.column_at(cell));
    let beyond = |after| {
        let next = lines.open_beside(lane, after).next()?;
        Some(board.cell(next, column))
    };
    match act {
        Act::Up if index > 0 => Some((cell, index - 1)),
        Act::Up => Some((beyond(false)?, usize::MAX)),
        Act::Down if index < others => Some((cell, index + 1)),
        Act::Down => Some((beyond(true)?, 0)),
        Act::LaneUp => Some((beyond(false)?, index)),
        Act::LaneDown => Some((beyond(true)?, index)),
        Act::Top => Some((cell, 0)),
        Act::Bottom => Some((cell, usize::MAX)),
        Act::Left => Some((board.cell(lane, column.checked_sub(1)?), index)),
        Act::Right => {
            let next = Some(column + 1).filter(|&c| c < columns)?;
            Some((board.cell(lane, next), index))
        }
        Act::PickUp | Act::Drop | Act::Cancel => None,
    }
}

impl<S: 'static> Link<S> {
    fn scroll_to(&self, s: &mut S, to: f32, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if to.to_bits() != state.tall[0].to_bits() {
            state.tall[0] = to;
            tx.scroll_to(format!("{}/scroll", state.key), 0.0, to);
        }
    }

    /// Scrolls so that a row of a cell is in view, the first one with the heading of its lane.
    pub(super) fn reveal_line(&self, s: &mut S, cell: usize, row: usize, tx: &mut Tx) {
        let geometry = self.geometry;
        let state = (self.get)(s);
        let lane = cell / state.board.columns().len().max(1);
        let top = state.lines.top_of(lane, &geometry);
        let (from, size) = if row == 0 {
            (top, geometry.lane + geometry.row())
        } else {
            let above = geometry.lane + row as f32 * geometry.row();
            (top + above, geometry.row())
        };
        let [offset, height] = state.tall;
        self.scroll_to(s, into_view(offset, height, from, size), tx);
    }

    /// Scrolls the lanes by a part of a row, within their height.
    pub(super) fn scroll_lanes(&self, s: &mut S, by: f32, tx: &mut Tx) {
        let state = (self.get)(s);
        let end = state
            .lines
            .top_of(state.board.lanes().len(), &self.geometry);
        let [offset, height] = state.tall;
        if by != 0.0 && height > 0.0 {
            self.scroll_to(s, (offset + by).min(end - height).max(0.0), tx);
        }
    }

    /// The cell at a height of the surface and how far below the heading of its lane that is.
    pub(super) fn cell_under(
        &self,
        state: &BoardState,
        column: usize,
        y: f32,
    ) -> Option<(usize, f32)> {
        let below = y - self.geometry.header;
        if below < 0.0 {
            return None;
        }
        let (lane, inside) = state.lines.at(below + state.tall[0], &self.geometry)?;
        let inside = inside.filter(|_| !state.lines.is_folded(lane))?;
        Some((state.board.cell(lane, column), inside))
    }

    /// The card of a column at a height of the surface.
    pub(super) fn card_in_lanes(&self, state: &BoardState, column: usize, y: f32) -> Option<Id> {
        let (cell, inside) = self.cell_under(state, column, y)?;
        let row = self.geometry.card_at(inside, state.board.count(cell))?;
        state.board.card_in(cell, row).map(|c| c.id.clone())
    }

    /// Where the held card would go at a height of the surface.
    pub(super) fn place_in_lanes(
        &self,
        state: &BoardState,
        column: usize,
        y: f32,
    ) -> Option<Place> {
        let held = state.held.as_ref()?;
        let (cell, inside) = self.cell_under(state, column, y)?;
        let gap = self.geometry.gap_at(inside, state.board.count(cell));
        state.board.place_at_gap(cell, gap, &held.card)
    }

    /// Folds or unfolds a lane, by its heading.
    pub(super) fn fold(&self, s: &mut S, lane: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let folded = !state.is_lane_folded(lane);
        if state.set_lane_folded(lane, folded) {
            let lane = lane.clone();
            self.send(s, BoardEvent::LaneFolded { lane, folded }, tx);
        }
    }
}
