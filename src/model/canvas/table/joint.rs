//! Two changes of one table, brought together: cell for cell, also where one adds rows or columns.

use super::{CellRange, FRESH, Table, TableAxis, TableCell, room};
use crate::model::canvas::merge::{Slot, Wins, paired, slots, value};

impl Table {
    /// The rows or the columns as they can be compared.
    fn lines(&self, axis: TableAxis) -> Vec<Vec<&TableCell>> {
        match axis {
            TableAxis::Rows => self.cells.iter().map(|row| row.iter().collect()).collect(),
            TableAxis::Columns => (0..self.count(axis))
                .map(|at| self.cells.iter().map(|row| &row[at]).collect())
                .collect(),
        }
    }

    /// `now` with what makes `new` of this table. `None` where that is beyond a limit.
    pub(in crate::model::canvas) fn merged_with(
        &self,
        new: &Table,
        now: &Table,
        wins: Wins,
    ) -> Option<Table> {
        let axes = [TableAxis::Rows, TableAxis::Columns];
        let lines: [Vec<Slot>; 2] = axes.map(|axis| {
            let [a, b, c] = [self, new, now].map(|table| table.lines(axis));
            let [to_new, to_now] = [&b, &c].map(|side| {
                if side.len() == a.len() {
                    // Nothing came or went, so the cells of each line belong together.
                    (0..a.len()).map(Some).collect()
                } else {
                    paired(&a, side)
                }
            });
            let back = |at: usize, to: usize| wins == Wins::Back && a[at] != b[to];
            slots((&to_new, b.len()), (&to_now, c.len()), back)
        });
        room(lines[0].len(), lines[1].len()).ok()?;
        let size = |axis: usize| -> Vec<f32> {
            let size = |slot: &Slot| {
                let of = |table: &Table, at: Option<usize>| {
                    at.and_then(|at| table.sizes[axis].get(at).copied())
                };
                let [a, b, c] = [of(self, slot.was), of(new, slot.new), of(now, slot.now)];
                match (a, b, c) {
                    (Some(a), Some(b), Some(c)) => value([&a, &b, &c], wins),
                    _ => c.or(b).unwrap_or(FRESH[axis]),
                }
            };
            lines[axis].iter().map(size).collect()
        };
        let cell = |row: &Slot, column: &Slot| {
            let of = |table: &'_ Table, row: Option<usize>, column: Option<usize>| {
                table.cell([row?, column?]).cloned()
            };
            let a = of(self, row.was, column.was);
            let b = of(new, row.new, column.new);
            let c = of(now, row.now, column.now);
            match (a, b, c) {
                (Some(a), Some(b), Some(c)) => value([&a, &b, &c], wins),
                (_, b, c) => c.or(b).unwrap_or_default(),
            }
        };
        let cells = lines[0].iter();
        let cells = cells.map(|row| lines[1].iter().map(|column| cell(row, column)).collect());
        let mut out = Table {
            sizes: [size(0), size(1)],
            cells: cells.collect(),
            merged: Vec::new(),
            heads: value([&self.heads, &new.heads, &now.heads], wins),
            font: value([&self.font, &new.font, &now.font], wins),
            letters: value([&self.letters, &new.letters, &now.letters], wins),
        };
        let moved = |range: &CellRange, of: fn(&Slot) -> Option<usize>| {
            let to = |ends: [usize; 2], axis: usize| {
                lines[axis]
                    .iter()
                    .position(|slot| of(slot) == Some(ends[axis]))
            };
            let [from, last] =
                [range.from, range.to].map(|ends| Some([to(ends, 0)?, to(ends, 1)?]));
            Some(CellRange::new(from?, last?))
        };
        let [was, news, nows] = [
            (self, (|slot| slot.was) as fn(&Slot) -> Option<usize>),
            (new, |slot| slot.new),
            (now, |slot| slot.now),
        ]
        .map(|(table, of)| {
            table
                .merged
                .iter()
                .filter_map(|r| moved(r, of))
                .collect::<Vec<_>>()
        });
        // What the change took apart is apart; what it merged is merged.
        let kept = nows.iter().filter(|r| news.contains(r) || !was.contains(r));
        let fresh = news
            .iter()
            .filter(|r| !was.contains(r) && !nows.contains(r));
        for range in kept.chain(fresh) {
            out.merge(*range);
        }
        out.check().ok()?;
        Some(out)
    }
}
