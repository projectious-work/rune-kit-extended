//! Boxes that select rows, so that a finger or a plain press can select several (`bulk-actions`).

use std::cell::Cell;
use std::collections::BTreeSet;

use rune::{El, Tx};
use rune_kit::{Cell as TableCell, Checkbox, Kit, TableColumn};

use super::link::Link;
use super::state::DataGridState;
use crate::model::base::Id;
use crate::model::grid::RowSource;
use crate::view::messages::{GridTexts, fill};
use crate::view::tokens::measures;

/// The column of the boxes.
pub(super) const BOXES: &str = "#boxes";

/// The rows that are ticked. Rune's table selects several rows by keys held with a press only.
#[derive(Default)]
pub(super) struct Ticks {
    pub(super) on: bool,
    pub(super) picked: BTreeSet<Id>,
    /// The row that was ticked last, where a range of rows starts.
    last: Option<Id>,
    /// How many of the shown rows are ticked and how many there are, until either changes.
    count: Cell<Option<(usize, usize)>>,
}

impl Ticks {
    /// The ticked or the shown rows are others now.
    pub(super) fn forget_count(&self) {
        self.count.set(None);
    }

    /// Drops the rows that do not exist.
    pub(super) fn keep(&mut self, exists: impl Fn(&Id) -> bool) {
        self.forget_count();
        self.picked.retain(&exists);
        self.last = self.last.take().filter(exists);
    }

    pub(super) fn only(&mut self, rows: impl IntoIterator<Item = Id>) {
        self.forget_count();
        self.picked = rows.into_iter().collect();
        self.last = None;
    }
}

impl DataGridState {
    /// Every row has a box in front of it that selects it, so that several rows can be selected by
    /// plain presses. The cursor then moves without changing the selection.
    #[must_use]
    pub fn with_boxes(mut self) -> DataGridState {
        self.ticks.on = true;
        let table = std::mem::take(&mut self.table);
        self.table = table.multi_select(false);
        self.sync_table();
        self
    }

    /// Selects exactly these rows, for a grid with boxes; reports nothing, since the host did it. Rows
    /// that do not exist are left out by the next [`DataGridState::refresh`].
    pub fn select_rows(&mut self, rows: impl IntoIterator<Item = Id>) {
        self.ticks.only(rows);
        let selection = self.selection();
        self.note_selection(&selection);
    }

    /// Ticks a row or takes its tick away; with `extend` every row from the last one ticked to it.
    pub(super) fn tick(&mut self, row: &Id, extend: bool) {
        self.ticks.forget_count();
        let from = self.ticks.last.as_ref().and_then(|id| self.line_of(id));
        let span = from.zip(self.line_of(row)).filter(|_| extend);
        if let Some((from, to)) = span {
            let lines = from.min(to)..=from.max(to);
            let rows: Vec<Id> = lines
                .filter_map(|line| self.row_of(&self.line_key(line)))
                .collect();
            self.ticks.picked.extend(rows);
        } else if !self.ticks.picked.remove(row) {
            self.ticks.picked.insert(row.clone());
        }
        self.ticks.last = Some(row.clone());
    }

    /// How many of the shown rows are ticked, and how many there are.
    fn ticked(&self) -> (usize, usize) {
        let count = || {
            let all = self.all_rows();
            let picked = all.iter().filter(|id| self.ticks.picked.contains(id));
            (picked.count(), all.len())
        };
        let known = self.ticks.count.get().unwrap_or_else(count);
        self.ticks.count.set(Some(known));
        known
    }

    /// Ticks every shown row, or takes every tick away when all have one.
    pub(super) fn tick_all(&mut self) {
        let all = self.all_rows();
        if all.iter().all(|id| self.ticks.picked.contains(id)) {
            self.ticks.only([]);
        } else {
            self.ticks.forget_count();
            self.ticks.picked.extend(all);
        }
    }
}

/// How wide the column of the boxes is: a square of a row.
pub(super) fn width(kit: &Kit) -> f32 {
    let measures = measures(kit);
    measures.size.row.max(measures.target)
}

/// The room before the first column of the host.
pub(super) fn lead(state: &DataGridState, kit: &Kit) -> f32 {
    if state.ticks.on { width(kit) } else { 0.0 }
}

pub(super) fn column(kit: &Kit) -> TableColumn {
    let width = width(kit);
    TableColumn::new(BOXES, "")
        .label(kit.ext::<GridTexts>().ticks.clone())
        .width(width)
        .min(width)
        .max(width)
        .resizable(false)
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// Ticks the row of the cursor or another one, and reports it.
    pub(super) fn tick(&self, s: &mut S, row: &Id, extend: bool, tx: &mut Tx) {
        (self.get_mut)(s).tick(row, extend);
        self.report_selection(s, tx);
    }

    /// The box above the others.
    pub(super) fn head_box(&self, s: &S, kit: &Kit) -> El {
        let state = (self.get)(s);
        let (picked, all) = state.ticked();
        let link = self.clone();
        Checkbox::new(picked > 0 && picked == all)
            .indeterminate(picked > 0 && picked < all)
            .label(kit.ext::<GridTexts>().tick_all.clone())
            .hide_label()
            .on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).tick_all();
                link.report_selection(s, tx);
            })
            .build(kit)
            .key(format!("{}/tick-all", state.key))
    }

    /// The box of a row. The space key ticks the row of the cursor, so the box is no stop of its own.
    pub(super) fn row_box(&self, s: &S, row: usize, kit: &Kit) -> TableCell {
        let (tick, name) = self.tick_box(s, row, kit);
        TableCell::el(tick).label(name)
    }

    /// The same as an element and its name.
    pub(super) fn tick_box(&self, s: &S, row: usize, kit: &Kit) -> (El, String) {
        let (state, source) = ((self.get)(s), (self.source)(s));
        let name = state.row_name(source, row);
        let row = source.id(row);
        let name = fill(&kit.ext::<GridTexts>().tick_row, &[("label", &name)]);
        let (link, id) = (self.clone(), row.clone());
        let tick = Checkbox::new(state.ticks.picked.contains(row))
            .label(name.clone())
            .hide_label()
            .on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                let extend = tx.mods().shift;
                link.tick(s, &id, extend, tx);
            })
            .build(kit)
            .key(format!("{}/tick/{}", state.key, row.key_part()))
            .focusable(false);
        (tick, name)
    }
}
