//! The columns and cards of a board, the move of a card and the places a pointer means. Plain data
//! without Rune (`KAN-001` to `KAN-003`); the architecture names no `model` module for boards.

use std::collections::HashMap;

use crate::model::base::{Id, ModelError};

/// A column of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardColumn {
    /// Its identity.
    pub id: Id,
    /// Its title.
    pub title: String,
    /// The most cards that should be in it at once. It informs and prevents nothing.
    pub limit: Option<u32>,
}

impl BoardColumn {
    /// A column without a limit.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> BoardColumn {
        BoardColumn {
            id: Id::new(id),
            title: title.into(),
            limit: None,
        }
    }

    /// With a work-in-progress limit.
    pub fn limit(mut self, limit: u32) -> BoardColumn {
        self.limit = Some(limit);
        self
    }
}

/// A card of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardCard {
    /// Its identity.
    pub id: Id,
    /// The column it is in.
    pub column: Id,
    /// Its title.
    pub title: String,
    /// Who works on it.
    pub assignee: Option<String>,
    /// Short words about it.
    pub labels: Vec<String>,
    /// When it is due, as the host writes it.
    pub due: Option<String>,
    /// The lane it is in, for a board with lanes.
    pub lane: Option<Id>,
}

impl BoardCard {
    /// A card with a title only.
    pub fn new(
        id: impl Into<String>,
        column: impl Into<String>,
        title: impl Into<String>,
    ) -> BoardCard {
        BoardCard {
            id: Id::new(id),
            column: Id::new(column),
            title: title.into(),
            assignee: None,
            labels: Vec::new(),
            due: None,
            lane: None,
        }
    }

    /// In a lane.
    pub fn lane(mut self, lane: impl Into<String>) -> BoardCard {
        self.lane = Some(Id::new(lane));
        self
    }

    /// With the person who works on it.
    pub fn assignee(mut self, assignee: impl Into<String>) -> BoardCard {
        self.assignee = Some(assignee.into());
        self
    }

    /// With labels.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> BoardCard {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// With a due text.
    pub fn due(mut self, due: impl Into<String>) -> BoardCard {
        self.due = Some(due.into());
        self
    }
}

/// A lane of the host, which goes through all columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardLane {
    /// Its identity.
    pub id: Id,
    /// Its title.
    pub title: String,
}

impl BoardLane {
    /// A lane.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> BoardLane {
        BoardLane {
            id: Id::new(id),
            title: title.into(),
        }
    }
}

/// The position of each identity.
fn positions<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<HashMap<Id, usize>, ModelError> {
    let mut out = HashMap::new();
    for (number, id) in ids.enumerate() {
        if out.insert(id.clone(), number).is_some() {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(out)
}

/// Where a card stands: a column, and the card it is in front of. A neighbor and not a number, so
/// that it keeps its meaning when the host inserts or removes other cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The column.
    pub column: Id,
    /// The lane, on a board with lanes.
    pub lane: Option<Id>,
    /// The card it stands before; `None` is the end.
    pub before: Option<Id>,
}

impl Place {
    /// The end of the column, on a board without lanes.
    pub fn new(column: Id) -> Place {
        Place {
            column,
            lane: None,
            before: None,
        }
    }
}

/// A move of one card (`KAN-003`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardMove {
    /// The card.
    pub card: Id,
    /// Where it was.
    pub from: Place,
    /// Where it goes.
    pub to: Place,
}

impl CardMove {
    /// The move that undoes this one.
    pub fn inverse(&self) -> CardMove {
        CardMove {
            card: self.card.clone(),
            from: self.to.clone(),
            to: self.from.clone(),
        }
    }
}

/// Checked columns and cards, indexed once so that a frame reads only what it shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    columns: Vec<BoardColumn>,
    cards: Vec<BoardCard>,
    lanes: Vec<BoardLane>,
    /// The cards of each cell, as positions in `cards`, in order. A cell is a column within a lane:
    /// the cells of the first lane come first, and a board without lanes has one for each column.
    cells: Vec<Vec<usize>>,
    /// The cell and the row in it of each card.
    at: HashMap<Id, (usize, usize)>,
}

