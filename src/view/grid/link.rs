//! How the handlers of the grid and its controls reach the host.

use std::rc::Rc;

use rune::{Key, KeyEvent, Tx};

use super::state::{DataGridEvent, DataGridState};
use crate::model::grid::{CellChange, ReadLimits, RowSource, ViewConfig, WriteOptions};

pub(super) type Get<S> = Rc<dyn Fn(&S) -> &DataGridState>;
pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut DataGridState>;
pub(super) type Source<S, R> = Rc<dyn Fn(&S) -> &R>;
pub(super) type Handler<S> = Rc<dyn Fn(&mut S, DataGridEvent, &mut Tx)>;
/// How the handlers find the state, the rows and the host.
pub(super) struct Link<S, R> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) source: Source<S, R>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) limits: ReadLimits,
    pub(super) options: WriteOptions,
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
            options: WriteOptions::default(),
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
        let out = step(&mut state, (self.source)(s));
        *(self.get_mut)(s) = state;
        out
    }

    /// Plans the rows for a new arrangement and reports it.
    pub(super) fn arranged(&self, s: &mut S, tx: &mut Tx) {
        let config = self.with(s, |state, source| {
            // An error is kept in the state, which shows it.
            let _ = state.refresh(source);
            state.config().clone()
        });
        self.send(s, DataGridEvent::ConfigChanged(config), tx);
    }

    fn edited(&self, s: &mut S, changes: Vec<CellChange>, tx: &mut Tx) {
        if !changes.is_empty() {
            self.send(s, DataGridEvent::Edited(changes), tx);
        }
    }

    pub(super) fn open(&self, s: &mut S, tx: &mut Tx) {
        if self.with(s, |state, source| state.open_editor(source)) {
            let key = format!("{}/editor", (self.get)(s).key);
            tx.focus_when_shown(key, false);
        }
    }

    /// The keys that the table does not know. `true` keeps the key from the table.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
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

    pub(super) fn paste(&self, s: &mut S, text: &str, tx: &mut Tx) {
        if (self.get)(s).editing.is_some() {
            return;
        }
        let changes = self.with(s, |state, source| state.pasted(source, text, self.limits));
        self.edited(s, changes, tx);
    }
}
