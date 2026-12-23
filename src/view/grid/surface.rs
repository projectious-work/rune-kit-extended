//! `DataGrid`: draws a [`DataGridState`] with Rune's table and turns input into events.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Align, El, Key, KeyEvent, Tx, col, el, icon, row, text};
use rune_kit::{Cell, ColumnResizeMode, Kit, Table, TableColumn, TextInput, glyphs};

use super::state::{DataGridEvent, DataGridState, Notice};
use crate::model::base::Id;
use crate::model::export::{ReadLimits, WriteOptions};
use crate::model::grid::{CellValue, PlanRow, RowSource};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::GridTokens;

type Get<S> = Rc<dyn Fn(&S) -> &DataGridState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DataGridState>;
type Source<S, R> = Rc<dyn Fn(&S) -> &R>;
type Handler<S> = Rc<dyn Fn(&mut S, DataGridEvent, &mut Tx)>;
/// Draws the value of a cell in the host's way; `None` for the usual text.
type Render = Rc<dyn Fn(&Id, &CellValue, &Kit) -> Option<El>>;
type Format = Rc<dyn Fn(&Id, &CellValue) -> String>;

/// A table of the host's rows that the user can sort, arrange, select and edit.
#[must_use = "build gives the element"]
pub struct DataGrid<S, R> {
    link: Link<S, R>,
    name: String,
    pending: BTreeSet<Id>,
    render: Option<Render>,
    format: Option<Format>,
}

/// How the handlers find the state, the rows and the host.
struct Link<S, R> {
    get: Get<S>,
    get_mut: GetMut<S>,
    source: Source<S, R>,
    emit: Option<Handler<S>>,
    limits: ReadLimits,
    options: WriteOptions,
}