impl Board {
    /// The board of these columns and cards; the order of the cards of a column is their order
    /// in `cards`. The lanes that cards name mean nothing here.
    ///
    /// # Errors
    /// `duplicate_id` for a column or card identity that occurs twice, `unknown_id` for a card of
    /// a column that is not there.
    pub fn new(columns: Vec<BoardColumn>, cards: Vec<BoardCard>) -> Result<Board, ModelError> {
        Board::with_lanes(columns, Vec::new(), cards)
    }

    /// The board whose columns are split into these lanes, one above the other, such as one for
    /// each team. Without lanes it is that of [`Board::new`].
    ///
    /// # Errors
    /// Those of [`Board::new`], `duplicate_id` for a lane that occurs twice, and `unknown_id` for
    /// a lane of a card that is not there. A card that names no lane is itself the unknown one.
    pub fn with_lanes(
        columns: Vec<BoardColumn>,
        lanes: Vec<BoardLane>,
        cards: Vec<BoardCard>,
    ) -> Result<Board, ModelError> {
        let columns_at = positions(columns.iter().map(|c| &c.id))?;
        let lanes_at = positions(lanes.iter().map(|l| &l.id))?;
        let mut cells = vec![Vec::new(); columns.len() * lanes.len().max(1)];
        let mut at = HashMap::with_capacity(cards.len());
        for (number, card) in cards.iter().enumerate() {
            let unknown = |id: &Id| ModelError::UnknownId { id: id.clone() };
            let column = columns_at.get(&card.column);
            let mut cell = *column.ok_or_else(|| unknown(&card.column))?;
            if !lanes.is_empty() {
                let lane = card.lane.as_ref();
                let found = lane.and_then(|lane| lanes_at.get(lane));
                let found = found.ok_or_else(|| unknown(lane.unwrap_or(&card.id)))?;
                cell += found * columns.len();
            }
            let row = cells[cell].len();
            if at.insert(card.id.clone(), (cell, row)).is_some() {
                let id = card.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            cells[cell].push(number);
        }
        Ok(Board {
            columns,
            lanes,
            cards,
            cells,
            at,
        })
    }

    /// The lanes from the top; none for a board that is not split.
    pub fn lanes(&self) -> &[BoardLane] {
        &self.lanes
    }

    /// The lane that a card is in, on a board with lanes.
    pub fn lane_of(&self, card: &Id) -> Option<&BoardLane> {
        self.lane_at(self.position(card)?.0)
    }

    /// The column of a cell, as a position.
    pub(super) fn column_at(&self, cell: usize) -> usize {
        cell % self.columns.len().max(1)
    }

    /// The lane of a cell, on a board with lanes.
    pub(super) fn lane_at(&self, cell: usize) -> Option<&BoardLane> {
        self.lanes.get(cell / self.columns.len().max(1))
    }

    /// The cell of a column in a lane.
    pub(super) fn cell(&self, lane: usize, column: usize) -> usize {
        lane * self.columns.len() + column
    }

    /// The cell of a place. The lane that it names counts on a board with lanes only.
    pub(super) fn cell_of(&self, place: &Place) -> Option<usize> {
        let column = self.columns.iter().position(|c| c.id == place.column)?;
        if self.lanes.is_empty() {
            return Some(column);
        }
        let lane = place.lane.as_ref()?;
        let lane = self.lanes.iter().position(|l| l.id == *lane)?;
        Some(self.cell(lane, column))
    }

    /// The number of cards of a column in all lanes.
    pub(super) fn total(&self, column: usize) -> usize {
        self.column_cells(column).map(|cell| self.count(cell)).sum()
    }

    fn column_cells(&self, column: usize) -> impl Iterator<Item = usize> + use<> {
        (column..self.cells.len()).step_by(self.columns.len().max(1))
    }

    /// The columns in order.
    pub fn columns(&self) -> &[BoardColumn] {
        &self.columns
    }

    /// The cards in the order of the host.
    pub fn cards(&self) -> &[BoardCard] {
        &self.cards
    }

    /// The same columns and lanes with other cards.
    pub(super) fn with_cards(&self, cards: Vec<BoardCard>) -> Result<Board, ModelError> {
        Board::with_lanes(self.columns.clone(), self.lanes.clone(), cards)
    }

    /// The number of cards of the board.
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Whether the board has no card.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// The number of cards of a cell.
    pub(super) fn count(&self, cell: usize) -> usize {
        self.cells.get(cell).map_or(0, Vec::len)
    }

    /// The card in a row of a cell.
    pub(super) fn card_in(&self, cell: usize, row: usize) -> Option<&BoardCard> {
        let &number = self.cells.get(cell)?.get(row)?;
        self.cards.get(number)
    }

    /// The cards of a column, in order; those of the first lane come first.
    pub fn cards_in<'a>(&'a self, column: &Id) -> impl Iterator<Item = &'a BoardCard> + use<'a> {
        let at = self.columns.iter().position(|c| c.id == *column);
        let cells = at.map(|at| self.column_cells(at)).into_iter().flatten();
        let numbers = cells.flat_map(|cell| &self.cells[cell]);
        numbers.map(|&n| &self.cards[n])
    }

