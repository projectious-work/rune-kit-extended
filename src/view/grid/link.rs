//! How the handlers of the grid and its controls reach the host.

use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, TxHandler};
use rune_kit::Kit;

use super::state::{DataGridEvent, DataGridState, Editing};
use super::words::Words;
use crate::model::base::Id;
use crate::model::grid::{CellChange, CellValue, ReadLimits, RowSource, ViewConfig, WriteOptions};
use crate::view::messages::GridTexts;

pub(super) type Get<S> = Rc<dyn Fn(&S) -> &DataGridState>;
pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DataGridState>;
pub(super) type Source<S, R> = Rc<dyn Fn(&S) -> &R>;
pub(super) type Handler<S> = Rc<dyn Fn(&mut S, DataGridEvent, &mut Tx)>;
/// Ends the editing of one cell; an editor of the host puts these on its controls.
#[derive(Clone)]
pub struct CellEdit(Rc<dyn Fn(Option<CellValue>) -> TxHandler>);

impl CellEdit {
    /// The handler that proposes this value.
    pub fn commit(&self, value: CellValue) -> TxHandler {
        (self.0)(Some(value))
    }

    /// The handler that closes the editor without a change.
    pub fn cancel(&self) -> TxHandler {
        (self.0)(None)
    }
}

/// The event of a key that asks for an edit back or again.
fn history_key(event: &KeyEvent) -> Option<DataGridEvent> {
    if event.mods.alt {
        return None;
    }
    if event.is_command('z') {
        return Some(if event.mods.shift {
            DataGridEvent::Redo
        } else {
            DataGridEvent::Undo
        });
    }
    event.is_command('y').then_some(DataGridEvent::Redo)
}

/// Why the host does not accept a value for a cell: row, column and value; `None` accepts it.
pub(super) type Check<S> = Rc<dyn Fn(&S, &Id, &Id, &CellValue) -> Option<String>>;

/// Takes the chart of a block.
#[cfg(feature = "charts-core")]
pub(super) type Charts<S> = Rc<dyn Fn(&mut S, crate::model::chart::ChartSpec, &mut Tx)>;

/// Draws the editor of the host for a value.
pub(super) type Editors = BTreeMap<Id, Rc<dyn Fn(&CellValue, &Kit, CellEdit) -> El>>;

/// How the handlers find the state, the rows and the host.
pub(super) struct Link<S, R> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) source: Source<S, R>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) limits: ReadLimits,
    pub(super) editors: Rc<Editors>,
    pub(super) options: WriteOptions,
    pub(super) check: Option<Check<S>>,
    /// Whether rows have details.
    pub(super) details: bool,
    pub(super) texts: Rc<GridTexts>,
    /// How counts are written; the grid sets it with the texts.
    pub(super) words: Option<Rc<Words>>,
    #[cfg(feature = "charts-core")]
    pub(super) charts: Option<Charts<S>>,
}

