//! `DataGrid`: draws a [`DataGridState`] with Rune's table and turns input into events.

use crate::view::tokens::Readable;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Align, Color, El, PointerButton, PointerEvent, ScrollFade, Tx, col, el, text};
use rune_kit::{ColumnResizeMode, Kit, Table, TableColumn, TableRowNesting, TableStyle};

use super::link::{CellEdit, Link};
use super::looks::{self, over};
use super::painter::{Details, Painter, Render};
use super::state::{DataGridEvent, DataGridState, Notice};
use super::ticks::{self, BOXES};
use super::totals;
use super::words::{Format, Words};
use crate::model::base::effort::{Room, name};
use crate::model::base::{Id, Loadable};
use crate::model::grid::{CellValue, Editor, PlanRow, ReadLimits, RowSource, WriteOptions};
use crate::view::messages::{GridTexts, Messages};
use crate::view::patterns::{StatePanel, loadable, people};
use crate::view::tokens::{Design, GridFormatTokens, GridTokens, WidthClass, caption, measures};

/// A table of the host's rows that the user can sort, arrange, select and edit.
///
/// # Paste
///
/// The paste keys work wherever the grid stands. A paste that does not come as a key, such as from
/// the Edit menu of a window or from a browser, reaches only the root of the window, because Rune
/// calls `on_paste` there alone. A host whose grid is not the root hands it on from its root:
/// `.on_paste(|s, text, tx| { orders_grid().take_paste(s, text, tx); })`.
#[must_use = "build gives the element"]
pub struct DataGrid<S, R> {
    pub(super) link: Link<S, R>,
    pub(super) name: String,
    pub(super) pending: BTreeSet<Id>,
    pub(super) render: Option<Render>,
    pub(super) format: Option<Format>,
    data: Loadable<()>,
    totals: bool,
    /// Whether the edges fade where more rows or columns are hidden.
    fades: bool,
    pub(super) details: Option<Details<S>>,
    pub(super) cards: bool,
}

