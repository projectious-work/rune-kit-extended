//! How the input of a chart reaches the host: one event for each completed action
//! (`CHT-031` to `CHT-034`).

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::grip::{is_press, on_handle};
use super::notes::{NoteMode, line as note_line};
use super::state::{ChartEvent, ChartState, Step, ValueMove};
use super::text::Formats;
use crate::model::base::Id;
use crate::model::plot::{PlotEvent, PlotInput};
use crate::view::messages::{ChartMessages, Messages, fill};
use crate::view::render::Pull;

/// The factor of one step of zooming.
pub(super) const ZOOM: f64 = 2.0;

/// The texts that an announcement needs.
pub(super) type Words<'a> = (&'a Messages, &'a ChartMessages);
pub(super) type Handler<S> = Rc<dyn Fn(&mut S, ChartEvent, &mut Tx)>;
/// Answers a value that the user wants to move.
pub(super) type Mover<S> = Rc<dyn Fn(&mut S, ValueMove, &mut Tx)>;
/// Finds the state of a chart in the host's state, also one that is inside another state.
pub(in crate::view) type Get<S> = Rc<dyn Fn(&S) -> &ChartState>;
pub(in crate::view) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut ChartState>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) emit: Option<Handler<S>>,
    /// Who puts moved values into the data; without it no value moves.
    pub(super) mover: Option<Mover<S>>,
    pub(super) formats: Formats,
    /// The height of a row of the table, of the `Kit` of the last build.
    pub(super) row: f32,
    /// What is announced when following begins and when it ends, of the last build.
    pub(super) said: Rc<[String; 2]>,
    /// What is announced when a note was added and when one was deleted.
    pub(super) said_note: Rc<[String; 2]>,
    /// Whether the user can write notes.
    pub(super) notes: NoteMode,
    /// What a press without a drag does.
    pub(super) press: Press,
    /// What follows after everything that the user did, for charts that belong together.
    pub(super) after: Option<After<S>>,
}

/// What follows after everything that the user did.
pub(super) type After<S> = Rc<dyn Fn(&mut S)>;

