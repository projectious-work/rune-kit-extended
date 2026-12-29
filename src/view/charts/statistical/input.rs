//! How input reaches the host: one event for each completed action (`STA-061` to `STA-064`).

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::state::{StatisticalEvent, StatisticalState, Step};
use super::text::{Formats, Words};
use crate::model::plot::PlotInput;
use crate::view::messages::{Messages, fill};

/// The factor of one step of zooming.
pub(super) const ZOOM: f64 = 2.0;

pub(super) type Handler<S> = Rc<dyn Fn(&mut S, StatisticalEvent, &mut Tx)>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Rc<dyn Fn(&S) -> &StatisticalState>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut StatisticalState>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) formats: Formats,
    /// The height of a row of the table, of the `Kit` of the last build.
    pub(super) row: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            formats: self.formats.clone(),
            row: self.row,
        }
    }
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: StatisticalEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn viewport(&self, s: &mut S, changed: bool, tx: &mut Tx) {
        if changed {
            let x = (self.get)(s).plot().viewport().x;
            self.send(s, StatisticalEvent::ViewportChanged(x), tx);
        }
    }

    /// An input of the plot. A drag reports once, when it ends; a press that moved nothing
    /// chooses the item under it.
    pub(super) fn input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize {
                width,
                height,
                scale,
            } => state.resize(width, height, scale),
            // The plot gets no pointer: the chart shows items, not a crosshair.
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Press { at } => {
                state.pressed = Some(state.plot().viewport());
                state.pointer = None;
                let plot = format!("{}/plot", state.key);
                state.plot_mut().apply(input);
                state.current = state.item_under(at).or(state.current);
                tx.focus(plot, false);
            }
            PlotInput::Release { at } => {
                state.plot_mut().apply(input);
                state.hold();
                let Some(began) = state.pressed.take() else {
                    return;
                };
                if began != state.plot().viewport() {
                    self.viewport(s, true, tx);
                } else if let Some(item) = state.item_under(at).and_then(|i| state.item(i)) {
                    self.send(s, StatisticalEvent::Activated(item), tx);
                }
            }
            PlotInput::Cancel => {
                state.plot_mut().apply(input);
                let moved = state
                    .pressed
                    .take()
                    .is_some_and(|v| v != state.plot().viewport());
                self.viewport(s, moved, tx);
            }
            PlotInput::Drag { .. } | PlotInput::Wheel { .. } | PlotInput::Zoom { .. } => {
                let before = state.plot().viewport();
                state.plot_mut().apply(input);
                state.hold();
                let changed = before != state.plot().viewport();
                let report = state.pressed.is_none();
                self.viewport(s, changed && report, tx);
            }
        }
    }

    pub(super) fn zoom(&self, s: &mut S, factor: f64, tx: &mut Tx) {
        let changed = (self.get_mut)(s).zoom(factor);
        self.viewport(s, changed, tx);
    }

    pub(super) fn show_all(&self, s: &mut S, tx: &mut Tx) {
        let changed = (self.get_mut)(s).show_all();
        self.viewport(s, changed, tx);
    }

    pub(super) fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, StatisticalEvent::TableToggled(on), tx);
    }

    /// Moves to another item and says it (`STA-071`).
    fn step(&self, s: &mut S, step: Step, messages: &Messages, tx: &mut Tx) {
        let before = (self.get)(s).plot().viewport();
        if !(self.get_mut)(s).step(step) {
            return;
        }
        // Read before the host hears of anything, which may change the window itself.
        let moved = (self.get)(s).plot().viewport() != before;
        self.say_current(s, messages, tx);
        // A step that leaves the window moves it, and that is committed state (`RKA-065`).
        self.viewport(s, moved, tx);
    }

    fn say_current(&self, s: &S, messages: &Messages, tx: &mut Tx) {
        let state = (self.get)(s);
        let words = Words {
            formats: &self.formats,
            messages,
        };
        let Some(at) = state.current else { return };
        let values = words.lines(state, at).join(", ");
        let text = fill(
            &messages.stat_point,
            &[("title", &words.title(state, at)), ("values", &values)],
        );
        tx.announce(text, LiveRegion::Polite);
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        if let Some(item) = (self.get)(s).current() {
            self.send(s, StatisticalEvent::Activated(item), tx);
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
        messages: &Messages,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("t")
        {
            self.toggle_table(s, tx);
            return true;
        }
        if (self.get)(s).shows_table() {
            return self.table_key(s, &event.key, tx);
        }
        match &event.key {
            Key::Left => self.step(s, Step::Left, messages, tx),
            Key::Right => self.step(s, Step::Right, messages, tx),
            Key::Up => self.step(s, Step::Up, messages, tx),
            Key::Down => self.step(s, Step::Down, messages, tx),
            Key::Home => self.step(s, Step::First, messages, tx),
            Key::End => self.step(s, Step::Last, messages, tx),
            Key::PageUp | Key::PageDown => {
                let by = if event.key == Key::PageUp { -1.0 } else { 1.0 };
                let changed = (self.get_mut)(s).pan(by);
                self.viewport(s, changed, tx);
            }
            Key::Enter => self.activate(s, tx),
            // Without anything to clear the key belongs to what is around the chart.
            Key::Escape => return (self.get_mut)(s).current.take().is_some(),
            Key::Text(c) if c == "+" || c == "=" => self.zoom(s, ZOOM, tx),
            Key::Text(c) if c == "-" => self.zoom(s, 1.0 / ZOOM, tx),
            Key::Text(c) if c == "0" => self.show_all(s, tx),
            _ => return false,
        }
        true
    }
}
