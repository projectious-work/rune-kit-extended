//! A selected block of cells: extend it, fill it, empty it and see what it adds up to (`range-entry`).

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Drag, El, Key, KeyEvent, Phase, Tx, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use super::link::Link;
use super::state::{DataGridEvent, DataGridState, Notice};
use super::words::{Format, Words};
use crate::model::base::{Id, ModelError};
use crate::model::grid::{
    BlockFacts, CellBlock, CellChange, CellValue, ColumnSpec, PlanRow, RowSource, Toward,
    block_facts, clear, fill as filled,
};
use crate::view::messages::{GridTexts, fill};
use crate::view::tokens::{GridTokens, caption, measures};

/// A cell: a row and a column.
type Place = (Id, Id);
/// The rows of the source and the columns of a block.
type Cells = (Vec<usize>, Vec<ColumnSpec>);

/// The most cells of a block that are filled or added up at once.
const MOST: usize = 100_000;

/// What the grid knows about the selected block.
#[derive(Default)]
pub(super) struct Block {
    pub(super) on: bool,
    /// The corner across from the cursor, and the cell of the cursor at that time: another cell of the
    /// cursor starts another block.
    corner: Option<(Place, Place)>,
    /// Whether the next press moves the corner, for users without a keyboard.
    extending: bool,
    /// The cell of the cursor before the latest press.
    before: Option<Place>,
    /// Where a fill by the handle would end, as a cell.
    reach: Option<Place>,
    /// The cells whose values were not accepted.
    refused: BTreeSet<Place>,
    /// The block that the host knows.
    told: Option<CellBlock>,
    /// The latest facts and what they are of.
    facts: RefCell<Option<(CellBlock, u64, Rc<BlockFacts>)>>,
}

/// The lines and columns of a block, the smaller ones first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Area {
    lines: [usize; 2],
    columns: [usize; 2],
}

impl Area {
    fn of(a: [usize; 2], b: [usize; 2]) -> Area {
        Area {
            lines: [a[0].min(b[0]), a[0].max(b[0])],
            columns: [a[1].min(b[1]), a[1].max(b[1])],
        }
    }

    fn has(self, line: usize, column: usize) -> bool {
        (self.lines[0]..=self.lines[1]).contains(&line)
            && (self.columns[0]..=self.columns[1]).contains(&column)
    }

    fn one(self) -> bool {
        self.lines[0] == self.lines[1] && self.columns[0] == self.columns[1]
    }

    /// This area and what lies between it and a cell, in the direction where the cell is farther away.
    fn toward(self, [line, column]: [usize; 2]) -> Option<(Area, Toward)> {
        let beyond =
            |at: usize, [from, to]: [usize; 2]| (at.saturating_sub(to), from.saturating_sub(at));
        let (down, up) = beyond(line, self.lines);
        let (right, left) = beyond(column, self.columns);
        let mut area = self;
        let toward = if down.max(up) >= right.max(left) {
            area.lines = [self.lines[0].min(line), self.lines[1].max(line)];
            if down > 0 { Toward::Down } else { Toward::Up }
        } else {
            area.columns = [self.columns[0].min(column), self.columns[1].max(column)];
            if right > 0 {
                Toward::Right
            } else {
                Toward::Left
            }
        };
        (area != self).then_some((area, toward))
    }
}

/// How a cell stands to the selected block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Part {
    pub(super) inside: bool,
    /// Whether a fill would reach it.
    pub(super) reached: bool,
    /// Whether it is on the top, right, bottom and left edge.
    pub(super) edges: [bool; 4],
    pub(super) handle: bool,
    pub(super) refused: bool,
}

impl DataGridState {
    /// The user can select a block of cells and enter into all of it: fill it from its first row or
    /// column, empty it, paste over it. Typing opens the editor, and Enter and Tab go on to the next
    /// cell, as in a spreadsheet.
    #[must_use]
    pub fn with_blocks(mut self) -> DataGridState {
        self.block.on = true;
        let table = std::mem::take(&mut self.table);
        self.table = table.multi_select(false);
        self.sync_table();
        self
    }