impl<S: 'static, R: RowSource + 'static> DataGrid<S, R> {
    /// The grid named `name` to assistive technology. `get` and `get_mut` find its state, `source`
    /// the rows.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> DataGrid<S, R> {
        DataGrid {
            link: Link::new(get, get_mut, source),
            name: name.into(),
            pending: BTreeSet::new(),
            render: None,
            format: None,
            data: Loadable::Ready(()),
            totals: true,
            fades: false,
            details: None,
            cards: false,
        }
    }

    /// Where its cells are.
    #[cfg(feature = "marks")]
    pub(in crate::view) fn cells(&self) -> super::places::GridCells<S, R> {
        super::places::GridCells {
            link: self.link.clone(),
            cards: self.cards,
            rows: std::cell::OnceCell::new(),
        }
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Rows whose change the host has not decided yet.
    pub fn pending(mut self, rows: impl IntoIterator<Item = Id>) -> Self {
        self.pending = rows.into_iter().collect();
        self
    }

    /// Fades the edges where more rows or columns are hidden, for a small table.
    pub(super) fn fading(mut self) -> Self {
        self.fades = true;
        self
    }

    /// Draws cells in the host's way; `None` gives the usual text.
    pub fn render(mut self, f: impl Fn(&Id, &CellValue, &Kit) -> Option<El> + 'static) -> Self {
        self.render = Some(Rc::new(f));
        self
    }

    /// Writes values in the host's way, such as with its decimal comma.
    pub fn format(mut self, f: impl Fn(&Id, &CellValue) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }

    /// An editor of the host for a column, such as a list to choose from. It gets the value of the cell
    /// and ends with the handlers of [`CellEdit`]. The element that it gives takes the focus.
    pub fn editor(
        mut self,
        column: Id,
        f: impl Fn(&CellValue, &Kit, CellEdit) -> El + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.link.editors).insert(column, Rc::new(f));
        self
    }

    /// Gives every row details, which its sign, a double press and Alt with the down key open below it.
    /// `f` draws those of a row as high as they need to be. A row with rows below it has none, because
    /// its sign opens those.
    pub fn details(mut self, f: impl Fn(&S, &Id, &Kit) -> El + 'static) -> Self {
        self.details = Some(Rc::new(f));
        self.link.details = true;
        self
    }

    /// Asks the host about every value before it is proposed: row, column and value. With a reason
    /// for one cell nothing is proposed, the grid shows the reason and marks the cell.
    pub fn check(
        mut self,
        f: impl Fn(&S, &Id, &Id, &CellValue) -> Option<String> + 'static,
    ) -> Self {
        self.link.check = Some(Rc::new(f));
        self
    }

    /// Offers a chart of the selected block and gives its description to the host, which draws it. Each is
    /// a chart of its own, so the host makes a new chart state for it.
    #[cfg(feature = "charts-core")]
    pub fn on_chart(
        mut self,
        f: impl Fn(&mut S, crate::model::chart::ChartSpec, &mut Tx) + 'static,
    ) -> Self {
        self.link.charts = Some(Rc::new(f));
        self
    }

    /// Whether the rows are there; the grid shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Whether the totals of the columns that have an aggregate stay below the table; on unless
    /// turned off.
    pub fn totals(mut self, on: bool) -> Self {
        self.totals = on;
        self
    }

    /// The most text that a paste may bring.
    pub fn paste_limits(mut self, limits: ReadLimits) -> Self {
        self.link.limits = limits;
        self
    }

    /// How copied text is written.
    pub fn copy_options(mut self, options: WriteOptions) -> Self {
        self.link.options = options;
        self
    }

    /// Pastes text that the root of the window got, if the focus is in the grid; see
    /// [the paste](DataGrid#paste). Whether the grid took the text.
    pub fn take_paste(&self, s: &mut S, text: &str, tx: &mut Tx) -> bool {
        let key = &(self.link.get)(s).key;
        let focused = tx.focused().is_some_and(|focused| focused == key);
        if focused {
            self.link.paste(s, text, tx);
        }
        focused
    }

    /// The element, which takes the size its parent gives it.
    pub fn build(mut self, s: &S, kit: &Kit) -> El {
        self.link.texts = Rc::new((*kit.ext::<GridTexts>()).clone());
        self.link.words = Some(Rc::new(Words::of(kit)));
        let state = (self.link.get)(s);
        let messages = kit.ext::<Messages>();
        let key = state.key.clone();
        if !matches!(self.data, Loadable::Ready(())) {
            return loadable(format!("{key}/state"), &self.data, kit, |()| el());
        }
        if state.error().is_some() {
            return StatePanel::failed(format!("{key}/state")).build(kit);
        }
        if state.line_count() == 0 {
            let place = format!("{key}/state");
            // A provider counts only what passes its filters.
            let asked = state.provided && state.config().is_filtered();
            let none = (self.link.source)(s).is_empty() && !asked;
            let panel = if none {
                StatePanel::empty(place)
            } else {
                StatePanel::no_results(place)
            };
            return panel.build(kit);
        }
        let notice = state.notice.as_ref().map(|notice| match notice {
            Notice::Misfit => &messages.grid_paste_shape,
            Notice::Invalid => &messages.grid_paste_invalid,
            Notice::Limit => &messages.grid_paste_limit,
            Notice::Words(words) => words,
        });
        let invalid = state.editing.as_ref().is_some_and(|e| e.invalid);
        let notice = notice.or(invalid.then_some(&messages.grid_invalid));
        let (keys, pastes) = (self.link.clone(), self.link.clone());
        let lead = ticks::lead(state, kit);
        let mut root = col()
            .key(format!("{key}/root"))
            .fill(kit.c.bg_base)
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .on_layout_tx({
                let (link, breakpoint) = (self.link.clone(), kit.ext::<Design>().breakpoint);
                move |s: &mut S, [x, _, width, _], tx| {
                    let state = (link.get_mut)(s);
                    // Open details are as wide as the grid, so another width draws them again.
                    let same = (state.frame[1] - width).abs() < 0.5;
                    let still = state.opened.is_empty() || same;
                    state.frame = [x, width];
                    state.lead = lead;
                    let narrow = breakpoint.class(width) == WidthClass::Narrow;
                    let turned = std::mem::replace(&mut state.narrow, narrow) != narrow;
                    let spread = state.spread();
                    if still && !turned && !spread {
                        tx.live_only();
                    }
                }
            })
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_paste(move |s: &mut S, text, tx| pastes.paste(s, text, tx));
        if let Some(notice) = notice {
            root = root.child(
                text(notice.clone())
                    .readable(kit)
                    .key(format!("{key}/notice"))
                    .role("alert")
                    .font(caption(kit))
                    .color(kit.c.danger.fg)
                    .padding(measures(kit).space.panel),
            );
        }
        // Without a height of its own the table would build no rows.
        let format = self.format.clone();
        let band = self
            .totals
            .then(|| totals::band(state, kit, format.as_ref()));
        let as_cards = self.cards && state.narrow;
        // Cards have no block of cells.
        let block = if as_cards {
            None
        } else {
            self.link.block_bar(s, self.format.as_ref(), kit)
        };
        let above = as_cards.then(|| self.link.cards_bar(s, kit)).flatten();
        let table = if as_cards {
            self.card_table(s, kit)
        } else {
            self.table(s, kit)
        };
        root.children(above)
            .child(table.grow(1.0).min_h(0.0).self_stretch())
            .children(band.flatten())
            .children(block)
    }

    fn table(self, s: &S, kit: &Kit) -> El {
        let link = self.link;
        let state = (link.get)(s);
        let views = state.arrangement();
        let frozen = views.iter().filter(|v| v.visible && v.frozen).count();
        let boxes = state.ticks.on;
        let style = table_style(state, kit);
        let header = style.header_height;
        let (get, get_mut, len, ids) = (link.clone(), link.clone(), link.clone(), link.clone());
        let mut table = Table::new(
            move |s: &S| &(get.get)(s).table,
            move |s: &mut S| &mut (get_mut.get_mut)(s).table,
            move |s: &S| (len.get)(s).line_count(),
            move |s: &S, line| Cow::Owned((ids.get)(s).line_key(line).into_owned()),
        )
        .name(self.name)
        .selectable_cells(true)
        .style(style)
        .scroll_wide(true)
        .virtual_columns(true)
        .frozen_columns(frozen + usize::from(boxes))
        .resize_mode(ColumnResizeMode::Single)
        .keyboard_resize(true);
        if self.fades {
            let wide = measures(kit).space.section;
            table = table.scroll_fade(ScrollFade::strength(wide));
        }
        if boxes {
            table = table.column(ticks::column(kit));
        }
        table = with_columns(table, state);
        table = with_heads(table, &link, state, &style, kit);
        // Rows have levels only where there are groups, rows below rows, or details.
        let nested = state.grouped() || state.is_tree() || link.details;
        if nested {
            table = with_levels(table, &link, state, style.row_height);
        }
        let painter = Painter {
            link: link.clone(),
            kit: kit.clone(),
            pending: self.pending,
            render: self.render,
            format: self.format,
            words: Rc::new(Words::of(kit)),
            details: self.details,
            room: Rc::new(Room::new()),
            wraps: false,
        };
        let pinned = painter.clone();
        let rows = link.clone();
        let row_kit = kit.clone();
        let fits = link.clone();
        let (sorts, orders, sizes, selects, opens) =
            (link.clone(), link.clone(), link.clone(), link.clone(), link);
        let table = table
            .cell(move |s: &S, line, column| painter.cell(s, line, column))
            .row(move |s: &S, line, element| {
                rows.dress_row(s, line, element, style.row_height, &row_kit)
            })
            .on_sort(move |s: &mut S, column, direction, tx| {
                (sorts.get_mut)(s).sort_by(column, direction);
                sorts.arranged(s, tx);
            })
            .on_reorder(move |s: &mut S, _, _, tx| {
                (orders.get_mut)(s).reorder();
                orders.arranged(s, tx);
            })
            .on_column_resize_end(move |s: &mut S, widths, tx| {
                (sizes.get_mut)(s).resize(widths);
                sizes.arranged(s, tx);
            })
            // Rune's own reset of a width reports nothing (`DGR-032`).
            .on_column_fit(move |s: &mut S, column, tx| {
                if (fits.get_mut)(s).fit(&Id::new(column)) {
                    fits.arranged(s, tx);
                }
            })
            .on_select(move |s: &mut S, key, tx| {
                let state = (selects.get_mut)(s);
                // A press on the details of a row is one on the row.
                if let Some(row) = key.strip_prefix("d/") {
                    state.table.select(state.row_key(&Id::new(row)));
                }
                if let Some(column) = state.pressed.take() {
                    state.column = Some(column);
                } else if state.column.is_none() {
                    state.step_column(true);
                }
                state.press_corner(tx.mods().shift);
                selects.keep_editor(s, tx);
                selects.report_selection(s, tx);
                selects.report_block(s, tx);
            })
            .on_open(move |s: &mut S, _, tx| opens.open(s, tx))
            .build(s, kit);
        // Rune calls a table with levels a tree grid; the role of the grid stays `grid` (`DGR-039`).
        let table = if nested { table.role("grid") } else { table };
        looks::with_pinned(table, s, &pinned, header, kit)
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// The level of a line, and whether what belongs to it is shown.
    fn level(&self, state: &DataGridState, line: usize) -> TableRowNesting {
        if state.detail_at(line).is_some() {
            return TableRowNesting::leaf(0).span_columns(true);
        }
        let depth = state.line(line).map_or(0, |l| l.depth);
        TableRowNesting::new(depth, self.opens(state, line))
    }

    /// Whether what belongs to a line is shown; `None` where nothing does.
    pub(super) fn opens(&self, state: &DataGridState, line: usize) -> Option<bool> {
        let open = state.line(line).and_then(|l| l.open);
        let row = state.row_of(&state.line_key(line));
        let details = row.filter(|_| self.details && open.is_none());
        open.or(details.map(|row| state.opened.contains(&row)))
    }

    /// The colors of a row and its cells, and the presses that the grid hears. Rune has no public way
    /// to the cells of a row, so this goes through `El::children`, which it hides from its
    /// documentation.
    fn dress_row(&self, s: &S, line: usize, row: El, height: f32, kit: &Kit) -> El {
        let state = (self.get)(s);
        if let Some(id) = state.detail_at(line) {
            let color = over(kit.c.bg_base, kit.ext::<GridTokens>().stripe);
            return self.measure_details(id.clone(), row.fill(color).hover(color));
        }
        let tokens = kit.ext::<GridTokens>();
        let planned = state.planned(line);
        let own = state.ticks.on || state.block.on;
        let id = state.row_of(&state.line_key(line));
        let selected = if state.ticks.on {
            id.as_ref()
                .is_some_and(|id| state.ticks.picked.contains(id))
        } else {
            state.table.is_selected(&state.line_key(line)) && !state.block.on
        };
        // Opaque, so that the frozen cells have the same color as the others.
        let mut base = kit.c.bg_base;
        // A selected row keeps the color of the selection.
        let mut row = if selected {
            base = over(base, tokens.selection);
            row.fill(base)
        } else if matches!(planned.as_deref(), Some(PlanRow::Group { .. })) {
            base = over(base, tokens.total_bg);
            row.fill(base).hover(tokens.row_hover)
        } else if own {
            // The table colors the row of its cursor, which is not the selection here.
            row.fill(kit.c.bg_base).hover(tokens.row_hover)
        } else {
            row.hover(tokens.row_hover)
        };
        if state.ticks.on {
            row = row.a11y_selected(selected);
        }
        let data = match planned.as_deref() {
            Some(PlanRow::Data { row }) => Some(*row),
            _ => None,
        };
        let cells = std::mem::take(&mut row.children);
        let cells = cells.into_iter().map(|cell| {
            let cell = touchable(cell, height, kit);
            self.dress_cell(s, (line, data), cell, (base, own), height, kit)
        });
        let link = self.clone();
        let row =
            row.children(cells.collect::<Vec<_>>())
                .on_layout_tx(move |s: &mut S, [x, ..], tx| {
                    (link.get_mut)(s).rows_at = x;
                    tx.live_only();
                });
        if state.block.on && data.is_some() {
            self.drag_block(line, row)
        } else {
            row
        }
    }

    /// Lets the row of details say how high it is.
    fn measure_details(&self, id: Id, row: El) -> El {
        let link = self.clone();
        row.on_layout_tx(move |s: &mut S, [.., height], tx| {
            (link.get_mut)(s).tall.insert(id.clone(), height);
            tx.live_only();
        })
    }

    /// Colors a cell and makes it say that it was pressed: Rune's table names the row alone.
    fn dress_cell(
        &self,
        s: &S,
        (line, data): (usize, Option<usize>),
        cell: El,
        (base, own): (Color, bool),
        height: f32,
        kit: &Kit,
    ) -> El {
        let state = (self.get)(s);
        let Some(key) = cell.key_ref() else {
            return cell;
        };
        if key == BOXES {
            let cell = cell.px(0.0).justify_center();
            return if own { cell.fill(base) } else { cell };
        }
        let found = state.arrangement().iter().find(|v| v.id.as_str() == key);
        let Some(view) = found else { return cell };
        let source = (self.source)(s);
        let there = data.filter(|at| *at < source.len() && !state.is_missing(source, *at));
        let look = there.and_then(|at| state.look(&view.id, &source.value(at, &view.id)));
        // Frozen cells cover the others, so they carry the color of the row themselves.
        let mut cell = if own && view.frozen {
            cell.fill(base)
        } else {
            cell
        };
        cell = looks::dress(cell, look.as_ref(), base, view.width, kit);
        if state.block.on {
            cell = self.mark_block(state, line, &view.id, cell, (base, height), kit);
        }
        if let Some(at) = there.filter(|_| !state.presence().is_empty()) {
            let who: Vec<_> = state.others_at(source.id(at), &view.id).collect();
            let left = align_of(state, &view.id) == Align::End;
            cell = cell.children(people::over_cell(kit, &who, left));
        }
        let (link, column) = (self.clone(), view.id.clone());
        cell.on_any_press(move |s: &mut S, button, at: PointerEvent, tx| {
            if button == PointerButton::Primary && within(at) {
                let state = (link.get_mut)(s);
                state.pressed = Some(column.clone());
                state.before_press();
            }
            tx.live_only();
        })
    }

    /// Shows how a cell stands to the selected block.
    fn mark_block(
        &self,
        state: &DataGridState,
        line: usize,
        column: &Id,
        cell: El,
        (base, height): (Color, f32),
        kit: &Kit,
    ) -> El {
        let part = state.part(line, column);
        let tokens = kit.ext::<GridTokens>();
        let formats = kit.ext::<GridFormatTokens>();
        let strong = measures(kit).shape.line_strong;
        let mut cell = cell;
        if part.inside || part.reached {
            let color = if part.inside {
                formats.block
            } else {
                formats.block_fill
            };
            let content = std::mem::take(&mut cell.children);
            let wash = el()
                .key("block")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(color)
                .a11y_hidden();
            cell = cell.child(wash).children(content);
        }
        let edges = part.edges.map(|on| if on { strong } else { 0.0 });
        if part.refused {
            cell = cell.border(strong, tokens.error).fill(base);
        } else if part.edges.contains(&true) {
            cell = cell.border_sides(edges, tokens.focus);
        }
        if part.inside {
            cell = cell.a11y_selected(true);
        }
        if part.handle {
            cell = cell.child(self.handle(line, height, kit));
        }
        cell
    }
}