    /// The cell and the row of a card.
    pub(super) fn position(&self, card: &Id) -> Option<(usize, usize)> {
        self.at.get(card).copied()
    }

    /// A card.
    pub fn card(&self, id: &Id) -> Option<&BoardCard> {
        let (cell, row) = self.position(id)?;
        self.card_in(cell, row)
    }

    /// The column that a card is in.
    pub fn column_of(&self, card: &Id) -> Option<&BoardColumn> {
        self.columns.get(self.column_at(self.position(card)?.0))
    }

    fn place(&self, cell: usize, before: Option<&BoardCard>) -> Option<Place> {
        Some(Place {
            column: self.columns.get(self.column_at(cell))?.id.clone(),
            lane: self.lane_at(cell).map(|l| l.id.clone()),
            before: before.map(|c| c.id.clone()),
        })
    }

    /// Where a card stands now.
    pub(super) fn place_of(&self, card: &Id) -> Option<Place> {
        let (cell, row) = self.position(card)?;
        self.place(cell, self.card_in(cell, row + 1))
    }

    /// The place in front of the card in row `gap` of a cell, or its end, as seen without
    /// `card`.
    pub(super) fn place_at_gap(&self, cell: usize, gap: usize, card: &Id) -> Option<Place> {
        let next = self.card_in(cell, gap).filter(|c| c.id != *card);
        let next = next.or_else(|| self.card_in(cell, gap + 1).filter(|c| c.id != *card));
        self.place(cell, next)
    }

    /// The cell of a place, how many cards stand before it and how many the cell has, both
    /// without `card`. `None` if the cell or the neighbor is not there.
    pub(super) fn order_of(&self, place: &Place, card: &Id) -> Option<(usize, usize, usize)> {
        let cell = self.cell_of(place)?;
        let held = self.position(card).filter(|&(c, _)| c == cell);
        let others = self.count(cell) - usize::from(held.is_some());
        let Some(before) = &place.before else {
            return Some((cell, others, others));
        };
        let (of, row) = self.position(before).filter(|_| before != card)?;
        let skipped = held.is_some_and(|(_, mine)| mine < row);
        (of == cell).then(|| (cell, row - usize::from(skipped), others))
    }

    /// The place with `index` other cards of the cell before it.
    pub(super) fn place_among(&self, cell: usize, index: usize, card: &Id) -> Option<Place> {
        let held = self.position(card).filter(|&(c, _)| c == cell);
        let gap = index + usize::from(held.is_some_and(|(_, row)| row <= index));
        self.place_at_gap(cell, gap, card)
    }