impl<S, R> Clone for Link<S, R> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            source: Rc::clone(&self.source),
            emit: self.emit.clone(),
            limits: self.limits,
            options: self.options,
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    fn send(&self, s: &mut S, event: DataGridEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Runs a step that needs the rows and the state. The state leaves the host for that time,
    /// because both borrow the host.
    fn with<T>(&self, s: &mut S, step: impl FnOnce(&mut DataGridState, &R) -> T) -> T {
        let empty = DataGridState::new("", Vec::new());
        let mut state = std::mem::replace((self.get_mut)(s), empty);
        let out = step(&mut state, (self.source)(s));
        *(self.get_mut)(s) = state;
        out
    }

    /// Plans the rows for a new arrangement and reports it.
    fn arranged(&self, s: &mut S, tx: &mut Tx) {
        let config = self.with(s, |state, source| {
            // An error is kept in the state, which shows it.
            let _ = state.refresh(source);
            state.config().clone()
        });
        self.send(s, DataGridEvent::ConfigChanged(config), tx);
    }

    fn edited(&self, s: &mut S, changes: Vec<crate::model::grid::CellChange>, tx: &mut Tx) {
        if !changes.is_empty() {
            self.send(s, DataGridEvent::Edited(changes), tx);
        }
    }

    fn open(&self, s: &mut S, tx: &mut Tx) {
        if self.with(s, |state, source| state.open_editor(source)) {
            let key = format!("{}/editor", (self.get)(s).key);
            tx.focus_when_shown(key, false);
        }
    }

    /// The keys that the table does not know. `true` keeps the key from the table.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if state.editing.is_some() {
            return self.editor_key(s, event, tx);
        }
        let plain = !(event.mods.cmd || event.mods.ctrl || event.mods.alt);
        match &event.key {
            Key::Left | Key::Right if plain => state.step_column(event.key == Key::Right),
            Key::Enter if plain => self.open(s, tx),
            Key::Text(c) if (event.mods.cmd || event.mods.ctrl) && c == "c" => {
                let options = self.options;
                if let Some(text) = self.with(s, |state, source| state.copied(source, options)) {
                    tx.copy(text);
                }
            }
            _ => return false,
        }
        true
    }

    fn editor_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        match event.key {
            Key::Enter | Key::Tab => {
                let change = self.with(s, DataGridState::commit);
                self.edited(s, change.into_iter().collect(), tx);
            }
            Key::Escape => (self.get_mut)(s).editing = None,
            _ => return false,
        }
        let state = (self.get_mut)(s);
        if state.editing.is_none() {
            let key = state.key.clone();
            tx.focus(key, true);
        }
        true
    }

    fn paste(&self, s: &mut S, text: &str, tx: &mut Tx) {
        if (self.get)(s).editing.is_some() {
            return;
        }
        let changes = self.with(s, |state, source| state.pasted(source, text, self.limits));
        self.edited(s, changes, tx);
    }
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
            link: Link {
                get: Rc::new(get),
                get_mut: Rc::new(get_mut),
                source: Rc::new(source),
                emit: None,
                limits: ReadLimits::default(),
                options: WriteOptions::default(),
            },
            name: name.into(),
            pending: BTreeSet::new(),
            render: None,
            format: None,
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

    /// The element, which takes the size its parent gives it.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let messages = kit.ext::<Messages>();
        let key = state.key.clone();
        if state.error().is_some() {
            return StatePanel::failed(format!("{key}/state")).build(kit);
        }
        if state.plan().rows.is_empty() {
            let place = format!("{key}/state");
            let none = (self.link.source)(s).is_empty();
            let panel = if none {
                StatePanel::empty(place)
            } else {
                StatePanel::no_results(place)
            };
            return panel.build(kit);
        }
        let notice = state.notice.map(|notice| match notice {
            Notice::Shape => &messages.grid_paste_shape,
            Notice::Invalid => &messages.grid_paste_invalid,
            Notice::Limit => &messages.grid_paste_limit,
        });
        let invalid = state.editing.as_ref().is_some_and(|e| e.invalid);
        let notice = notice.or(invalid.then_some(&messages.grid_invalid));
        let (keys, pastes) = (self.link.clone(), self.link.clone());
        let mut root = col()
            .key(format!("{key}/root"))
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_paste(move |s: &mut S, text, tx| pastes.paste(s, text, tx));
        if let Some(notice) = notice {
            root = root.child(
                text(notice.clone())
                    .key(format!("{key}/notice"))
                    .role("alert")
                    .font(kit.ty.small)
                    .color(kit.c.danger.fg)
                    .padding(6.0),
            );
        }
        // Without a height of its own the table would build no rows.
        root.child(self.table(s, kit).grow(1.0).min_h(0.0).self_stretch())
    }

    fn table(self, s: &S, kit: &Kit) -> El {
        let link = self.link;
        let state = (link.get)(s);
        let views = state.views();
        let frozen = views.iter().filter(|v| v.visible && v.frozen).count();
        let (get, get_mut, len, ids) = (link.clone(), link.clone(), link.clone(), link.clone());
        let mut table = Table::new(
            move |s: &S| &(get.get)(s).table,
            move |s: &mut S| &mut (get_mut.get_mut)(s).table,
            move |s: &S| (len.get)(s).plan().rows.len(),
            move |s: &S, line| Cow::Owned((ids.get)(s).line_key(line).to_owned()),
        )
        .name(self.name)
        .scroll_wide(true)
        .virtual_columns(true)
        .frozen_columns(frozen)
        .resize_mode(ColumnResizeMode::Single)
        .keyboard_resize(true);
        for view in &views {
            let Some(spec) = state.columns().iter().find(|c| c.id == view.id) else {
                continue;
            };
            let numeric = matches!(
                spec.editor,
                Some(
                    crate::model::grid::Editor::Integer
                        | crate::model::grid::Editor::Decimal
                        | crate::model::grid::Editor::Float
                )
            );
            let align = if numeric { Align::End } else { Align::Start };
            table = table.column(
                TableColumn::new(spec.id.as_str(), &spec.title)
                    .width(spec.width)
                    .align(align)
                    .sortable()
                    .resizable(true),
            );
        }
        let painter = Painter {
            link: link.clone(),
            kit: kit.clone(),
            pending: self.pending,
            render: self.render,
            format: self.format,
        };
        let (sorts, orders, sizes, selects, opens) =
            (link.clone(), link.clone(), link.clone(), link.clone(), link);
        table
            .cell(move |s: &S, line, column| painter.cell(s, line, column))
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
            .on_select(move |s: &mut S, _, tx| {
                let state = (selects.get_mut)(s);
                if state.column.is_none() {
                    state.step_column(true);
                }
                let selection = state.selection();
                selects.send(s, DataGridEvent::SelectionChanged(selection), tx);
            })
            .on_open(move |s: &mut S, _, tx| opens.open(s, tx))
            .build(s, kit)
    }
}