    /// The selected block: from the cell of the cursor to the corner across from it.
    pub fn block(&self) -> Option<CellBlock> {
        let cursor = self.cursor().filter(|_| self.block.on)?;
        let corner = self.block.corner.as_ref();
        let corner = corner.filter(|(_, at)| *at == cursor).map(|(to, _)| to);
        let shown = corner.filter(|to| self.place_at(to).is_some());
        Some(CellBlock {
            to: shown.cloned().unwrap_or_else(|| cursor.clone()),
            from: cursor,
        })
    }

    /// Selects a block; reports nothing, since the host did it. Whether both of its corners are shown.
    pub fn select_block(&mut self, block: &CellBlock) -> bool {
        if !self.block.on
            || self.place_at(&block.from).is_none()
            || self.place_at(&block.to).is_none()
        {
            return false;
        }
        let (row, column) = block.from.clone();
        let shown = self.select_row(&row);
        self.column = Some(column);
        self.block.corner = Some((block.to.clone(), block.from.clone()));
        self.block.told = self.block();
        shown
    }

    /// The line of a cell and the position of its column among the visible ones.
    fn place_at(&self, (row, column): &Place) -> Option<[usize; 2]> {
        let mut views = self.arrangement().iter().filter(|v| v.visible);
        Some([self.line_of(row)?, views.position(|v| v.id == *column)?])
    }

    pub(super) fn block_area(&self) -> Option<Area> {
        let block = self.block()?;
        Some(Area::of(
            self.place_at(&block.from)?,
            self.place_at(&block.to)?,
        ))
    }

    /// The first cell of the block, where a paste starts.
    pub(super) fn block_start(&self) -> Option<Place> {
        let area = self.block_area()?;
        self.place(area.lines[0], area.columns[0])
    }

    /// How many rows and columns the block has, when it is more than a cell.
    pub(super) fn block_size(&self) -> Option<[usize; 2]> {
        let area = self.block_area().filter(|area| !area.one())?;
        let rows = self.rows_of(area.lines).count();
        Some([rows, area.columns[1] - area.columns[0] + 1])
    }

    /// The nearest cell to a line and a column that holds a row.
    fn place(&self, line: usize, column: usize) -> Option<Place> {
        let row = self.row_of(&self.line_key(line))?;
        let mut views = self.arrangement().iter().filter(|v| v.visible);
        Some((row, views.nth(column)?.id.clone()))
    }