impl<S, R> Clone for Link<S, R> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            source: Rc::clone(&self.source),
            emit: self.emit.clone(),
            limits: self.limits,
            editors: Rc::clone(&self.editors),
            options: self.options,
            check: self.check.clone(),
            details: self.details,
            texts: Rc::clone(&self.texts),
            words: self.words.clone(),
            #[cfg(feature = "charts-core")]
            charts: self.charts.clone(),
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    pub(super) fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> Link<S, R> {
        Link {
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            source: Rc::new(source),
            emit: None,
            limits: ReadLimits::default(),
            editors: Rc::default(),
            options: WriteOptions::default(),
            check: None,
            details: false,
            texts: Rc::default(),
            words: None,
            #[cfg(feature = "charts-core")]
            charts: None,
        }
    }

    /// Changes the arrangement, plans the rows and reports it once; nothing when it stays the same.
    pub(super) fn arrange(&self, s: &mut S, tx: &mut Tx, step: impl FnOnce(&mut ViewConfig)) {
        let state = (self.get_mut)(s);
        let mut config = state.config().clone();
        step(&mut config);
        // The controls name known columns only.
        if config != *state.config() && state.set_config(config).is_ok() {
            self.arranged(s, tx);
        }
    }

    pub(super) fn send(&self, s: &mut S, event: DataGridEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Runs a step that needs the rows and the state. The state leaves the host for that time,
    /// because both borrow the host.
    pub(super) fn with<T>(&self, s: &mut S, step: impl FnOnce(&mut DataGridState, &R) -> T) -> T {
        let empty = DataGridState::new("", Vec::new());
        let mut state = std::mem::replace((self.get_mut)(s), empty);
        let source = (self.source)(s);
        let out = step(&mut state, source);
        // The step may have closed the editor.
        state.keep_row(source);
        *(self.get_mut)(s) = state;
        out
    }

    /// Plans the rows for a new arrangement and reports it.
    pub(super) fn arranged(&self, s: &mut S, tx: &mut Tx) {
        let (cancelled, config) = self.with(s, |state, source| {
            let cancelled = state.cancel();
            // A provider arranges its rows anew, so the ones in view are asked for again.
            state.round += 1;
            // An error is kept in the state, which shows it.
            let _ = state.refresh(source);
            (cancelled, state.config().clone())
        });
        self.send_all(s, cancelled, tx);
        self.send(s, DataGridEvent::ConfigChanged(config), tx);
    }

    fn send_all(&self, s: &mut S, events: Vec<DataGridEvent>, tx: &mut Tx) {
        for event in events {
            self.send(s, event, tx);
        }
    }

    /// Reports that a row of a provider came into view and is not there.
    pub(super) fn need(&self, s: &mut S, row: usize, tx: &mut Tx) {
        let events = self.with(s, |state, source| state.need(source, row));
        self.send_all(s, events, tx);
    }

    /// Proposes the value of an editor of the host, or closes the editor without one.
    pub(super) fn settle(&self, s: &mut S, value: Option<CellValue>, tx: &mut Tx) {
        let change = self.with(s, |state, source| state.settle(source, value));
        self.edited(s, change.into_iter().collect(), tx);
        let key = (self.get)(s).key.clone();
        tx.focus(key, true);
    }

    /// The way for an editor of the host to end.
    pub(super) fn cell_edit(&self) -> CellEdit {
        let link = self.clone();
        CellEdit(Rc::new(move |value| {
            let link = link.clone();
            TxHandler::new(move |s: &mut S, tx: &mut Tx| link.settle(s, value.clone(), tx))
        }))
    }

    /// A press beside the editor, as a spreadsheet takes it: an entry that can be read is
    /// proposed, any other stays in its editor with the error. An editor of the host has no
    /// entry that the grid knows; only another row closes it.
    pub(super) fn leave(&self, s: &mut S, tx: &mut Tx) {
        let editing = (self.get)(s).editing.as_ref();
        if editing.is_none_or(|e| self.editors.contains_key(&e.column)) {
            return;
        }
        self.commit(s, tx);
    }

    /// Proposes the text of the editor. An entry that is refused stays in the editor.
    fn commit(&self, s: &mut S, tx: &mut Tx) {
        let kept = (self.get)(s).editing.as_ref().map(Editing::refused);
        let change = self.with(s, DataGridState::commit);
        let changes: Vec<CellChange> = change.into_iter().collect();
        if self.accepts(s, &changes) {
            self.propose(s, changes, tx);
        } else {
            self.with(s, |state, source| {
                state.editing = kept;
                state.keep_row(source);
            });
        }
    }

    /// Ends the editing when the table selected another cell than the edited one. Whether the
    /// editor stays, because its entry is refused; the cursor then stays with it.
    pub(super) fn keep_editor(&self, s: &mut S, tx: &mut Tx) -> bool {
        let state = (self.get)(s);
        let Some(editing) = &state.editing else {
            return false;
        };
        let here = |(row, column): (Id, Id)| row == editing.row && column == editing.column;
        if state.cursor().is_some_and(here) {
            return false;
        }
        if self.editors.contains_key(&editing.column) {
            self.close_editor(s);
            return false;
        }
        self.leave(s, tx);
        let state = (self.get_mut)(s);
        if !state.back_to_editor() {
            return false;
        }
        tx.focus_when_shown(format!("{}/editor", state.key), false);
        true
    }

    /// Closes the editor without a change.
    fn close_editor(&self, s: &mut S) {
        self.with(s, |state, source| {
            state.editing = None;
            state.keep_row(source);
        });
    }

    /// Proposes changes that the check of the host accepts.
    pub(super) fn edited(&self, s: &mut S, changes: Vec<CellChange>, tx: &mut Tx) {
        if !changes.is_empty() && self.accepts(s, &changes) {
            self.propose(s, changes, tx);
        }
    }

    fn propose(&self, s: &mut S, changes: Vec<CellChange>, tx: &mut Tx) {
        if !changes.is_empty() {
            self.send(s, DataGridEvent::Edited(changes), tx);
        }
    }

    /// Folds or opens the group of a line, the rows below a row or its details, and reports it.
    pub(super) fn fold(&self, s: &mut S, key: &str, open: bool, tx: &mut Tx) {
        if let Some(row) = (self.get)(s).row_of(key) {
            if (self.get)(s).branch_open(&row).is_none() {
                self.show_details(s, &row, open, tx);
            } else if self.with(s, |state, source| state.close_row(source, &row, open)) {
                let closed = (self.get)(s).closed_rows();
                self.send(s, DataGridEvent::ClosedRowsChanged(closed), tx);
                self.report_selection(s, tx);
            }
            return;
        }
        if self.with(s, |state, source| state.fold(source, key, open)) {
            let folded = (self.get)(s).collapsed();
            self.send(s, DataGridEvent::CollapsedChanged(folded), tx);
        }
    }

    /// Opens or closes the details of a row and reports it.
    pub(super) fn show_details(&self, s: &mut S, row: &Id, open: bool, tx: &mut Tx) {
        if self.details && self.with(s, |state, source| state.show_details(source, row, open)) {
            let opened = (self.get)(s).opened_details();
            self.send(s, DataGridEvent::DetailsChanged(opened), tx);
        }
    }

    /// Opens the editor of the cursor, or folds or opens the group of the cursor.
    pub(super) fn open(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let cursor = state.table.cursor().map(str::to_owned);
        let group = cursor.and_then(|key| Some((state.group_open(&key)?, key)));
        if let Some((open, key)) = group {
            self.fold(s, &key, !open, tx);
            return;
        }
        // The user may have scrolled the column of the cursor away.
        (self.get)(s).reveal_column(tx);
        if self.open_with(s, None, tx) {
            return;
        }
        // A cell without an editor opens what belongs to its row.
        let state = (self.get)(s);
        if let Some(row) = state.cursor_row() {
            let open = state.branch_open(&row);
            let open = open.unwrap_or_else(|| state.opened.contains(&row));
            let key = state.row_key(&row);
            self.fold(s, &key, !open, tx);
        }
    }

    /// Opens the editor of the cursor, with a text that the user has typed. Whether there is one.
    pub(super) fn open_with(&self, s: &mut S, typed: Option<&str>, tx: &mut Tx) -> bool {
        let opened = self.with(s, |state, source| {
            state.open_editor(source, &self.editors, typed)
        });
        if opened {
            let key = format!("{}/editor", (self.get)(s).key);
            tx.focus_when_shown(key, false);
        }
        opened
    }

    /// The keys that the table does not know. `true` keeps the key from the table.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if state.editing.is_some() {
            return self.editor_key(s, event, tx);
        }
        let plain = !(event.mods.cmd || event.mods.ctrl || event.mods.alt);
        let on_group = state
            .table
            .cursor()
            .is_some_and(|key| state.group_open(key).is_some());
        if let Some(step) = history_key(event).filter(|_| self.emit.is_some()) {
            self.send(s, step, tx);
            return true;
        }
        // A control inside, such as the divider of a column, keeps its own keys.
        if tx.focused().is_some_and(|focused| focused != state.key) {
            return false;
        }
        state.pressed = None;
        if let Some(taken) = self.block_key(s, event, tx) {
            return taken;
        }
        let taken = self.grid_key(s, event, (plain, on_group), tx);
        self.report_block(s, tx);
        taken
    }

    /// The keys that move the cursor, open and select. `plain` is a key without others held.
    fn grid_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        (plain, on_group): (bool, bool),
        tx: &mut Tx,
    ) -> bool {
        let state = (self.get_mut)(s);
        match &event.key {
            Key::Up | Key::Down if event.mods.alt && self.details => {
                let Some(row) = state.cursor_row() else {
                    return false;
                };
                self.show_details(s, &row, event.key == Key::Down, tx);
            }
            // The cursor does not stop on details.
            Key::Up | Key::Down if plain => {
                if !state.pass_details(event.key == Key::Down, tx) {
                    return false;
                }
                self.report_selection(s, tx);
            }
            // The table opens and closes rows, and goes to the row above, from the first column.
            Key::Left | Key::Right
                if plain && !on_group && state.folds_with(event.key == Key::Right) =>
            {
                return false;
            }
            // The table folds and opens the group of the cursor.
            Key::Left | Key::Right if plain && on_group => return false,
            Key::Left | Key::Right if plain => {
                state.step_column(event.key == Key::Right);
                state.reveal_column(tx);
            }
            Key::Home | Key::End if plain => {
                state.edge_column(event.key == Key::End);
                state.reveal_column(tx);
            }
            Key::Home | Key::End if !event.mods.alt => {
                let last = event.key == Key::End;
                if state.edge_row(last, tx) {
                    self.report_selection(s, tx);
                }
            }
            Key::Enter if plain => self.open(s, tx),
            Key::Text(c) if plain && c == " " && state.ticks.on => {
                let Some(row) = state.cursor_row() else {
                    return false;
                };
                self.tick(s, &row, event.mods.shift, tx);
            }
            Key::Text(c) if plain && c == " " => {
                if !state.select_cursor() {
                    return false;
                }
                self.report_selection(s, tx);
            }
            Key::Escape if plain => {
                if !state.collapse_selection() {
                    return false;
                }
                self.report_selection(s, tx);
            }
            // The table selects the rows after this and reports nothing (`DGR-040`).
            _ if event.is_command('a') && !event.mods.alt && state.ticks.on => {
                state.tick_all();
                self.report_selection(s, tx);
            }
            _ if event.is_command('a') && !event.mods.alt => {
                let all = state.all_rows();
                if !all.is_empty() && state.note_selection(&all) {
                    self.send(s, DataGridEvent::SelectionChanged(all), tx);
                }
                return false;
            }
            _ if event.is_command('c') && !event.mods.alt => {
                let options = self.options;
                if let Some(text) = self.with(s, |state, source| state.copied(source, options)) {
                    tx.copy(text);
                }
            }
            // Rune gives pasted text to the root alone, so a grid inside a page reads it itself.
            _ if event.is_command('v') && !event.mods.alt && !event.mods.shift => {
                let link = self.clone();
                tx.read_clipboard(move |s: &mut S, content, tx| link.paste(s, content.text(), tx));
            }
            _ => return false,
        }
        true
    }

    /// Reports the selection if the host does not know it yet.
    pub(super) fn report_selection(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let selection = state.selection();
        if state.note_selection(&selection) {
            self.send(s, DataGridEvent::SelectionChanged(selection), tx);
        }
    }

    fn editor_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let column = (self.get)(s).editing.as_ref().map(|e| &e.column);
        let own = column.is_some_and(|c| self.editors.contains_key(c));
        match event.key {
            // The controls of the host decide what these keys do.
            Key::Enter | Key::Tab if own => return false,
            Key::Enter | Key::Tab => {
                self.commit(s, tx);
                let state = (self.get_mut)(s);
                if state.editing.is_none() && state.block.on {
                    state.next_cell(event.key == Key::Tab, event.mods.shift, tx);
                    self.report_selection(s, tx);
                    self.report_block(s, tx);
                }
            }
            Key::Escape => self.close_editor(s),
            _ => return false,
        }
        let state = (self.get_mut)(s);
        if state.editing.is_none() {
            let key = state.key.clone();
            tx.focus(key, true);
        }
        true
    }

    pub(super) fn paste(&self, s: &mut S, text: &str, tx: &mut Tx) {
        if (self.get)(s).editing.is_some() {
            return;
        }
        let changes = self.with(s, |state, source| state.pasted(source, text, self.limits));
        self.edited(s, changes, tx);
    }
}
