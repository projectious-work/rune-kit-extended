//! The widths of the columns of a pivot that the user changed.

use std::collections::BTreeMap;
use std::ops::Range;

use super::cells::Sizes;
use super::state::PivotState;
use crate::model::base::Id;
use crate::model::grid::{GroupPath, PivotAxis};
use crate::view::patterns::columns::Resize;

/// The widths that the user gave. A column of values belongs to a member, so it keeps its width
/// while others come, go and fold.
#[derive(Clone, Debug, Default)]
pub(super) struct OwnWidths {
    sides: BTreeMap<Id, f32>,
    values: BTreeMap<(GroupPath, usize), f32>,
    /// The changed columns of values that are shown, in order.
    shown: Vec<(usize, f32)>,
}

/// The columns of the row headers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Sides {
    /// Where each level begins.
    pub(super) starts: Vec<f32>,
    /// The width of all of them.
    pub(super) across: f32,
    /// Whether all levels share one column.
    pub(super) shared: bool,
}

impl Sides {
    /// The place and the width of the column of a level.
    pub(super) fn column(&self, side: usize) -> (f32, f32) {
        let start = self.starts.get(side).copied().unwrap_or(0.0);
        let end = self.starts.get(side + 1).copied().unwrap_or(self.across);
        (start, end - start)
    }
}

/// How the row headers stand. In a narrow view of a host that asked for it all levels share one
/// column, so that the values keep their room.
pub(super) fn sides(state: &PivotState, sizes: Sizes) -> Sides {
    let fields = state.pivot().fields(PivotAxis::Rows);
    let wide = |id: Option<&Id>| {
        let own = id.and_then(|id| state.own.sides.get(id));
        own.copied().unwrap_or(sizes.side)
    };
    let count = fields.len().max(1);
    let view = state.viewport[0];
    // The headers stay in place while the values scroll, so a width from a wider view must leave
    // room for a column of values, and the edge in reach.
    let capped = |across: f32, usual: f32| {
        let room = (view - sizes.value).max(usual);
        if view > 0.0 { across.min(room) } else { across }
    };
    if count > 1 && view > 0.0 && view < sizes.shared_below {
        let across = capped(wide(fields.first()), sizes.side);
        let indent = sizes.indent.min(across / (2.0 * count as f32));
        return Sides {
            starts: (0..count).map(|level| indent * level as f32).collect(),
            across,
            shared: true,
        };
    }
    let all: f32 = (0..count).map(|side| wide(fields.get(side))).sum();
    let share = capped(all, sizes.side * count as f32) / all.max(1.0);
    let mut across = 0.0;
    let starts = (0..count).map(|side| {
        let start = across;
        across += wide(fields.get(side)) * share;
        start
    });
    let starts = starts.collect();
    Sides {
        starts,
        across,
        shared: false,
    }
}

impl PivotState {
    /// Finds the columns with a width of their own among those that are shown.
    pub(super) fn place_widths(&mut self) {
        let mut shown = Vec::new();
        if !self.own.values.is_empty() {
            for column in 0..self.value_columns() {
                let key = self.width_key(column);
                let own = key.and_then(|key| self.own.values.get(&key));
                shown.extend(own.map(|&width| (column, width)));
            }
        }
        self.own.shown = shown;
    }

    fn width_key(&self, column: usize) -> Option<(GroupPath, usize)> {
        let (node, measure) = self.column_at(column)?;
        let path = self.pivot().path(PivotAxis::Columns, node);
        Some((GroupPath::new(path), measure))
    }

    /// Forgets the widths of the values, whose measures are others now.
    pub(super) fn drop_value_widths(&mut self) {
        self.own.values.clear();
    }

    pub(super) fn change_value_width(&mut self, column: usize, what: Resize) {
        let Some(key) = self.width_key(column) else {
            return;
        };
        match what {
            Resize::To(width) => self.own.values.insert(key, width),
            Resize::Back => self.own.values.remove(&key),
        };
        self.place_widths();
    }

    pub(super) fn change_side_width(&mut self, field: &Id, what: Resize) {
        match what {
            Resize::To(width) => self.own.sides.insert(field.clone(), width),
            Resize::Back => self.own.sides.remove(field),
        };
    }

    /// Where a column of values begins beside the row headers; the end of all for the column after
    /// the last.
    pub(super) fn value_start(&self, column: usize, sizes: Sizes) -> f32 {
        let before = self.own.shown.iter().take_while(|(at, _)| *at < column);
        let more: f32 = before.map(|(_, width)| width - sizes.value).sum();
        sizes.value * column as f32 + more
    }

    pub(super) fn value_width(&self, column: usize, sizes: Sizes) -> f32 {
        let own = self.own.shown.iter().find(|(at, _)| *at == column);
        own.map_or(sizes.value, |(_, width)| *width)
    }

    /// The columns of values in view, as [`super::surface::window`] says for the lines.
    pub(super) fn value_window(
        &self,
        offset: f32,
        view: f32,
        sizes: Sizes,
    ) -> (usize, Range<usize>) {
        let count = self.value_columns();
        // The columns stand in order, so half of the rest is ruled out at each step.
        let at = |x: f32| {
            let (mut low, mut high) = (0, count);
            while low < high {
                let middle = low.midpoint(high);
                if self.value_start(middle + 1, sizes) <= x {
                    low = middle + 1;
                } else {
                    high = middle;
                }
            }
            low
        };
        let first = at(offset).min(count.saturating_sub(1));
        let last = (at(offset + view) + 2).min(count);
        (first, first.saturating_sub(1)..last)
    }
}