    /// The rows of the source between two lines, without groups and details.
    fn rows_of(&self, lines: [usize; 2]) -> impl Iterator<Item = usize> + '_ {
        (lines[0]..=lines[1]).filter_map(|line| match self.planned(line).as_deref() {
            Some(PlanRow::Data { row }) => Some(*row),
            _ => None,
        })
    }

    fn cells(&self, source: &impl RowSource, area: Area) -> Option<Cells> {
        let rows: Vec<usize> = self.rows_of(area.lines).collect();
        let there = |row: &usize| *row < source.len() && !self.is_missing(source, *row);
        let columns = self.visible();
        let columns = columns.get(area.columns[0]..=area.columns[1])?.to_vec();
        (!rows.is_empty() && rows.iter().all(there)).then_some((rows, columns))
    }

    /// The rows and columns of the block, unless some of its rows are not there.
    pub(super) fn block_cells(&self, source: &impl RowSource) -> Option<Cells> {
        self.cells(source, self.block_area()?)
    }

    /// What the block adds up to; `None` for one cell, and for more than can be added up at once.
    fn facts(&self, source: &impl RowSource) -> Option<Rc<BlockFacts>> {
        let area = self.block_area().filter(|area| !area.one())?;
        let block = self.block()?;
        let known = self.block.facts.borrow().clone();
        if let Some((of, revision, facts)) = known
            && of == block
            && revision == self.revision
        {
            return Some(facts);
        }
        let columns = area.columns[1] - area.columns[0] + 1;
        if (area.lines[1] - area.lines[0] + 1).saturating_mul(columns) > MOST {
            return None;
        }
        let (rows, columns) = self.cells(source, area)?;
        let facts = block_facts(source, &rows, &columns.iter().collect::<Vec<_>>());
        let facts = Rc::new(facts);
        let known = (block, self.revision, Rc::clone(&facts));
        *self.block.facts.borrow_mut() = Some(known);
        Some(facts)
    }

    /// How the cell stands to the block.
    pub(super) fn part(&self, line: usize, column: &Id) -> Part {
        let spot = || {
            let mut views = self.arrangement().iter().filter(|v| v.visible);
            views.position(|v| v.id == *column)
        };
        let Some((area, at)) = self.block_area().zip(spot()) else {
            return Part::default();
        };
        let reach = self.block.reach.as_ref().and_then(|to| self.place_at(to));
        let reach = reach.and_then(|to| area.toward(to));
        let inside = area.has(line, at);
        let row = self.row_of(&self.line_key(line));
        let refused = row.is_some_and(|row| self.block.refused.contains(&(row, column.clone())));
        Part {
            inside: inside && !area.one(),
            reached: !inside && reach.is_some_and(|(to, _)| to.has(line, at)),
            edges: [
                inside && line == area.lines[0],
                inside && at == area.columns[1],
                inside && line == area.lines[1],
                inside && at == area.columns[0],
            ],
            handle: line == area.lines[1] && at == area.columns[1] && self.editing.is_none(),
            refused,
        }
    }

    /// Moves the corner across from the cursor by lines or columns, to the end with `far`.
    fn extend(&mut self, key: &Key, far: bool, tx: &mut Tx) {
        let Some((block, cursor)) = self.block().zip(self.cursor()) else {
            return;
        };
        let Some([mut line, mut column]) = self.place_at(&block.to) else {
            return;
        };
        let (lines, columns) = (self.line_count(), self.visible().len());
        let forward = matches!(key, Key::Down | Key::Right);
        loop {
            let at = match key {
                Key::Up | Key::Down => &mut line,
                _ => &mut column,
            };
            let most = match key {
                Key::Up | Key::Down => lines,
                _ => columns,
            };
            let next = if forward {
                Some(*at + 1).filter(|next| *next < most)
            } else {
                at.checked_sub(1)
            };
            let Some(next) = next else { break };
            *at = next;
            // Lines of groups and details have no cells.
            if !far && self.place(line, column).is_some() {
                break;
            }
        }
        if let Some(to) = self.place(line, column) {
            tx.scroll_into_view(self.line_key(line).into_owned());
            self.block.corner = Some((to, cursor));
        }
    }

    fn select_everything(&mut self) {
        let lines = self.line_count();
        let last = self.visible().len().saturating_sub(1);
        let rows = |state: &DataGridState, mut all: Box<dyn Iterator<Item = usize>>, at| {
            all.find_map(|line| state.place(line, at))
        };
        let from = rows(self, Box::new(0..lines), 0);
        let to = rows(self, Box::new((0..lines).rev()), last);
        if let Some((from, to)) = from.zip(to) {
            self.select_block(&CellBlock { from, to });
            // The user did it, so the host has to hear of it.
            self.block.told = None;
        }
    }

    /// The changes of a fill of `whole` from the part of it that is `seeds`.
    fn fill_area(
        &mut self,
        source: &impl RowSource,
        seeds: Area,
        whole: Area,
        toward: Toward,
    ) -> Result<Vec<CellChange>, ModelError> {
        let columns = whole.columns[1] - whole.columns[0] + 1;
        if (whole.lines[1] - whole.lines[0] + 1).saturating_mul(columns) > MOST {
            return Err(ModelError::LimitExceeded { limit: "cells" });
        }
        let Some((rows, columns)) = self.cells(source, whole) else {
            return Err(ModelError::PasteShape);
        };
        let count = match toward {
            Toward::Down | Toward::Up => self.rows_of(seeds.lines).count(),
            Toward::Left | Toward::Right => seeds.columns[1] - seeds.columns[0] + 1,
        };
        let columns: Vec<&ColumnSpec> = columns.iter().collect();
        filled(source, &rows, &columns, count, toward)
    }

    /// Fills the block from its first row or column; a single one from the one before it.
    fn fill_block(&mut self, source: &impl RowSource, toward: Toward) -> Vec<CellChange> {
        self.notice = None;
        let Some(mut whole) = self.block_area() else {
            return Vec::new();
        };
        let mut seeds = whole;
        let down = toward == Toward::Down;
        let side = |area: &mut Area| if down { area.lines } else { area.columns };
        let [mut from, to] = side(&mut whole);
        if from == to {
            let Some(before) = from.checked_sub(1) else {
                return Vec::new();
            };
            from = before;
        }
        if down {
            whole.lines[0] = from;
            seeds.lines = [from, from];
        } else {
            whole.columns[0] = from;
            seeds.columns = [from, from];
        }
        let changes = self.fill_area(source, seeds, whole, toward);
        self.proposed(changes)
    }

    fn clear_block(&mut self, source: &impl RowSource) -> Vec<CellChange> {
        self.notice = None;
        let changes = match self.block_cells(source) {
            Some((rows, columns)) if rows.len().saturating_mul(columns.len()) > MOST => {
                Err(ModelError::LimitExceeded { limit: "cells" })
            }
            Some((rows, columns)) => clear(source, &rows, &columns.iter().collect::<Vec<_>>()),
            None => return Vec::new(),
        };
        self.proposed(changes)
    }

    /// The cell below or beside a point of the grid. `top` is how far the point is below the top of
    /// `line`, `x` where it is in the window.
    fn cell_at(&self, mut line: usize, mut top: f32, height: f32, x: f32) -> Option<Place> {
        let last = self.line_count().checked_sub(1)?;
        let mut heights = self.detail_heights(height);
        while top < 0.0 && line > 0 {
            line -= 1;
            top += heights(line);
        }
        while line < last && top >= heights(line) {
            top -= heights(line);
            line += 1;
        }
        // The details of a row count as the row.
        let line = (0..=line).rev().find(|l| self.place(*l, 0).is_some())?;
        let inside = x - self.frame[0];
        let views = || self.arrangement().iter().filter(|v| v.visible);
        let frozen: f32 = views().filter(|v| v.frozen).map(|v| v.width).sum();
        let at = if inside < self.lead + frozen {
            inside
        } else {
            x - self.rows_at
        };
        let mut left = self.lead;
        let mut found = 0;
        for (column, view) in views().enumerate() {
            if at >= left {
                found = column;
            }
            left += view.width;
        }
        self.place(line, found)
    }

    /// The height of each line: those of details are measured when they are drawn.
    fn detail_heights(&self, row: f32) -> impl FnMut(usize) -> f32 + '_ {
        move |line| {
            let detail = self.detail_at(line);
            detail.map_or(row, |id| self.tall.get(id).copied().unwrap_or(row))
        }
    }

    /// Remembers the cell of the cursor before a press moves it.
    pub(super) fn before_press(&mut self) {
        self.block.before = self.cursor();
    }

    /// Lets a press move the corner instead of the cursor, when the user asked for that.
    pub(super) fn press_corner(&mut self, shift: bool) {
        if !self.block.on || !(shift || self.block.extending) {
            self.block.corner = None;
            return;
        }
        self.block.extending = false;
        let Some((before, now)) = self.block.before.take().zip(self.cursor()) else {
            return;
        };
        if self.select_row(&before.0) {
            self.column = Some(before.1.clone());
            self.block.corner = Some((now, before));
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// The keys of a grid whose blocks can be selected. `None` leaves the key to the grid.
    pub(super) fn block_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> Option<bool> {
        let mods = event.mods;
        let command = mods.cmd || mods.ctrl;
        let state = (self.get_mut)(s);
        if !state.block.on || mods.alt {
            return None;
        }
        match &event.key {
            Key::Up | Key::Down | Key::Left | Key::Right if mods.shift => {
                state.extend(&event.key, command, tx);
            }
            Key::Delete | Key::Backspace if !command => {
                let changes = self.with(s, DataGridState::clear_block);
                self.edited(s, changes, tx);
            }
            Key::Escape if !command => {
                if state.block_area().is_none_or(Area::one) {
                    return None;
                }
                state.block.corner = None;
            }
            _ if event.is_command('a') => state.select_everything(),
            _ if event.is_command('d') => self.fill(s, Toward::Down, tx),
            _ if event.is_command('r') => self.fill(s, Toward::Right, tx),
            Key::Text(typed) if !command && !typed.trim().is_empty() => {
                let typed = typed.clone();
                state.reveal_column(tx);
                if !self.open_with(s, Some(&typed), tx) {
                    return None;
                }
            }
            _ => return None,
        }
        self.report_block(s, tx);
        Some(true)
    }

    /// Fills the block and proposes the changes.
    fn fill(&self, s: &mut S, toward: Toward, tx: &mut Tx) {
        let changes = self.with(s, |state, source| state.fill_block(source, toward));
        self.edited(s, changes, tx);
    }

    /// Reports the block if the host does not know it yet.
    pub(super) fn report_block(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let cursor = state.cursor();
        let corner = state.block.corner.take();
        // A cursor that comes back to its cell later starts anew.
        state.block.corner = corner.filter(|(_, at)| Some(at) == cursor.as_ref());
        let block = state.block();
        if state.block.told == block {
            return;
        }
        state.block.told.clone_from(&block);
        state.block.refused.clear();
        if let Some(block) = block {
            self.send(s, DataGridEvent::BlockChanged(block), tx);
        }
    }

    /// Asks the check of the host about changes. Whether all of them are accepted; otherwise the grid
    /// shows the first reason and marks the cells.
    pub(super) fn accepts(&self, s: &mut S, changes: &[CellChange]) -> bool {
        let Some(check) = &self.check else {
            return true;
        };
        let refusals: Vec<(Place, String)> = changes
            .iter()
            .filter_map(|c| {
                let reason = check(s, &c.row, &c.column, &c.after)?;
                Some(((c.row.clone(), c.column.clone()), reason))
            })
            .collect();
        let state = (self.get_mut)(s);
        state.block.refused = refusals.iter().map(|(place, _)| place.clone()).collect();
        let Some((_, reason)) = refusals.first() else {
            return true;
        };
        let texts = &self.texts;
        let count = self.words.as_ref();
        let count = count.map_or_else(String::new, |w| w.count(refusals.len()));
        let template = if refusals.len() == 1 {
            &texts.refused_one
        } else {
            &texts.refused_many
        };
        let words = fill(template, &[("reason", reason), ("count", &count)]);
        state.notice = Some(Notice::Words(words));
        false
    }

    /// Lets a drag over a row select a block, beginning in the cell of the press.
    pub(super) fn drag_block(&self, line: usize, row: El) -> El {
        let link = self.clone();
        row.on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
            let state = (link.get_mut)(s);
            // A press without a drag is one of the table.
            let still = drag.dx.abs().max(drag.dy.abs()) < 4.0;
            if drag.phase != Phase::Move || (still && state.block_area().is_none_or(Area::one)) {
                tx.live_only();
                return;
            }
            let from = state.cell_at(line, drag.start_y, drag.h, drag.window[0] - drag.dx);
            let to = state.cell_at(line, drag.y, drag.h, drag.window[0]);
            let Some((from, to)) = from.zip(to) else {
                return;
            };
            let told = state.block.told.take();
            state.select_block(&CellBlock { from, to });
            state.block.told = told;
            link.report_selection(s, tx);
            link.report_block(s, tx);
        })
    }

    /// The handle in the last corner of the block, which fills the cells that it is pulled over.
    pub(super) fn handle(&self, line: usize, height: f32, kit: &Kit) -> El {
        let layout = measures(kit);
        let tokens = kit.ext::<GridTokens>();
        // The sign is small, what takes the press is not.
        let area = layout.icon.small.max(layout.target / 2.0);
        let link = self.clone();
        el().key("fill")
            .pin(None, None, Some(0.0), Some(0.0))
            .size(area, area)
            .items_end()
            .justify_end()
            .cursor(rune::Cursor::ResizeNwse)
            .touch_drags_at_once()
            .a11y_hidden()
            .child(
                el().size(layout.space.related, layout.space.related)
                    .fill(tokens.focus),
            )
            .on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
                let state = (link.get_mut)(s);
                match drag.phase {
                    Phase::Move => {
                        let top = height - drag.h + drag.y;
                        let to = state.cell_at(line, top, height, drag.window[0]);
                        state.block.reach = to;
                    }
                    Phase::Up => {
                        let reach = state.block.reach.take();
                        if let Some(to) = reach.filter(|_| !drag.cancelled()) {
                            link.pull(s, &to, tx);
                        }
                    }
                    _ => tx.live_only(),
                }
            })
    }

    /// Fills from the block to a cell and selects what was filled.
    fn pull(&self, s: &mut S, to: &Place, tx: &mut Tx) {
        let (changes, block) = self.with(s, |state, source| {
            state.notice = None;
            let area = state.block_area();
            let whole = area.and_then(|area| Some((area, area.toward(state.place_at(to)?)?)));
            let Some((area, (whole, toward))) = whole else {
                return (Vec::new(), None);
            };
            let changes = state.fill_area(source, area, whole, toward);
            let block = state
                .place(whole.lines[0], whole.columns[0])
                .zip(state.place(whole.lines[1], whole.columns[1]))
                .map(|(from, to)| CellBlock { from, to });
            (state.proposed(changes), block)
        });
        self.edited(s, changes, tx);
        if let Some(block) = block {
            (self.get_mut)(s).select_block(&block);
            (self.get_mut)(s).block.told = None;
        }
        self.report_block(s, tx);
    }

    /// What can be done with the block by pointer and finger.
    fn block_buttons(&self, state: &DataGridState, kit: &Kit) -> Vec<El> {
        let texts = &self.texts;
        let button = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
        };
        let key = |part: &str| format!("{}/block/{part}", state.key);
        let down = self.clone();
        let right = self.clone();
        let empties = self.clone();
        let extends = self.clone();
        let mut buttons = vec![
            button(&texts.fill_extend)
                .pressed(state.block.extending)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    let state = (extends.get_mut)(s);
                    state.block.extending = !state.block.extending;
                    let key = state.key.clone();
                    tx.focus(key, false);
                })
                .build(kit)
                .key(key("extend")),
            button(&texts.fill_down)
                .on_press(move |s: &mut S, tx: &mut Tx| down.fill(s, Toward::Down, tx))
                .build(kit)
                .key(key("down")),
            button(&texts.fill_right)
                .on_press(move |s: &mut S, tx: &mut Tx| right.fill(s, Toward::Right, tx))
                .build(kit)
                .key(key("right")),
            button(&texts.fill_clear)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    let changes = empties.with(s, DataGridState::clear_block);
                    empties.edited(s, changes, tx);
                })
                .build(kit)
                .key(key("empty")),
        ];
        buttons.extend(self.chart_button(state, kit));
        buttons
    }

    /// The bar below the table: what the block adds up to, and what can be done with it by pointer and
    /// finger.
    pub(super) fn block_bar(&self, s: &S, format: Option<&Format>, kit: &Kit) -> Option<El> {
        let state = (self.get)(s);
        let source = (self.source)(s);
        let size = state.block_area().map(|area| {
            [
                state.rows_of(area.lines).count(),
                area.columns[1] - area.columns[0] + 1,
            ]
        })?;
        let texts = kit.ext::<GridTexts>();
        let tokens = kit.ext::<GridTokens>();
        let layout = measures(kit);
        let way = Words::of(kit);
        let words = |words: String| {
            text(words)
                .readable(kit)
                .font(caption(kit))
                .color(tokens.total_text)
                .single_line()
        };
        let block = fill(
            &texts.block,
            &[
                ("rows", &way.count(size[0])),
                ("columns", &way.count(size[1])),
            ],
        );
        let mut facts = vec![words(block)];
        if let Some(known) = state.facts(source) {
            let columns = state.block_cells(source).map(|(_, columns)| columns);
            let column = columns.and_then(|c| c.first().map(|c| c.id.clone()));
            let written = |value: &CellValue| match &column {
                Some(id) => way.total(format, id, None, value),
                None => way.sum(value),
            };
            let count = way.count(known.filled);
            facts.push(words(fill(&texts.block_filled, &[("count", &count)])));
            for (template, value) in [
                (&texts.block_sum, &known.sum),
                (&texts.block_mean, &known.mean),
            ] {
                let value = value.as_ref().map(written);
                facts.extend(value.map(|v| words(fill(template, &[("value", &v)]))));
            }
        }
        let buttons = self.block_buttons(state, kit);
        let bar = row()
            .key(format!("{}/block", state.key))
            .role("group")
            .label(texts.block_bar.clone())
            .flex_wrap()
            .items_center()
            .gap(layout.space.group)
            .px(layout.space.panel)
            .py(layout.space.control)
            .self_stretch()
            .fill(tokens.total_bg)
            .border_sides([layout.shape.line, 0.0, 0.0, 0.0], tokens.line)
            .child(row().flex_wrap().gap(layout.space.group).children(facts))
            .child(
                row()
                    .flex_wrap()
                    .gap(layout.space.control)
                    // On a phone the buttons take several lines.
                    .shrink()
                    .min_w(0.0)
                    .children(buttons),
            );
        Some(bar)
    }
}