/// Makes the sign that opens a row as large as a finger needs it, where fingers are used.
pub(super) fn touchable(mut cell: El, height: f32, kit: &Kit) -> El {
    let target = measures(kit).target;
    if target > 0.0 {
        for child in &mut cell.children {
            if child.key_ref() == Some("chevron") {
                let sign = std::mem::replace(child, el());
                *child = sign.size(target, height).min_w(target);
            }
        }
    }
    cell
}

/// Whether the press was on the element that observed it.
pub(super) fn within(at: PointerEvent) -> bool {
    at.x >= 0.0 && at.y >= 0.0 && at.x < at.w && at.y < at.h
}

/// Adds the columns of the grid in the order they are shown.
fn with_columns<S: 'static>(mut table: Table<S>, state: &DataGridState) -> Table<S> {
    for view in state.arrangement() {
        let Some(spec) = state.column_spec(&view.id) else {
            continue;
        };
        let mut column = TableColumn::new(spec.id.as_str(), name(&spec.title))
            .width(spec.width)
            .align(align_of(state, &spec.id))
            .label(state.column_name(&spec.id, &spec.title))
            .resizable(true);
        if state.can.sort {
            column = column.sortable();
        }
        table = table.column(column);
    }
    table
}

/// Where the values of a column stand.
pub(super) fn align_of(state: &DataGridState, column: &Id) -> Align {
    let editor = state.column_spec(column).and_then(|c| c.editor);
    match editor {
        Some(Editor::Integer | Editor::Decimal | Editor::Float) => Align::End,
        None if state.numeric.contains(column) => Align::End,
        _ => Align::Start,
    }
}

