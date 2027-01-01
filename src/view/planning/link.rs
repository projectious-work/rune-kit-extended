//! How the input of the view reaches the host: one event for each kind of committed state that an
//! action changed (`GNT-030` to `GNT-032`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::state::{GanttEvent, GanttState, Zoom};
use super::text::{Dates, RowText, row_name};
use crate::model::base::Id;
use crate::model::plot::PlotInput;
use crate::model::time::{DAY_MS, Date};
use crate::view::messages::{GanttDetailMessages, Messages, PlanEditMessages, PlanWorkMessages};

pub(super) type Handler<S> = Rc<dyn Fn(&mut S, GanttEvent, &mut Tx)>;
/// Finds the state of a Gantt view in the host's state, also one inside another state.
pub(in crate::view) type Get<S> = Rc<dyn Fn(&S) -> &GanttState>;
pub(in crate::view) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut GanttState>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) today: Option<Date>,
    pub(super) dates: Dates,
    /// The tasks whose change the host has not decided yet.
    pub(super) pending: Rc<BTreeSet<Id>>,
    /// The weekday that weeks start on, from the `Locale` of the last build; 0 for Monday.
    pub(super) first_day: u8,
    /// The height of a row, of the `Kit` of the last build.
    pub(super) row: f32,
    /// Set inside a page that scrolls: the rows take their own height, up to this much, and
    /// leave the wheel to the page until the view has the focus.
    pub(super) fit: Option<f32>,
    /// The width of what stands beside the axis, of the last build.
    pub(super) beside: f32,
    /// The height of a task bar, of the `Kit` of the last build.
    pub(super) bar_height: f32,
    /// Whether the host lets the user edit, and the tasks it locks.
    pub(super) editable: bool,
    /// Whether it also stores pauses, deadlines and constraints, and wants outline numbers.
    pub(super) detailed: bool,
    pub(super) outline: bool,
    /// Whether it also stores new, renamed, deleted and arranged tasks.
    pub(super) structured: bool,
    /// Whether fingers use the view, of the last build.
    pub(super) touch: bool,
    pub(super) locked: Rc<BTreeSet<Id>>,
    /// Whether the view takes no input, in a story.
    pub(super) still: bool,
    /// The texts of the `Kit` of the last build, for what the handlers say.
    pub(super) messages: Rc<Messages>,
    pub(super) details: Rc<GanttDetailMessages>,
    pub(super) tree: Rc<PlanEditMessages>,
    pub(super) work: Rc<PlanWorkMessages>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            today: self.today,
            dates: self.dates.clone(),
            pending: self.pending.clone(),
            first_day: self.first_day,
            row: self.row,
            fit: self.fit,
            beside: self.beside,
            bar_height: self.bar_height,
            editable: self.editable,
            detailed: self.detailed,
            outline: self.outline,
            structured: self.structured,
            touch: self.touch,
            locked: self.locked.clone(),
            still: self.still,
            messages: self.messages.clone(),
            details: self.details.clone(),
            tree: self.tree.clone(),
            work: self.work.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    /// The state, told how high a row is now.
    pub(super) fn state<'s>(&self, s: &'s mut S) -> &'s mut GanttState {
        let state = (self.get_mut)(s);
        state.row = self.row;
        state
    }

    pub(super) fn send(&self, s: &mut S, event: GanttEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Runs a change of the state and reports the shown part, if it moved.
    pub(super) fn moving<R>(
        &self,
        s: &mut S,
        tx: &mut Tx,
        change: impl FnOnce(&mut GanttState) -> R,
    ) -> R {
        let state = self.state(s);
        let before = state.viewport();
        let result = change(state);
        let after = state.viewport();
        if after != before {
            self.send(s, GanttEvent::ViewportChanged(after), tx);
        }
        result
    }

    /// Shows or hides the baseline, as the button of the toolbar does.
    pub(super) fn baseline(&self, s: &mut S, shown: bool, tx: &mut Tx) {
        let state = self.state(s);
        let before = state.viewport();
        if !state.set_baseline_shown(shown) {
            return;
        }
        let after = state.viewport();
        self.send(s, GanttEvent::BaselineShown(shown), tx);
        if after != before {
            self.send(s, GanttEvent::ViewportChanged(after), tx);
        }
    }

    /// Shows or hides the critical path, as the button of the toolbar does.
    pub(super) fn critical(&self, s: &mut S, shown: bool, tx: &mut Tx) {
        if self.state(s).set_critical_shown(shown) {
            self.send(s, GanttEvent::CriticalShown(shown), tx);
        }
    }

    /// The name of the row of the task at a position.
    pub(super) fn name_of(
        &self,
        state: &GanttState,
        at: usize,
        pending: bool,
        messages: &Messages,
    ) -> String {
        row_name(state, at, pending, &self.text(messages))
    }

    /// What the texts of the view are made with.
    pub(super) fn text<'a>(&'a self, messages: &'a Messages) -> RowText<'a> {
        RowText {
            messages,
            details: &self.details,
            tree: &self.tree,
            work: &self.work,
            dates: &self.dates,
            outline: self.outline,
        }
    }

    /// Makes a row current, shows it and says so.
    fn move_to(&self, s: &mut S, row: usize, messages: &Messages, tx: &mut Tx) {
        let state = self.state(s);
        if !state.select(row) {
            return;
        }
        let Some(id) = state.current().cloned() else {
            return;
        };
        if let Some(&at) = state.rows().get(row) {
            let pending = self.pending.contains(&id);
            let name = self.name_of(state, at, pending, messages);
            tx.announce(name, LiveRegion::Polite);
        }
        self.send(s, GanttEvent::CurrentChanged(id), tx);
        self.moving(s, tx, GanttState::reveal_row);
    }

    pub(super) fn fold(&self, s: &mut S, task: &Id, folded: bool, tx: &mut Tx) {
        let state = self.state(s);
        let current = state.current().cloned();
        let before = state.viewport();
        if !state.set_folded(task, folded) {
            return;
        }
        let now = state.current().cloned();
        let after = state.viewport();
        let task = task.clone();
        self.send(s, GanttEvent::Folded { task, folded }, tx);
        if let Some(id) = now.filter(|id| current.as_ref() != Some(id)) {
            self.send(s, GanttEvent::CurrentChanged(id), tx);
        }
        if after != before {
            self.send(s, GanttEvent::ViewportChanged(after), tx);
        }
    }

    pub(super) fn zoom(&self, s: &mut S, zoom: Zoom, tx: &mut Tx) {
        let state = self.state(s);
        let before = state.viewport();
        if !state.set_zoom(zoom) {
            return;
        }
        let after = state.viewport();
        self.send(s, GanttEvent::Zoomed(zoom), tx);
        if after != before {
            self.send(s, GanttEvent::ViewportChanged(after), tx);
        }
    }

    /// Brings the current task into the shown part.
    pub(super) fn go_to_current(&self, s: &mut S, tx: &mut Tx) {
        if let Some(id) = (self.get)(s).current().cloned() {
            self.moving(s, tx, |state| state.go_to(&id));
        }
    }

    /// Brings today to the left quarter of the axis, if the host gave it.
    pub(super) fn go_to_today(&self, s: &mut S, tx: &mut Tx) {
        let Some(today) = self.today else { return };
        self.moving(s, tx, |state| {
            let quarter = f64::from(state.size()[0]) / 4.0 * state.ms_per_point();
            let day = (today.day_number() * DAY_MS) as f64;
            state.scroll_to(day - quarter, state.top());
        });
    }

    /// A drag of the thumb to a share of the way through the rows. It reports once, when it ends,
    /// and a cancelled one goes back.
    pub(super) fn drag_thumb(&self, s: &mut S, along: f64, phase: Phase, keep: bool, tx: &mut Tx) {
        let state = self.state(s);
        if phase == Phase::Down {
            state.thumb_from = Some(state.viewport());
        }
        let Some(from) = state.thumb_from else { return };
        if keep {
            let shown = f64::from(state.size()[1] / state.row);
            let most = (state.rows().len() as f64 - shown).max(0.0);
            state.scroll_to(state.left(), along * most);
        } else {
            state.scroll_to(from.x.start(), from.y.start());
        }
        if phase == Phase::Up {
            state.thumb_from = None;
            let after = state.viewport();
            if keep && after != from {
                self.send(s, GanttEvent::ViewportChanged(after), tx);
            }
        }
    }

    /// An input of the axis, or of the wheel beside it. A drag reports once, when it ends.
    pub(super) fn input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        if self.edit_input(s, input, tx) {
            return;
        }
        let state = self.state(s);
        match input {
            PlotInput::Press { at } => {
                let grid = format!("{}/grid", state.key);
                tx.focus(grid, false);
                let (row, on_bar) = state.at(at);
                state.dragged = Some(false);
                // A drag of a bar would move it, which this view does not.
                if !on_bar {
                    state.apply(input);
                }
                if let Some(row) = row
                    && state.select(row)
                    && let Some(id) = state.current().cloned()
                {
                    self.send(s, GanttEvent::CurrentChanged(id), tx);
                }
            }
            PlotInput::Drag { .. } => {
                let before = state.viewport();
                state.apply(input);
                if state.viewport() != before {
                    state.dragged = Some(true);
                }
            }
            PlotInput::Release { .. } | PlotInput::Cancel => {
                state.apply(input);
                if state.dragged.take() == Some(true) {
                    let after = state.viewport();
                    self.send(s, GanttEvent::ViewportChanged(after), tx);
                }
            }
            PlotInput::Wheel { .. } => self.moving(s, tx, |state| state.apply(input)),
            PlotInput::Resize { width, .. } => {
                state.wide = width + self.beside;
                state.apply(input);
            }
            PlotInput::Zoom { at, factor } => self.pinch(s, at[0], factor, tx),
            // Nothing follows the pointer.
            PlotInput::Hover { .. } => {}
        }
    }

    /// Two fingers over the axis. Its scale has steps, so the change of a gesture adds up until
    /// it reaches the next one; what is between the fingers stays there (`TCH-003`).
    fn pinch(&self, s: &mut S, at: f32, factor: f32, tx: &mut Tx) {
        let state = self.state(s);
        let closer = state.pinch.steps(factor);
        if closer == 0 {
            return;
        }
        let zoom = state.zoom().farther(-closer);
        let before = state.viewport();
        let under = state.left() + f64::from(at) * state.ms_per_point();
        if !state.set_zoom(zoom) {
            return;
        }
        let left = under - f64::from(at) * state.ms_per_point();
        state.scroll_to(left, state.top());
        let after = state.viewport();
        self.send(s, GanttEvent::Zoomed(zoom), tx);
        if after != before {
            self.send(s, GanttEvent::ViewportChanged(after), tx);
        }
    }

    /// Whether editing takes this input of the axis.
    fn edit_input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) -> bool {
        let held = self.state(s).grab.is_some();
        match input {
            PlotInput::Press { at } => {
                let taken = self.press_edit(s, at, tx);
                if taken {
                    tx.focus(format!("{}/grid", self.state(s).key), false);
                }
                return taken;
            }
            PlotInput::Drag { at } if held => self.drag_edit(s, at),
            PlotInput::Release { at } if held => self.release_edit(s, at, tx),
            PlotInput::Cancel if held => {
                self.cancel(s, tx);
            }
            _ => return false,
        }
        true
    }

    /// A press on a row of the tree.
    pub(super) fn press_row(&self, s: &mut S, task: &Id, tx: &mut Tx) {
        let state = self.state(s);
        tx.focus(format!("{}/grid", state.key), false);
        self.settle_title(s, tx);
        let state = self.state(s);
        state.cancel_draft();
        let row = state.shown().position(|id| id == task);
        if let Some(row) = row
            && state.select(row)
        {
            self.send(s, GanttEvent::CurrentChanged(task.clone()), tx);
            self.moving(s, tx, GanttState::reveal_row);
        }
    }

    /// Right: unfold, else the first child. Left: fold, else the parent.
    fn open_or_close(&self, s: &mut S, open: bool, messages: &Messages, tx: &mut Tx) {
        let state = (self.get)(s);
        let (Some(row), Some(id)) = (state.current_row(), state.current().cloned()) else {
            return;
        };
        let plan = state.drawn();
        let at = state.rows()[row];
        let parts = !plan.children_of(at).is_empty();
        if parts && state.is_folded(&id) == open {
            self.fold(s, &id, !open, tx);
            return;
        }
        let target = if open {
            parts.then_some(row + 1)
        } else {
            plan.parent_of(at).and_then(|p| state.row_of()[p])
        };
        if let Some(target) = target {
            self.move_to(s, target, messages, tx);
        }
    }

    fn pan(&self, s: &mut S, by: f64, tx: &mut Tx) {
        self.moving(s, tx, |state| {
            let width = f64::from(state.size()[0]) * state.ms_per_point();
            state.scroll_to(state.left() + by * width / 4.0, state.top());
        });
    }

    /// The row that a key of movement leads to.
    fn target(state: &GanttState, key: &Key) -> Option<usize> {
        let last = state.rows().len().checked_sub(1)?;
        let [_, height] = state.size();
        let page = ((height / state.row) as usize).saturating_sub(1).max(1);
        let Some(row) = state.current_row() else {
            // Without a current row every such key starts at an end.
            return Some(if *key == Key::End { last } else { 0 });
        };
        Some(match key {
            Key::Up => row.saturating_sub(1),
            Key::Down => (row + 1).min(last),
            Key::PageUp => row.saturating_sub(page),
            Key::PageDown => (row + page).min(last),
            Key::Home => 0,
            _ => last,
        })
    }

    /// The keys of the rows. `true` keeps the key from what is around the view.
    pub(super) fn key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        messages: &Messages,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if self.arrange_key(s, event, tx) {
            return true;
        }
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Some(taken) = self.edit_key(s, event, tx) {
            return taken;
        }
        match &event.key {
            Key::Left if mods.shift => self.pan(s, -1.0, tx),
            Key::Right if mods.shift => self.pan(s, 1.0, tx),
            Key::Up | Key::Down | Key::PageUp | Key::PageDown | Key::Home | Key::End => {
                if let Some(row) = Self::target((self.get)(s), &event.key) {
                    self.move_to(s, row, messages, tx);
                }
            }
            Key::Left => self.open_or_close(s, false, messages, tx),
            Key::Right => self.open_or_close(s, true, messages, tx),
            Key::Enter => {
                if let Some(id) = (self.get)(s).current().cloned() {
                    self.go_to_current(s, tx);
                    self.send(s, GanttEvent::Activated(id), tx);
                }
            }
            Key::Text(c) if c == " " => {
                let state = (self.get)(s);
                if let Some(id) = state.current().cloned() {
                    let folded = !state.is_folded(&id);
                    self.fold(s, &id, folded, tx);
                }
            }
            Key::Text(c) if c == "+" || c == "=" => {
                let zoom = (self.get)(s).zoom().farther(-1);
                self.zoom(s, zoom, tx);
            }
            Key::Text(c) if c == "-" => {
                let zoom = (self.get)(s).zoom().farther(1);
                self.zoom(s, zoom, tx);
            }
            Key::Text(c) if c.eq_ignore_ascii_case("t") && self.today.is_some() => {
                self.go_to_today(s, tx);
            }
            _ => return false,
        }
        true
    }
}
