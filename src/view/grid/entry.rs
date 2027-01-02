//! `EntryEditor`: a small table of values beside what is drawn from them (`edit-beside`).

use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, row};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use super::{DataGrid, DataGridEvent, DataGridState};
use crate::model::base::Id;
use crate::model::base::effort::name;
use crate::model::grid::{CellValue, EntryTable};
use crate::view::messages::SourceMessages;
use crate::view::patterns::signs;
use crate::view::patterns::source_tools::{Tool, head, status};
use crate::view::tokens::measures;

/// The most rows that show without scrolling.
const ROWS: usize = 12;
/// The line for the chosen cells, in rows.
const CELLS: usize = 3;
/// The title and the line around it, in rows.
const TITLE: f32 = 1.5;

/// An [`EntryTable`] with what the grid remembers. The host keeps it.
pub struct EntryState {
    key: String,
    table: EntryTable,
    grid: DataGridState,
    mistake: Option<String>,
}

impl std::fmt::Debug for EntryState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntryState")
            .field("key", &self.key)
            .finish_non_exhaustive()
    }
}

impl EntryState {
    /// A state that shows this table; `key` is unique in the window.
    pub fn new(key: impl Into<String>, table: EntryTable) -> EntryState {
        let key = key.into();
        let columns = table.columns().to_vec();
        let mut state = EntryState {
            grid: DataGridState::new(format!("{key}/grid"), columns).with_blocks(),
            key,
            table,
            mistake: None,
        };
        state.refresh();
        state
    }

    /// The values.
    pub fn table(&self) -> &EntryTable {
        &self.table
    }

    /// Changes the values for the host, such as after a drag in the drawing.
    pub fn change(&mut self, f: impl FnOnce(&mut EntryTable)) {
        f(&mut self.table);
        self.refresh();
    }

    /// Says why nothing can be drawn from the values, or that it can.
    pub fn set_mistake(&mut self, mistake: Option<String>) {
        self.mistake = mistake;
    }

    /// Why nothing can be drawn from the values, as the host said.
    pub fn mistake(&self) -> Option<&str> {
        self.mistake.as_deref()
    }

    fn refresh(&mut self) {
        // The columns stay, so that nothing can fail; an error would show in the grid.
        let _ = self.grid.refresh(&self.table);
    }
}

type Get<S> = Rc<dyn Fn(&S) -> &EntryState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut EntryState>;
type Changed<S> = Rc<dyn Fn(&mut S, &mut Tx)>;
type Check<S> = Rc<dyn Fn(&S, &Id, &Id, &CellValue) -> Option<String>>;

/// A table that a user fills: cells to type in, blocks to copy and paste, rows to add and take away,
/// each with a way back. After each change the host reads [`EntryState::table`] and draws it.
#[must_use = "build gives the element"]
pub struct EntryEditor<S> {
    label: String,
    get: Get<S>,
    get_mut: GetMut<S>,
    changed: Changed<S>,
    check: Option<Check<S>>,
}

