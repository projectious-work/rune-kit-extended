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
        }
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

/// Where a card stands: a column, and the card it is in front of. A neighbor and not a number, so
/// that it keeps its meaning when the host inserts or removes other cards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The column.
    pub column: Id,
    /// The card it stands before; `None` is the end.
    pub before: Option<Id>,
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
    /// The cards of each column, as positions in `cards`, in order.
    lanes: Vec<Vec<usize>>,
    /// The column and row of each card.
    at: HashMap<Id, (usize, usize)>,
}

impl Board {
    /// The board of these columns and cards; the order of the cards of a column is their order
    /// in `cards`.
    ///
    /// # Errors
    /// `duplicate_id` for a column or card identity that occurs twice, `unknown_id` for a card of
    /// a column that is not there.
    pub fn new(columns: Vec<BoardColumn>, cards: Vec<BoardCard>) -> Result<Board, ModelError> {
        let mut index = HashMap::new();
        for (number, column) in columns.iter().enumerate() {
            if index.insert(column.id.clone(), number).is_some() {
                let id = column.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut lanes = vec![Vec::new(); columns.len()];
        let mut at = HashMap::with_capacity(cards.len());
        for (number, card) in cards.iter().enumerate() {
            let Some(&column) = index.get(&card.column) else {
                let id = card.column.clone();
                return Err(ModelError::UnknownId { id });
            };
            let row = lanes[column].len();
            if at.insert(card.id.clone(), (column, row)).is_some() {
                let id = card.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            lanes[column].push(number);
        }
        Ok(Board {
            columns,
            cards,
            lanes,
            at,
        })
    }

    /// The columns in order.
    pub fn columns(&self) -> &[BoardColumn] {
        &self.columns
    }

    /// The number of cards of the board.
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    /// Whether the board has no card.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// The number of cards of the column at `column`.
    pub(super) fn count(&self, column: usize) -> usize {
        self.lanes.get(column).map_or(0, Vec::len)
    }

    /// The card in a row of a column.
    pub(super) fn card_in(&self, column: usize, row: usize) -> Option<&BoardCard> {
        let &number = self.lanes.get(column)?.get(row)?;
        self.cards.get(number)
    }

    /// The cards of a column, in order.
    pub fn cards_in<'a>(&'a self, column: &Id) -> impl Iterator<Item = &'a BoardCard> + use<'a> {
        let lane = self.column_position(column).map(|at| &self.lanes[at]);
        lane.into_iter().flatten().map(|&n| &self.cards[n])
    }

    /// The column and row of a card.
    pub(super) fn position(&self, card: &Id) -> Option<(usize, usize)> {
        self.at.get(card).copied()
    }

    /// The place of a column among the columns.
    pub(super) fn column_position(&self, column: &Id) -> Option<usize> {
        self.columns.iter().position(|c| c.id == *column)
    }

    /// A card.
    pub fn card(&self, id: &Id) -> Option<&BoardCard> {
        let (column, row) = self.position(id)?;
        self.card_in(column, row)
    }

    /// The column that a card is in.
    pub fn column_of(&self, card: &Id) -> Option<&BoardColumn> {
        self.columns.get(self.position(card)?.0)
    }

    /// Where a card stands now.
    pub(super) fn place_of(&self, card: &Id) -> Option<Place> {
        let (column, row) = self.position(card)?;
        Some(Place {
            column: self.columns[column].id.clone(),
            before: self.card_in(column, row + 1).map(|c| c.id.clone()),
        })
    }

    /// The place in front of the card in row `gap` of a column, or its end, as seen without
    /// `card`.
    pub(super) fn place_at_gap(&self, column: usize, gap: usize, card: &Id) -> Option<Place> {
        let id = self.columns.get(column)?.id.clone();
        let next = self.card_in(column, gap).filter(|c| c.id != *card);
        let next = next.or_else(|| self.card_in(column, gap + 1).filter(|c| c.id != *card));
        Some(Place {
            column: id,
            before: next.map(|c| c.id.clone()),
        })
    }

    /// The column of a place, how many cards stand before it and how many the column has, both
    /// without `card`. `None` if the column or the neighbor is not there.
    pub(super) fn order_of(&self, place: &Place, card: &Id) -> Option<(usize, usize, usize)> {
        let column = self.column_position(&place.column)?;
        let held = self.position(card).filter(|&(c, _)| c == column);
        let others = self.count(column) - usize::from(held.is_some());
        let Some(before) = &place.before else {
            return Some((column, others, others));
        };
        let (of, row) = self.position(before).filter(|_| before != card)?;
        let skipped = held.is_some_and(|(_, mine)| mine < row);
        (of == column).then(|| (column, row - usize::from(skipped), others))
    }

    /// The place with `index` other cards of the column before it.
    pub(super) fn place_among(&self, column: usize, index: usize, card: &Id) -> Option<Place> {
        let held = self.position(card).filter(|&(c, _)| c == column);
        let gap = index + usize::from(held.is_some_and(|(_, row)| row <= index));
        self.place_at_gap(column, gap, card)
    }

    /// The row in front of which a place is drawn: the neighbor's, or the number of cards.
    pub(super) fn row_of(&self, place: &Place) -> Option<usize> {
        match &place.before {
            Some(before) => self.position(before).map(|(_, row)| row),
            None => Some(self.count(self.column_position(&place.column)?)),
        }
    }

    /// The board after a move; this one stays.
    ///
    /// # Errors
    /// `unknown_id` if the card, the column or the neighbor is not there.
    pub fn applied(&self, change: &CardMove) -> Result<Board, ModelError> {
        let unknown = |id: &Id| ModelError::UnknownId { id: id.clone() };
        let at = self.cards.iter().position(|c| c.id == change.card);
        let at = at.ok_or_else(|| unknown(&change.card))?;
        let mut cards = self.cards.clone();
        let mut card = cards.remove(at);
        card.column = change.to.column.clone();
        let into = match &change.to.before {
            Some(next) => {
                let found = cards.iter().position(|c| c.id == *next);
                let found = found.filter(|&i| cards[i].column == card.column);
                found.ok_or_else(|| unknown(next))?
            }
            None => cards.len(),
        };
        cards.insert(into, card);
        Board::new(self.columns.clone(), cards)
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
}

impl Geometry {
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