/// Draws the cells.
struct Painter<S, R> {
    link: Link<S, R>,
    kit: Kit,
    pending: BTreeSet<Id>,
    render: Option<Render>,
    format: Option<Format>,
}

impl<S: 'static, R: RowSource + 'static> Painter<S, R> {
    fn text(&self, column: &Id, value: &CellValue) -> String {
        match &self.format {
            Some(format) => format(column, value),
            None => value.to_string(),
        }
    }

    fn cell(&self, s: &S, line: usize, column: &str) -> Cell {
        let state = (self.link.get)(s);
        let column = Id::new(column);
        match state.plan().rows.get(line) {
            Some(PlanRow::Data { row }) => self.data(s, state, *row, &column),
            Some(PlanRow::Group {
                depth,
                column: by,
                value,
                count,
                aggregates,
            }) => {
                let first = state
                    .views()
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
                    let indent = f32::from(u8::try_from(*depth).unwrap_or(u8::MAX)) * 12.0;
                    return Cell::el(row().pl(indent).child(self.label(name.clone()))).label(name);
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

    fn label(&self, name: String) -> El {
        text(name)
            .font(self.kit.ty.ui)
            .color(self.kit.c.text_base)
            .single_line()
    }

    fn data(&self, s: &S, state: &DataGridState, at: usize, column: &Id) -> Cell {
        let source = (self.link.source)(s);
        // The host may have replaced its rows without a refresh.
        if at >= source.len() {
            return Cell::text("");
        }
        let id = source.id(at);
        let tokens = self.kit.ext::<GridTokens>();
        if let Some(editing) = state
            .editing
            .as_ref()
            .filter(|e| e.row == *id && e.column == *column)
        {
            let edits = self.link.clone();
            let title = state
                .columns()
                .iter()
                .find(|c| c.id == *column)
                .map_or("", |c| &c.title);
            let input = TextInput::new(&editing.text)
                .plain()
                .width(None)
                .invalid(editing.invalid)
                .label(title)
                .on_edit_opt(move |s: &mut S| {
                    (edits.get_mut)(s).editing.as_mut().map(|e| &mut e.text)
                });
            return Cell::el(input.build(&self.kit).key(format!("{}/editor", state.key)));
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
            .views()
            .iter()
            .find(|v| v.visible)
            .is_some_and(|v| v.id == *column);
        let pending = first && self.pending.contains(id);
        if custom.is_none() && !here && !pending {
            return Cell::text(label);
        }
        let mut content = row().gap(4.0).items_center().w_full();
        if pending {
            let name = self.kit.ext::<Messages>().grid_pending.clone();
            let sign = icon(&glyphs::CLOCK, 12.0).color(tokens.pending);
            content = content.child(el().role("img").label(name).child(sign));
        }
        content = content.child(custom.unwrap_or_else(|| self.label(label.clone())));
        if here {
            content = content.border(1.5, tokens.focus).radius(self.kit.radius.xs);
        }
        Cell::el(content).label(label)
    }
}