impl<S: 'static> EntryEditor<S> {
    /// An editor with this name; `get` and `get_mut` find its state, and `changed` hears of each change.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &EntryState + 'static,
        get_mut: impl Fn(&mut S) -> &mut EntryState + 'static,
        changed: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> EntryEditor<S> {
        EntryEditor {
            label: label.into(),
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            changed: Rc::new(changed),
            check: None,
        }
    }

    /// Refuses a value of a row and column with these words, as in [`DataGrid::check`].
    pub fn check(
        mut self,
        f: impl Fn(&S, &Id, &Id, &CellValue) -> Option<String> + 'static,
    ) -> Self {
        self.check = Some(Rc::new(f));
        self
    }

    /// Takes text that the root of the window got, if the focus is in the table; see
    /// [`DataGrid::take_paste`].
    pub fn take_paste(&self, s: &mut S, text: &str, tx: &mut Tx) -> bool {
        self.grid().take_paste(s, text, tx)
    }

    /// Changes the table and tells the host, if something changed.
    fn act(&self, f: impl Fn(&mut EntryState) -> bool + 'static) -> TxHandler {
        let (get_mut, changed) = (Rc::clone(&self.get_mut), Rc::clone(&self.changed));
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            if f(state) {
                state.refresh();
                changed(s, tx);
            }
        })
    }

    /// Adds a row below the cursor and goes there, so that a new row at the end of a long table is seen.
    fn add(&self) -> TxHandler {
        let (get_mut, changed) = (Rc::clone(&self.get_mut), Rc::clone(&self.changed));
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let state = get_mut(s);
            let below = state.grid.cursor().map(|(row, _)| row);
            if let Some(row) = state.table.add_row(below.as_ref()) {
                state.refresh();
                state.grid.go_to(&row, tx);
                if !tx.by_keys() {
                    // Whoever pressed with a pointer goes on typing (`EDB-051`).
                    tx.focus(format!("{}/grid", state.key), false);
                }
                changed(s, tx);
            }
        })
    }

    fn grid(&self) -> DataGrid<S, EntryTable> {
        let (get, get_mut) = (Rc::clone(&self.get), Rc::clone(&self.get_mut));
        let (rows, own) = (Rc::clone(&self.get), Rc::clone(&self.get_mut));
        let changed = Rc::clone(&self.changed);
        let grid = DataGrid::new(
            self.label.clone(),
            move |s: &S| &get(s).grid,
            move |s: &mut S| &mut get_mut(s).grid,
            move |s: &S| &rows(s).table,
        )
        .on_event(move |s: &mut S, event, tx| {
            let state = own(s);
            let done = match event {
                DataGridEvent::Edited(changes) => state.table.apply(&changes),
                DataGridEvent::Undo => state.table.undo(),
                DataGridEvent::Redo => state.table.redo(),
                _ => false,
            };
            if done {
                state.refresh();
                changed(s, tx);
            }
        });
        match &self.check {
            Some(check) => {
                let check = Rc::clone(check);
                grid.check(move |s, row, column, value| check(s, row, column, value))
            }
            None => grid,
        }
    }

    /// The element, as wide as its parent and as high as its rows, of which it shows at most twelve.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.get)(s);
        let texts = kit.ext::<SourceMessages>();
        let layout = measures(kit);
        let [back, forth] = state.table.steps();
        let changed = state.table.is_changed();
        let tool = |id, sign, name: &String, press| Tool {
            id,
            sign,
            name: name.clone(),
            press,
            open: None,
        };
        let undo = (back > 0).then(|| self.act(|state| state.table.undo()));
        let redo = (forth > 0).then(|| self.act(|state| state.table.redo()));
        let reset = changed.then(|| self.act(|state| state.table.reset()));
        let tools = vec![
            tool("undo", &signs::UNDO, &texts.undo, undo),
            tool("redo", &signs::REDO, &texts.redo, redo),
            tool("reset", &signs::RESET, &texts.reset, reset),
        ];
        let button = |id: &str, name: &String, press: Option<TxHandler>| {
            let button = Button::new(name.clone())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .press_on_return(true);
            let button = match press {
                Some(press) => button.on_press(press),
                None => button.disabled(true),
            };
            button
                .build(kit)
                .min_h(layout.target)
                .key(format!("{}/{id}", state.key))
        };
        let add = self.add();
        let here = state
            .grid
            .cursor()
            .is_some_and(|(row, _)| state.table.place(&row).is_some());
        let remove = here.then(|| {
            self.act(|state| {
                let row = state.grid.cursor().map(|(row, _)| row);
                row.is_some_and(|row| state.table.remove_row(&row))
            })
        });
        let buttons = row()
            .self_stretch()
            .flex_wrap()
            .gap(layout.space.related)
            .child(button("add-row", &texts.add_row, Some(add)))
            .child(button("remove-row", &texts.remove_row, remove));
        // The line for the chosen cells stands below the rows and shall not cover a small table.
        let line = if state.grid.cursor().is_some() {
            CELLS
        } else {
            0
        };
        let rows = (state.table.rows().len() + line).clamp(3, ROWS);
        let height = (rows as f32 + TITLE) * layout.size.row;
        let grid = col()
            .self_stretch()
            .h(height)
            .child(self.grid().totals(false).fading().build(s, kit));
        // It may name what someone else wrote, in any script.
        let mistake = state
            .mistake
            .as_deref()
            .map(|words| name(words).into_owned());
        col()
            .key(state.key.clone())
            .w_full()
            .gap(layout.space.related)
            .child(head(&state.key, &self.label, tools, &texts, kit))
            .child(grid)
            .child(buttons)
            .child(status(&state.key, mistake, false, &texts, kit))
    }
}