/// What a press on the plot without a drag does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Press {
    #[default]
    Nothing,
    /// It makes the value under it the current one.
    Pick,
    /// It also reports that value as chosen.
    Activate,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            mover: self.mover.clone(),
            formats: self.formats.clone(),
            row: self.row,
            said: Rc::clone(&self.said),
            said_note: Rc::clone(&self.said_note),
            notes: self.notes,
            press: self.press,
            after: self.after.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    /// Tells the charts that belong to this one that the user has done something.
    pub(super) fn done(&self, s: &mut S) {
        if let Some(after) = &self.after {
            after(s);
        }
    }

    pub(super) fn send(&self, s: &mut S, event: ChartEvent, tx: &mut Tx) {
        // An action of the user renews what assistive technology is told.
        (self.get_mut)(s).retell();
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Says once that a live chart follows or pauses now, if it did not before (`LIV-052`).
    pub(super) fn switched(&self, s: &mut S, followed: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if !state.is_live() || state.follows() == followed {
            return;
        }
        state.retell();
        let said = &self.said[usize::from(!state.follows())];
        tx.announce(said.clone(), LiveRegion::Polite);
    }

    pub(super) fn toggle_follow(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let (before, on) = (state.follows(), !state.follows());
        state.set_follow(on);
        self.switched(s, before, tx);
        self.send(s, ChartEvent::FollowChanged(on), tx);
    }

    pub(super) fn viewport(&self, s: &mut S, changed: bool, tx: &mut Tx) {
        if changed {
            // A user who brought the end of the data back into view follows it again.
            (self.get_mut)(s).back_at_end();
            let view = (self.get)(s).plot().viewport();
            self.send(s, ChartEvent::ViewportChanged(view), tx);
        }
    }

    fn selection(&self, s: &mut S, changed: bool, tx: &mut Tx) {
        if changed {
            let range = (self.get)(s).plot().selection();
            self.send(s, ChartEvent::SelectionChanged(range), tx);
        }
    }

    /// An input of the plot. A drag reports once, when it ends.
    pub(super) fn input(&self, s: &mut S, input: PlotInput, finger: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if matches!(input, PlotInput::Press { .. }) {
            let held = finger && state.finger && self.mover.is_some();
            state.gripped = held && on_handle(state.handle(), input);
            state.finger = finger;
        }
        if state.gripped && is_press(input) {
            return;
        }
        let followed = state.follows();
        if self.mover.is_none() || !self.moves(s, input, finger, tx) {
            self.handle(s, input, tx);
        }
        self.switched(s, followed, tx);
        self.done(s);
    }

    /// Whether the input moves a value. A mouse takes the value that it presses; a finger pulls the
    /// handle of the current value, since a finger on the plot pans it or the page.
    fn moves(&self, s: &mut S, input: PlotInput, finger: bool, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Press { at } if !finger => {
                let Some(place) = state.graspable(at) else {
                    return false;
                };
                if state.grasp(place, at) {
                    let plot = format!("{}/plot", state.key);
                    tx.focus(plot, false);
                }
                state.is_moving()
            }
            _ if !state.is_moving() => false,
            PlotInput::Drag { at } => {
                state.carry(at);
                true
            }
            PlotInput::Release { at } => {
                state.carry(at);
                if !self.put_down(s, tx) && self.press == Press::Activate {
                    self.activate(s, tx);
                }
                true
            }
            PlotInput::Cancel => {
                state.put_down();
                true
            }
            PlotInput::Resize { .. } => false,
            _ => true,
        }
    }

    /// Ends a drag and asks the host for the value. Whether there is another one.
    fn put_down(&self, s: &mut S, tx: &mut Tx) -> bool {
        let moved = (self.get_mut)(s).put_down();
        let Some(moved) = moved else { return false };
        self.propose(s, moved, tx);
        true
    }

    fn propose(&self, s: &mut S, moved: ValueMove, tx: &mut Tx) {
        if let Some(mover) = &self.mover {
            mover(s, moved.clone(), tx);
            (self.get_mut)(s).settle(&moved);
        }
    }

    /// A finger on the handle of the current value.
    pub(super) fn pull(&self, s: &mut S, pull: Pull, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match pull.phase {
            Phase::Down => {
                let place = state.item().map(|item| (item.number, item.index));
                if let Some(place) = place {
                    state.grasp(place, [0.0, 0.0]);
                }
            }
            Phase::Move => state.carry(pull.by),
            Phase::Up if pull.cancelled => {
                state.put_down();
            }
            Phase::Up => {
                state.carry(pull.by);
                self.put_down(s, tx);
            }
        }
        self.done(s);
    }

    /// A tap on that handle is for the values under it.
    pub(super) fn tap(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.pick(at) && self.press == Press::Activate {
            self.activate(s, tx);
        }
        self.done(s);
    }

    /// Alt and an arrow move the current value by a step. Whether they did.
    fn nudge(&self, s: &mut S, key: &Key, say: Words<'_>, tx: &mut Tx) -> bool {
        let (across, up) = match key {
            Key::Up => (false, true),
            Key::Down => (false, false),
            Key::Right => (true, true),
            Key::Left => (true, false),
            _ => return false,
        };
        let state = (self.get)(s);
        if self.mover.is_none() || state.shows_table() || state.item().is_none() {
            return false;
        }
        // The values of such a chart grow to the left.
        let up = up != (across && state.spec().is_leftward());
        if let Some(moved) = state.nudged(across, up) {
            self.propose(s, moved, tx);
        }
        // What is there now, also where the host refused.
        self.announce(s, say, tx);
        self.done(s);
        true
    }

    fn handle(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.spec().is_horizontal() {
            // Nothing zooms or pans; a press reads the bar under it.
            match input {
                PlotInput::Press { at } => {
                    state.pointer = None;
                    state.pick(at);
                    let plot = format!("{}/plot", state.key);
                    tx.focus(plot, false);
                    return;
                }
                PlotInput::Drag { .. }
                | PlotInput::Release { .. }
                | PlotInput::Wheel { .. }
                | PlotInput::Zoom { .. } => return,
                _ => {}
            }
        }
        if matches!(input, PlotInput::Hover { .. } | PlotInput::Press { .. }) {
            // The pointer moved: the readout is of what is under it again.
            state.following.held = None;
        }
        let event = match input {
            PlotInput::Resize {
                width,
                height,
                scale,
            } => {
                state.resized(width, height, scale);
                state.plot_mut().apply(input)
            }
            PlotInput::Hover { at } => {
                state.pointer = at;
                state.plot_mut().apply(input)
            }
            PlotInput::Press { .. } => {
                state.dragging = Some(false);
                // The tooltip would show what is under the pointer no more.
                state.pointer = None;
                let plot = format!("{}/plot", state.key);
                tx.focus(plot, false);
                state.plot_mut().apply(input)
            }
            _ => state.plot_mut().apply(input),
        };
        if let PlotInput::Release { at } = input
            && self.press != Press::Nothing
            && state.dragging == Some(false)
            && !state.selecting
            && state.pick(at)
            && self.press == Press::Activate
        {
            state.dragging = None;
            self.activate(s, tx);
            return;
        }
        let state = (self.get_mut)(s);
        let ends = matches!(input, PlotInput::Release { .. } | PlotInput::Cancel);
        let dragged = match (&event, ends) {
            (_, true) => state.dragging.take() == Some(true),
            (Some(PlotEvent::Viewport(_)), false) if state.dragging.is_some() => {
                state.dragging = Some(true);
                return;
            }
            _ => false,
        };
        match event {
            Some(PlotEvent::Range(range)) => {
                self.send(s, ChartEvent::SelectionChanged(range), tx);
            }
            Some(PlotEvent::Viewport(_)) => self.viewport(s, true, tx),
            Some(PlotEvent::Proposal(_)) | None => self.viewport(s, dragged, tx),
        }
    }

    pub(super) fn zoom(&self, s: &mut S, factor: f64, at_current: bool, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        let changed = (self.get_mut)(s).zoom(factor, at_current);
        self.viewport(s, changed, tx);
        self.switched(s, followed, tx);
        self.done(s);
    }

    pub(super) fn show_all(&self, s: &mut S, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        let changed = (self.get_mut)(s).show_all();
        self.viewport(s, changed, tx);
        self.switched(s, followed, tx);
        // Without another event, the switch is what has changed (`LIV-015`, `RKA-065`).
        if !changed && !followed && (self.get)(s).follows() {
            self.send(s, ChartEvent::FollowChanged(true), tx);
        }
        self.done(s);
    }

    pub(super) fn toggle_series(&self, s: &mut S, series: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let shown = !state.is_shown(series);
        if state.set_shown(series, shown) {
            let series = series.clone();
            self.send(s, ChartEvent::SeriesToggled { series, shown }, tx);
        }
    }

    pub(super) fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, ChartEvent::TableToggled(on), tx);
    }

    fn announce(&self, s: &S, (messages, more): Words<'_>, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(item) = state.item() else { return };
        let x = self.formats.x(state.spec(), item.sample.x);
        let place = [item.number, item.index];
        let words = (messages, more);
        let value = self
            .formats
            .full(words, state.spec(), state.places(), place);
        let text = fill(
            &messages.chart_point,
            &[("series", &item.series.title), ("x", &x), ("value", &value)],
        );
        let notes = state.notes_on(&item.series.id, item.sample.x);
        let text = notes.fold(text, |all, (number, note)| {
            format!("{all}. {}", note_line(more, number, note))
        });
        tx.announce(text, LiveRegion::Polite);
    }

    fn step(&self, s: &mut S, step: Step, extend: bool, words: Words<'_>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let before = state.plot().viewport();
        let (done, selected) = if extend {
            (true, state.extend(step))
        } else {
            (state.step(step), false)
        };
        // Read before the host hears of anything, which may change the window itself.
        let moved = state.plot().viewport() != before;
        if done {
            self.announce(s, words, tx);
        }
        // A step that leaves the window moves it, and that is committed state (`RKA-065`).
        self.viewport(s, moved, tx);
        self.selection(s, selected, tx);
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        let event = (self.get)(s).item().map(|item| ChartEvent::Activated {
            series: item.series.id.clone(),
            index: item.index,
            sample: item.sample,
        });
        if let Some(event) = event {
            self.send(s, event, tx);
        }
    }

    /// The keys that scroll the table.
    fn table_key(&self, s: &mut S, key: &Key, tx: &mut Tx) -> bool {
        let rows = format!("{}/table/rows", (self.get)(s).key);
        match key {
            Key::Up => tx.scroll_by_f64(rows, None, Some(-f64::from(self.row))),
            Key::Down => tx.scroll_by_f64(rows, None, Some(f64::from(self.row))),
            Key::PageUp => tx.scroll_page(rows, -1),
            Key::PageDown => tx.scroll_page(rows, 1),
            Key::Home => tx.scroll_to(rows, 0.0, 0.0),
            Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
            _ => return false,
        }
        true
    }

    /// The keys of the chart. `true` keeps the key from what is around the chart.
    pub(super) fn key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        messages: Words<'_>,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.alt && !mods.cmd && !mods.ctrl && !mods.shift {
            return self.nudge(s, &event.key, messages, tx);
        }
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("t")
        {
            self.toggle_table(s, tx);
            return true;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("f")
            && (self.get)(s).is_live()
        {
            self.toggle_follow(s, tx);
            return true;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("n")
            && self.notes == NoteMode::Edit
            && !(self.get)(s).shows_table()
        {
            self.begin_note(s, tx);
            return true;
        }
        if (self.get)(s).shows_table() {
            return self.table_key(s, &event.key, tx);
        }
        let followed = (self.get)(s).follows();
        let used = self.chart_key(s, event, messages, tx);
        // Stepping or panning out of the window pauses.
        self.switched(s, followed, tx);
        self.done(s);
        used
    }

    /// The keys of the plot.
    fn chart_key(&self, s: &mut S, event: &KeyEvent, say: Words<'_>, tx: &mut Tx) -> bool {
        let extend = event.mods.shift;
        let state = (self.get)(s);
        let across = state.spec().is_horizontal();
        // The keys go where the eye goes: up a stack is to the series above.
        let (up, down) = if state.stacks_up() {
            (Step::SeriesAfter, Step::SeriesBefore)
        } else {
            (Step::SeriesBefore, Step::SeriesAfter)
        };
        let turned = match &event.key {
            Key::Up => Step::Previous,
            Key::Down => Step::Next,
            Key::Left => Step::SeriesBefore,
            Key::Right => Step::SeriesAfter,
            _ => up,
        };
        if across && matches!(event.key, Key::Up | Key::Down | Key::Left | Key::Right) {
            self.step(s, turned, false, say, tx);
            return true;
        }
        match &event.key {
            Key::Left => self.step(s, Step::Previous, extend, say, tx),
            Key::Right => self.step(s, Step::Next, extend, say, tx),
            Key::Up => self.step(s, up, false, say, tx),
            Key::Down => self.step(s, down, false, say, tx),
            Key::Home => self.step(s, Step::First, false, say, tx),
            Key::End => self.step(s, Step::Last, false, say, tx),
            // A chart from left to right is always shown whole.
            Key::PageUp | Key::PageDown if across => return false,
            Key::PageUp | Key::PageDown => {
                let by = if event.key == Key::PageUp { -1.0 } else { 1.0 };
                let changed = (self.get_mut)(s).pan(by);
                self.viewport(s, changed, tx);
            }
            Key::Enter => self.activate(s, tx),
            Key::Escape => {
                let state = (self.get_mut)(s);
                if state.clear_selection() {
                    self.selection(s, true, tx);
                } else {
                    // Without anything to clear the key belongs to what is around the chart.
                    return state.clear_current();
                }
            }
            Key::Text(c) if across && "+=-0".contains(c.as_str()) => return false,
            Key::Text(c) if c == "+" || c == "=" => self.zoom(s, ZOOM, true, tx),
            Key::Text(c) if c == "-" => self.zoom(s, 1.0 / ZOOM, true, tx),
            Key::Text(c) if c == "0" => self.show_all(s, tx),
            _ => return false,
        }
        true
    }
}