    /// The row in front of which a place is drawn: the neighbor's, or the number of cards.
    pub(super) fn row_of(&self, place: &Place) -> Option<usize> {
        match &place.before {
            Some(before) => self.position(before).map(|(_, row)| row),
            None => Some(self.count(self.cell_of(place)?)),
        }
    }

    /// The board after a move; this one stays.
    ///
    /// # Errors
    /// `unknown_id` if the card, the column, the lane or the neighbor is not there.
    pub fn applied(&self, change: &CardMove) -> Result<Board, ModelError> {
        let unknown = |id: &Id| ModelError::UnknownId { id: id.clone() };
        let at = self.cards.iter().position(|c| c.id == change.card);
        let at = at.ok_or_else(|| unknown(&change.card))?;
        let mut cards = self.cards.clone();
        let mut card = cards.remove(at);
        card.column = change.to.column.clone();
        if !self.lanes.is_empty() {
            card.lane.clone_from(&change.to.lane);
        }
        let into = match &change.to.before {
            Some(next) => {
                let target = self.cell_of(&change.to);
                let found = cards.iter().position(|c| c.id == *next);
                let here = self.position(next).map(|(cell, _)| cell) == target;
                found.filter(|_| here).ok_or_else(|| unknown(next))?
            }
            None => cards.len(),
        };
        cards.insert(into, card);
        Board::with_lanes(self.columns.clone(), self.lanes.clone(), cards)
    }
}

/// The sizes of a board, in points. Cards have one height, so a point gives a place without
/// measuring.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Geometry {
    /// Width of a column.
    pub(super) column: f32,
    /// Between columns.
    pub(super) between: f32,
    /// Inside a column, around its header and cards.
    pub(super) inside: f32,
    /// Height of a column's header.
    pub(super) header: f32,
    /// Height of a card.
    pub(super) card: f32,
    /// Between cards, above each.
    pub(super) slot: f32,
    /// Height of the heading of a lane, with the room above it.
    pub(super) lane: f32,
}

impl Geometry {
    /// Lets `count` columns share the width `room` where each gets a width inside of `limits`;
    /// otherwise they keep their own and scroll sideways.
    pub(super) fn fit(&mut self, room: f32, count: usize, limits: [f32; 2]) {
        if count == 0 {
            return;
        }
        let count = count as f32;
        let share = ((room + self.between) / count - self.between).floor();
        if share >= limits[0] {
            self.column = share.min(limits[1]);
        }
    }

    /// Height of a row of a column: a slot and a card.
    pub(super) fn row(&self) -> f32 {
        self.slot + self.card
    }

    /// Where the cards of a column begin, from the top of the column.
    pub(super) fn list_top(&self) -> f32 {
        self.inside + self.header
    }

    /// Where a column begins.
    pub(super) fn left_of(&self, column: usize) -> f32 {
        column as f32 * (self.column + self.between)
    }

    /// The column at a horizontal position of the scrolled content, among `count`. The space
    /// after a column belongs to it.
    pub(super) fn column_at(&self, x: f32, count: usize) -> Option<usize> {
        if x < 0.0 || count == 0 {
            return None;
        }
        let at = (x / (self.column + self.between)) as usize;
        (at < count).then_some(at)
    }

    /// The card at a position of the scrolled list, as a row among `count`.
    pub(super) fn card_at(&self, y: f32, count: usize) -> Option<usize> {
        if y < 0.0 {
            return None;
        }
        let row = (y / self.row()) as usize;
        (row < count && y - row as f32 * self.row() >= self.slot).then_some(row)
    }

    /// The row in front of which a card would be inserted: after every card whose middle is above.
    pub(super) fn gap_at(&self, y: f32, count: usize) -> usize {
        let past = (y - self.slot - self.card / 2.0) / self.row();
        if past < 0.0 {
            0
        } else {
            (past as usize + 1).min(count)
        }
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