/// Gives the column of the boxes its box, and the columns of a group the title of the group.
fn with_heads<S: 'static, R: RowSource + 'static>(
    table: Table<S>,
    link: &Link<S, R>,
    state: &DataGridState,
    style: &TableStyle,
    kit: &Kit,
) -> Table<S> {
    if !state.ticks.on && !state.has_groups() {
        return table;
    }
    let (link, _) = (link.clone(), kit);
    let (pad, height) = (style.cell_pad, style.header_height);
    table.header_cell(move |s: &S, column, kit| {
        if column == BOXES {
            return Some(link.head_box(s, kit));
        }
        let state = (link.get)(s);
        let column = Id::new(column);
        if !state.has_groups() {
            return None;
        }
        looks::head(state, &column, align_of(state, &column), pad, height, kit)
    })
}

/// Gives rows their levels and the signs that open and close them.
fn with_levels<S: 'static, R: RowSource + 'static>(
    mut table: Table<S>,
    link: &Link<S, R>,
    state: &DataGridState,
    height: f32,
) -> Table<S> {
    let (levels, folds) = (link.clone(), link.clone());
    if let Some(first) = state.first_column() {
        table = table.tree_column(first.as_str());
    }
    table = table
        .row_nesting(move |s: &S, line| levels.level((levels.get)(s), line))
        .on_toggle(move |s: &mut S, key, open, tx| folds.fold(s, key, open, tx));
    if link.details {
        let heights = link.clone();
        // Details are as high as their content, any other row has the height of all.
        table = table
            .virtual_row_heights(move |s: &S, line| {
                let detail = (heights.get)(s).detail_at(line).is_some();
                (!detail).then_some(height)
            })
            .virtual_row_heights_version((state.revision, state.opened.clone(), height.to_bits()));
    }
    table
}

/// What Rune's table takes from the tokens. It has no place for `header_bg` and `pinned_edge`:
/// it fills the header with the base color and draws the edge of the frozen columns as a line.
pub(super) fn table_style(state: &DataGridState, kit: &Kit) -> TableStyle {
    let tokens = kit.ext::<GridTokens>();
    let row = kit.text_size(tokens.row_height);
    TableStyle {
        header_text: tokens.header_text,
        rule: tokens.line,
        selected: tokens.selection,
        stripe: tokens.stripe,
        row_height: row,
        // The header is a line higher than a row, and has a second line for the titles of groups.
        header_height: row * if state.has_groups() { 1.5 } else { 1.0 }
            + measures(kit).shape.line_strong,
        ..TableStyle::from_kit(kit)
    }
}
