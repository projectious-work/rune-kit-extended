//! `DataGrid`: draws a [`DataGridState`] with Rune's table and turns input into events.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Align, El, PointerButton, PointerEvent, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Cell, ColumnResizeMode, Kit, Table, TableColumn, TableRowNesting, TableStyle, TextInput, glyphs,
};

use super::link::{CellEdit, Link};
use super::state::{DataGridEvent, DataGridState, Notice};
use super::totals;
use crate::model::base::effort::bounded;
use crate::model::base::{Id, Loadable};
use crate::model::grid::{CellValue, Editor, PlanRow, ReadLimits, RowSource, WriteOptions};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{StatePanel, loadable};
use crate::view::tokens::{Design, GridTokens, WidthClass};
use crate::view::tokens::{caption, measures};

/// Draws the value of a cell in the host's way; `None` for the usual text.
type Render = Rc<dyn Fn(&Id, &CellValue, &Kit) -> Option<El>>;
pub(super) type Format = Rc<dyn Fn(&Id, &CellValue) -> String>;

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
            cards: false,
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
    pub fn build(self, s: &S, kit: &Kit) -> El {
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
            let config = state.config();
            // A provider counts only what passes its filters.
            let asked = state.provided && !(config.filters.is_empty() && config.search.is_empty());
            let none = (self.link.source)(s).is_empty() && !asked;
            let panel = if none {
                StatePanel::empty(place)
            } else {
                StatePanel::no_results(place)
            };
            return panel.build(kit);
        }
        let notice = state.notice.map(|notice| match notice {
            Notice::Misfit => &messages.grid_paste_shape,
            Notice::Invalid => &messages.grid_paste_invalid,
            Notice::Limit => &messages.grid_paste_limit,
        });
        let invalid = state.editing.as_ref().is_some_and(|e| e.invalid);
        let notice = notice.or(invalid.then_some(&messages.grid_invalid));
        let (keys, pastes) = (self.link.clone(), self.link.clone());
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
                    state.frame = [x, width];
                    let narrow = breakpoint.class(width) == WidthClass::Narrow;
                    if std::mem::replace(&mut state.narrow, narrow) == narrow {
                        tx.live_only();
                    }
                }
            })
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_paste(move |s: &mut S, text, tx| pastes.paste(s, text, tx));
        if let Some(notice) = notice {
            root = root.child(
                text(notice.clone())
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
        let sorts = as_cards.then(|| self.link.sort_bar(state, kit)).flatten();
        let table = if as_cards {
            self.card_table(s, kit)
        } else {
            self.table(s, kit)
        };
        root.children(sorts)
            .child(table.grow(1.0).min_h(0.0).self_stretch())
            .children(band.flatten())
    }

    fn table(self, s: &S, kit: &Kit) -> El {
        let link = self.link;
        let state = (link.get)(s);
        let views = state.arrangement();
        let frozen = views.iter().filter(|v| v.visible && v.frozen).count();
        let (get, get_mut, len, ids) = (link.clone(), link.clone(), link.clone(), link.clone());
        let mut table = Table::new(
            move |s: &S| &(get.get)(s).table,
            move |s: &mut S| &mut (get_mut.get_mut)(s).table,
            move |s: &S| (len.get)(s).line_count(),
            move |s: &S, line| Cow::Owned((ids.get)(s).line_key(line).into_owned()),
        )
        .name(self.name)
        .style(table_style(kit))
        .scroll_wide(true)
        .virtual_columns(true)
        .frozen_columns(frozen)
        .resize_mode(ColumnResizeMode::Single)
        .keyboard_resize(true);
        table = with_columns(table, state);
        // Rows have levels only where there are groups.
        let grouped = state.grouped();
        if grouped {
            let (levels, folds) = (link.clone(), link.clone());
            table = table
                .row_nesting(move |s: &S, line| {
                    let line = (levels.get)(s).line(line);
                    line.map_or(TableRowNesting::leaf(0), |l| {
                        TableRowNesting::new(l.depth, l.open)
                    })
                })
                .on_toggle(move |s: &mut S, key, open, tx| folds.fold(s, key, open, tx));
        }
        let tokens = kit.ext::<GridTokens>();
        let (groups, total, hover) = (link.clone(), tokens.total_bg, tokens.row_hover);
        let painter = Painter {
            link: link.clone(),
            kit: kit.clone(),
            pending: self.pending,
            render: self.render,
            format: self.format,
        };
        let fits = link.clone();
        let (sorts, orders, sizes, selects, opens) =
            (link.clone(), link.clone(), link.clone(), link.clone(), link);
        let table = table
            .cell(move |s: &S, line, column| painter.cell(s, line, column))
            .row(move |s: &S, line, element| {
                let state = (groups.get)(s);
                let group = matches!(state.planned(line).as_deref(), Some(PlanRow::Group { .. }));
                // A selected row keeps the color of the selection.
                let element = if state.table.is_selected(&state.line_key(line)) {
                    element
                } else if group {
                    element.fill(total).hover(hover)
                } else {
                    element.hover(hover)
                };
                groups.hear_presses(state, element)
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
            .on_select(move |s: &mut S, _, tx| {
                let state = (selects.get_mut)(s);
                if let Some(column) = state.pressed.take() {
                    state.column = Some(column);
                } else if state.column.is_none() {
                    state.step_column(true);
                }
                selects.keep_editor(s, tx);
                selects.report_selection(s, tx);
            })
            .on_open(move |s: &mut S, _, tx| opens.open(s, tx))
            .build(s, kit);
        // Rune calls a table with levels a tree grid; the role of the grid stays `grid` (`DGR-039`).
        if grouped { table.role("grid") } else { table }
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// Makes a row say which of its cells was pressed: Rune's table names the row alone. Rune
    /// has no public way to the cells of a row, so this goes through `El::children`, which it
    /// hides from its documentation.
    fn hear_presses(&self, state: &DataGridState, mut row: El) -> El {
        let cells = std::mem::take(&mut row.children);
        let cells = cells.into_iter().map(|cell| {
            let column = cell.key_ref().and_then(|key| {
                let found = state.column_spec(&Id::new(key));
                found.map(|c| c.id.clone())
            });
            let Some(column) = column else { return cell };
            let link = self.clone();
            cell.on_any_press(move |s: &mut S, button, at: PointerEvent, tx| {
                if button == PointerButton::Primary && within(at) {
                    (link.get_mut)(s).pressed = Some(column.clone());
                }
                tx.live_only();
            })
        });
        let link = self.clone();
        row.children(cells)
            .on_layout_tx(move |s: &mut S, [x, ..], tx| {
                (link.get_mut)(s).rows_at = x;
                tx.live_only();
            })
    }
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
        let numeric = matches!(
            spec.editor,
            Some(Editor::Integer | Editor::Decimal | Editor::Float)
        );
        let align = if numeric { Align::End } else { Align::Start };
        let mut column = TableColumn::new(spec.id.as_str(), &spec.title)
            .width(spec.width)
            .align(align)
            .resizable(true);
        if state.can.sort {
            column = column.sortable();
        }
        table = table.column(column);
    }
    table
}

/// What Rune's table takes from the tokens. It has no place for `header_bg` and `pinned_edge`:
/// it fills the header with the base color and draws the edge of the frozen columns as a line.
pub(super) fn table_style(kit: &Kit) -> TableStyle {
    let tokens = kit.ext::<GridTokens>();
    let row = kit.text_size(tokens.row_height);
    TableStyle {
        header_text: tokens.header_text,
        rule: tokens.line,
        selected: tokens.selection,
        stripe: tokens.stripe,
        row_height: row,
        // The header is a line higher than a row.
        header_height: row + measures(kit).shape.line_strong,
        ..TableStyle::from_kit(kit)
    }
}

/// Draws the cells.
pub(super) struct Painter<S, R> {
    pub(super) link: Link<S, R>,
    pub(super) kit: Kit,
    pub(super) pending: BTreeSet<Id>,
    pub(super) render: Option<Render>,
    pub(super) format: Option<Format>,
}

/// The value of one row in one column as it is shown. Without a drawing of its own it is text.
pub(super) struct Shown {
    pub(super) drawn: Option<El>,
    pub(super) label: String,
}

impl Shown {
    fn text(label: String) -> Shown {
        Shown { drawn: None, label }
    }

    fn drawn(drawn: El, label: String) -> Shown {
        let drawn = Some(drawn);
        Shown { drawn, label }
    }
}

impl From<Shown> for Cell {
    fn from(shown: Shown) -> Cell {
        match shown.drawn {
            Some(drawn) => Cell::el(drawn).label(shown.label),
            None => Cell::text(shown.label),
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Painter<S, R> {
    pub(super) fn text(&self, column: &Id, value: &CellValue) -> String {
        bounded(match &self.format {
            Some(format) => format(column, value),
            None => value.to_string(),
        })
    }

    fn cell(&self, s: &S, line: usize, column: &str) -> Cell {
        let state = (self.link.get)(s);
        let column = Id::new(column);
        match state.planned(line).as_deref() {
            Some(PlanRow::Data { row }) => self.data(s, state, *row, &column).into(),
            Some(PlanRow::Group {
                depth: _,
                column: by,
                value,
                count,
                aggregates,
            }) => {
                let first = state
                    .arrangement()
                    .iter()
                    .find(|v| v.visible)
                    .is_some_and(|v| v.id == column);
                if first {
                    let messages = self.kit.ext::<Messages>();
                    let label = match value {
                        CellValue::Missing => messages.grid_missing.clone(),
                        value => self.text(by, value),
                    };
                    let count = count.to_string();
                    let name = fill(
                        &messages.grid_group,
                        &[("label", &label), ("count", &count)],
                    );
                    return Cell::el(self.group_label(name.clone())).label(name);
                }
                let total = aggregates.iter().find(|(id, _)| *id == column);
                total.map_or_else(
                    || Cell::text(""),
                    |(id, value)| Cell::text(self.text(id, value)),
                )
            }
            None => Cell::text(""),
        }
    }

    pub(super) fn group_label(&self, name: String) -> El {
        let font = TextStyle {
            weight: 600.0,
            ..self.kit.ty.ui
        };
        self.label(name)
            .font(font)
            .color(self.kit.ext::<GridTokens>().total_text)
    }

    pub(super) fn label(&self, name: String) -> El {
        text(name)
            .font(self.kit.ty.ui)
            .color(self.kit.c.text_base)
            .single_line()
    }

    /// The place of a row that a provider has not given; it asks for the row when it comes into view.
    pub(super) fn missing(&self, state: &DataGridState, at: usize, failed: bool) -> Shown {
        let messages = self.kit.ext::<Messages>();
        // Words, not another color of the bar, tell a row that failed from one that is on its way.
        let (place, name) = if failed {
            let words = text(messages.grid_row_failed.clone())
                .font(caption(&self.kit))
                .color(self.kit.c.text_muted)
                .single_line();
            (words, &messages.grid_row_failed)
        } else {
            let bar = el()
                .w_full()
                .h(measures(&self.kit).space.related)
                .radius(self.kit.radius.xs)
                .fill(self.kit.ext::<GridTokens>().stripe);
            (bar, &messages.loading)
        };
        let link = self.link.clone();
        let place = place
            .key(format!("missing/{at}/{}", state.round))
            .on_mount(move |s: &mut S, tx: &mut Tx| link.need(s, at, tx));
        Shown::drawn(place, name.clone())
    }

    pub(super) fn data(&self, s: &S, state: &DataGridState, at: usize, column: &Id) -> Shown {
        let source = (self.link.source)(s);
        // The host may have replaced its rows without a refresh.
        if at >= source.len() {
            return Shown::text(String::new());
        }
        let tokens = self.kit.ext::<GridTokens>();
        if state.is_missing(source, at) {
            return self.missing(state, at, source.is_failed(at));
        }
        let id = source.id(at);
        if let Some(editing) = state
            .editing
            .as_ref()
            .filter(|e| e.row == *id && e.column == *column)
        {
            let place = format!("{}/editor", state.key);
            if let Some(editor) = self.link.editors.get(column) {
                let value = source.value(at, column);
                let editor = editor(&value, &self.kit, self.link.cell_edit()).key(place);
                return Shown::drawn(editor, String::new());
            }
            let edits = self.link.clone();
            let title = state.column_spec(column).map_or("", |c| &c.title);
            let input = TextInput::new(&editing.text)
                .plain()
                .width(None)
                .invalid(editing.invalid)
                .label(title)
                .on_edit_opt(move |s: &mut S| {
                    (edits.get_mut)(s).editing.as_mut().map(|e| &mut e.text)
                });
            let edge = if editing.invalid {
                tokens.error
            } else {
                tokens.focus
            };
            let layout = measures(&self.kit);
            // The field and its frame stay within the row.
            let inner = layout.size.row - 2.0 * layout.shape.line_strong;
            let input = input.height(inner).build(&self.kit).key(place).w_full();
            let away = self.link.clone();
            let frame = row()
                .w_full()
                .fill(self.kit.c.bg_base)
                .border(layout.shape.line_strong, edge)
                .on_any_press(move |s: &mut S, button, at, tx| {
                    if button == PointerButton::Primary && !within(at) {
                        away.leave(s, tx);
                    }
                });
            let frame = frame.radius(self.kit.radius.xs).child(input);
            return Shown::drawn(frame, String::new());
        }
        let value = source.value(at, column);
        let label = self.text(column, &value);
        let custom = self
            .render
            .as_ref()
            .and_then(|render| render(column, &value, &self.kit));
        let here = state
            .cursor()
            .is_some_and(|(r, c)| r == *id && c == *column);
        let first = state
            .arrangement()
            .iter()
            .find(|v| v.visible)
            .is_some_and(|v| v.id == *column);
        let pending = first && self.pending.contains(id);
        if custom.is_none() && !here && !pending {
            return Shown::text(label);
        }
        let layout = measures(&self.kit);
        let mut content = row().gap(layout.space.control).items_center().w_full();
        if pending {
            let name = self.kit.ext::<Messages>().grid_pending.clone();
            let sign = icon(&glyphs::CLOCK, layout.icon.small).color(tokens.pending);
            content = content.child(el().role("img").label(name).child(sign));
        }
        content = content.child(custom.unwrap_or_else(|| self.label(label.clone())));
        if here {
            content = content
                .border(layout.shape.line_strong, tokens.focus)
                .radius(self.kit.radius.xs);
        }
        Shown::drawn(content, label)
    }
}
