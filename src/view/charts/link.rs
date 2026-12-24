//! How the input of a chart reaches the host: one event for each completed action
//! (`CHT-031` to `CHT-034`).

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::state::{ChartEvent, ChartState, Step};
use super::text::Formats;
use crate::model::base::Id;
use crate::model::plot::{PlotEvent, PlotInput};
use crate::view::messages::{Messages, fill};

/// The factor of one step of zooming.
pub(super) const ZOOM: f64 = 2.0;

pub(super) type Handler<S> = Rc<dyn Fn(&mut S, ChartEvent, &mut Tx)>;
/// Finds the state of a chart in the host's state, also one that is inside another state.
pub(in crate::view) type Get<S> = Rc<dyn Fn(&S) -> &ChartState>;
pub(in crate::view) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut ChartState>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) formats: Formats,
    /// The height of a row of the table, of the `Kit` of the last build.
    pub(super) row: f32,
    /// What is announced when following begins and when it ends, of the last build.
    pub(super) said: Rc<[String; 2]>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            formats: self.formats.clone(),
            row: self.row,
            said: Rc::clone(&self.said),
        }
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn send(&self, s: &mut S, event: ChartEvent, tx: &mut Tx) {
        // An action of the user renews what assistive technology is told.
        (self.get_mut)(s).retell();
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Says once that a live chart follows or pauses now, if it did not before (`LIV-052`).
    fn switched(&self, s: &mut S, followed: bool, tx: &mut Tx) {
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

    fn viewport(&self, s: &mut S, changed: bool, tx: &mut Tx) {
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
    pub(super) fn input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        self.handle(s, input, tx);
        self.switched(s, followed, tx);
    }

    fn handle(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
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

    fn announce(&self, s: &S, tx: &mut Tx, template: &str) {
        let state = (self.get)(s);
        let Some(item) = state.item() else { return };
        let x = self.formats.x(state.spec(), item.sample.x);
        let value = item.sample.y.unwrap_or(0.0);
        let value = self.formats.value(&item.series.id, value);
        let text = fill(
            template,
            &[("series", &item.series.title), ("x", &x), ("value", &value)],
        );
        tx.announce(text, LiveRegion::Polite);
    }

    fn step(&self, s: &mut S, step: Step, extend: bool, template: &str, tx: &mut Tx) {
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
            self.announce(s, tx, template);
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
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("f")
            && (self.get)(s).is_live()
        {
            self.toggle_follow(s, tx);
            return true;
        }
        if (self.get)(s).shows_table() {
            return self.table_key(s, &event.key, tx);
        }
        let followed = (self.get)(s).follows();
        let used = self.chart_key(s, event, messages, tx);
        // Stepping or panning out of the window pauses.
        self.switched(s, followed, tx);
        used
    }

    /// The keys of the plot.
    fn chart_key(&self, s: &mut S, event: &KeyEvent, messages: &Messages, tx: &mut Tx) -> bool {
        let say = &messages.chart_point;
        let extend = event.mods.shift;
        match &event.key {
            Key::Left => self.step(s, Step::Previous, extend, say, tx),
            Key::Right => self.step(s, Step::Next, extend, say, tx),
            Key::Up => self.step(s, Step::SeriesBefore, false, say, tx),
            Key::Down => self.step(s, Step::SeriesAfter, false, say, tx),
            Key::Home => self.step(s, Step::First, false, say, tx),
            Key::End => self.step(s, Step::Last, false, say, tx),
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
            Key::Text(c) if c == "+" || c == "=" => self.zoom(s, ZOOM, true, tx),
            Key::Text(c) if c == "-" => self.zoom(s, 1.0 / ZOOM, true, tx),
            Key::Text(c) if c == "0" => self.show_all(s, tx),
            _ => return false,
        }
        true
    }
}
