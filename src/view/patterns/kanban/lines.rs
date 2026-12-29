//! The lines of a board with lanes, from the top: for each lane its heading, then its cards, one
//! line for each row across all columns, and a line that ends it. Only the lines in view are built
//! (`KAN-054`).

use std::collections::BTreeSet;

use super::model::{Board, Geometry};
use crate::model::base::Id;

/// What a line shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// The heading of a lane.
    Head(usize),
    /// The cards in a row of a lane.
    Cards {
        /// The lane.
        lane: usize,
        /// The row in each of its cells.
        row: usize,
    },
    /// The end of a lane, where a card can be added.
    End(usize),
}

/// One lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    /// The line of its heading.
    first: usize,
    /// The number of cards of its longest cell.
    rows: usize,
    folded: bool,
}

/// All lines of a board.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lines {
    spans: Vec<Span>,
    count: usize,
}

impl Lines {
    pub(super) fn new(board: &Board, folded: &BTreeSet<Id>) -> Lines {
        let columns = board.columns().len();
        let mut out = Lines::default();
        for (lane, of) in board.lanes().iter().enumerate() {
            let cells = (0..columns).map(|column| board.count(board.cell(lane, column)));
            let span = Span {
                first: out.count,
                rows: cells.max().unwrap_or(0),
                folded: folded.contains(&of.id),
            };
            out.count += if span.folded { 1 } else { span.rows + 2 };
            out.spans.push(span);
        }
        out
    }

    pub(super) fn count(&self) -> usize {
        self.count
    }

    /// The line at a place from the top.
    pub(super) fn line(&self, at: usize) -> Option<Line> {
        let after = self.spans.partition_point(|span| span.first <= at);
        let lane = after.checked_sub(1).filter(|_| at < self.count)?;
        let span = self.spans[lane];
        Some(match at - span.first {
            0 => Line::Head(lane),
            line if line <= span.rows => Line::Cards {
                lane,
                row: line - 1,
            },
            _ => Line::End(lane),
        })
    }

    /// The number of rows of a lane.
    pub(super) fn rows(&self, lane: usize) -> usize {
        self.spans.get(lane).map_or(0, |span| span.rows)
    }

    pub(super) fn is_folded(&self, lane: usize) -> bool {
        self.spans.get(lane).is_some_and(|span| span.folded)
    }

    /// How high the end of a lane is: room for a card where it has none.
    fn end(rows: usize, geometry: &Geometry) -> f32 {
        if rows == 0 {
            geometry.row()
        } else {
            2.0 * geometry.slot
        }
    }

    pub(super) fn height_of(&self, line: Line, geometry: &Geometry) -> f32 {
        match line {
            Line::Head(_) => geometry.lane,
            Line::Cards { .. } => geometry.row(),
            Line::End(lane) => Self::end(self.rows(lane), geometry),
        }
    }

    fn height(span: &Span, geometry: &Geometry) -> f32 {
        if span.folded {
            return geometry.lane;
        }
        geometry.lane + span.rows as f32 * geometry.row() + Self::end(span.rows, geometry)
    }

    /// Where a lane begins, or the height of all lanes for the one after the last.
    pub(super) fn top_of(&self, lane: usize, geometry: &Geometry) -> f32 {
        let before = self.spans.iter().take(lane);
        before.map(|span| Self::height(span, geometry)).sum()
    }

    /// The lane at a height, and how far below its heading that is; `None` on the heading.
    pub(super) fn at(&self, y: f32, geometry: &Geometry) -> Option<(usize, Option<f32>)> {
        let mut top = 0.0;
        for (lane, span) in self.spans.iter().enumerate() {
            let height = Self::height(span, geometry);
            if y < top + height {
                let below = y - top - geometry.lane;
                return (y >= 0.0).then_some((lane, (below >= 0.0).then_some(below)));
            }
            top += height;
        }
        None
    }

    /// The next lane that shows its cards, before or after one.
    pub(super) fn open_beside(&self, lane: usize, after: bool) -> impl Iterator<Item = usize> {
        let count = self.spans.len();
        let all: Box<dyn Iterator<Item = usize>> = if after {
            Box::new(lane + 1..count)
        } else {
            Box::new((0..lane.min(count)).rev())
        };
        all.filter(|&at| !self.is_folded(at))
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{BoardCard, BoardColumn, BoardLane};
    use super::*;

    fn board() -> Board {
        let columns = vec![BoardColumn::new("x", "X"), BoardColumn::new("y", "Y")];
        let lanes = ["a", "b", "c"].map(|id| BoardLane::new(id, id));
        let card = |id: &str, column: &str, lane: &str| BoardCard::new(id, column, id).lane(lane);
        let cards = vec![
            card("1", "x", "a"),
            card("2", "x", "a"),
            card("3", "y", "a"),
            card("4", "y", "c"),
        ];
        Board::with_lanes(columns, lanes.into(), cards).unwrap()
    }

    const G: Geometry = Geometry {
        column: 100.0,
        between: 10.0,
        inside: 5.0,
        header: 20.0,
        card: 50.0,
        slot: 4.0,
        lane: 30.0,
    };

    #[test]
    fn kan054_each_lane_has_a_heading_its_rows_and_an_end() {
        let lines = Lines::new(&board(), &BTreeSet::new());
        let all: Vec<Line> = (0..lines.count()).filter_map(|at| lines.line(at)).collect();
        let cards = |lane, row| Line::Cards { lane, row };
        let expected = [
            Line::Head(0),
            cards(0, 0),
            cards(0, 1),
            Line::End(0),
            Line::Head(1),
            Line::End(1),
            Line::Head(2),
            cards(2, 0),
            Line::End(2),
        ];
        assert_eq!(all, expected);
        assert_eq!(lines.line(9), None);
        let sum: f32 = all.iter().map(|&line| lines.height_of(line, &G)).sum();
        assert_eq!(sum.to_bits(), lines.top_of(3, &G).to_bits());
    }

    #[test]
    fn kan054_a_height_finds_its_lane_and_a_folded_one_is_its_heading() {
        let lines = Lines::new(&board(), &BTreeSet::from([Id::new("a")]));
        assert_eq!(lines.count(), 6);
        assert_eq!(lines.at(10.0, &G), Some((0, None)));
        assert_eq!(lines.at(35.0, &G), Some((1, None)));
        assert_eq!(lines.at(61.0, &G), Some((1, Some(1.0))));
        assert_eq!(lines.at(-1.0, &G), None);
        assert_eq!(lines.at(9_999.0, &G), None);
        assert_eq!(lines.open_beside(1, false).next(), None);
        assert_eq!(lines.open_beside(1, true).next(), Some(2));
    }
}
