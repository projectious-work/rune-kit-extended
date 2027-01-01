//! How input reaches the host: one event for each completed action (`FIN-021` to `FIN-024`).

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Tx};

use super::state::{FinancialEvent, FinancialState, Pane};
use super::text::Formats;
use crate::model::base::Id;
use crate::model::plot::{PlotInput, Window};
use crate::view::messages::{Messages, fill};

/// The factor of one step of zooming.
pub(super) const ZOOM: f64 = 2.0;

pub(super) type Handler<S> = Rc<dyn Fn(&mut S, FinancialEvent, &mut Tx)>;

pub(super) type Get<S> = Rc<dyn Fn(&S) -> &FinancialState>;
pub(super) type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut FinancialState>;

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
    fn send(&self, s: &mut S, event: FinancialEvent, tx: &mut Tx) {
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
        self.send(s, FinancialEvent::FollowChanged(on), tx);
    }

    fn viewport(&self, s: &mut S, changed: bool, tx: &mut Tx) {
        if changed {
            // The user chose a window, which ends the pause of the toggle (`LIV-042`).
            (self.get_mut)(s).unpause();
        }
        if let Some((first, last)) = (self.get)(s).shown_periods().filter(|_| changed) {
            self.send(s, FinancialEvent::ViewportChanged { first, last }, tx);
        }
    }

    /// An input of one pane. A drag reports once, when it ends.
    pub(super) fn input(&self, s: &mut S, pane: Pane, input: PlotInput, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        self.handle(s, pane, input, tx);
        self.switched(s, followed, tx);
    }

    fn handle(&self, s: &mut S, pane: Pane, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if matches!(input, PlotInput::Hover { .. } | PlotInput::Press { .. }) {
            // The pointer moved: the readout is of what is under it again.
            state.release_readout();
        }
        match input {
            // The chart draws its own crosshair through both panes.
            PlotInput::Hover { at: Some(at) } => state.pointer = Some((pane, at)),
            // The pointer may already be over the other pane, which then keeps it.
            PlotInput::Hover { at: None } => {
                state.pointer = state.pointer.filter(|(of, _)| *of != pane);
            }
            PlotInput::Press { .. } => {
                state.dragging = Some(state.x());
                state.pointer = None;
                let plot = format!("{}/plot", state.key);
                state.apply(pane, input);
                tx.focus(plot, false);
            }
            PlotInput::Release { .. } | PlotInput::Cancel => {
                state.apply(pane, input);
                let began: Option<Window> = state.dragging.take();
                let moved = began.is_some_and(|x| x != state.x());
                self.viewport(s, moved, tx);
            }
            _ => {
                let changed = state.apply(pane, input);
                // While a drag runs, and for a new size, there is nothing to report.
                let report = state.dragging.is_none()
                    && matches!(input, PlotInput::Wheel { .. } | PlotInput::Zoom { .. });
                self.viewport(s, changed && report, tx);
            }
        }
    }

    pub(super) fn zoom(&self, s: &mut S, factor: f64, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        let changed = (self.get_mut)(s).zoom(factor);
        self.viewport(s, changed, tx);
        self.switched(s, followed, tx);
    }

    pub(super) fn show_all(&self, s: &mut S, tx: &mut Tx) {
        let followed = (self.get)(s).follows();
        let changed = (self.get_mut)(s).show_all();
        // All periods may have been in view; the pause of the toggle ends even so (`LIV-014`).
        (self.get_mut)(s).unpause();
        self.viewport(s, changed, tx);
        self.switched(s, followed, tx);
        // Without another event, the switch is what has changed (`LIV-015`, `RKA-065`).
        if !changed && !followed && (self.get)(s).follows() {
            self.send(s, FinancialEvent::FollowChanged(true), tx);
        }
    }

    pub(super) fn toggle_overlay(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let shown = !state.is_shown(id);
        if state.set_shown(id, shown) {
            let id = id.clone();
            self.send(s, FinancialEvent::OverlayToggled { id, shown }, tx);
        }
    }

    pub(super) fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, FinancialEvent::TableToggled(on), tx);
    }

    /// Says the readout of the current mark (`FIN-031`).
    fn announce(&self, s: &S, messages: &Messages, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some((mark, lines)) =
            super::parts::readout_lines(state, &self.formats, messages, |name| Cow::Borrowed(name))
        else {
            return;
        };
        let values = lines.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>();
        let time = self.formats.span(messages, state.spec(), &mark);
        let text = fill(
            &messages.financial_point,
            &[("time", &time), ("values", &values.join(", "))],
        );
        tx.announce(text, LiveRegion::Polite);
    }

    fn step(
        &self,
        s: &mut S,
        by: Option<bool>,
        to_end: Option<bool>,
        messages: &Messages,
        tx: &mut Tx,
    ) {
        let state = (self.get_mut)(s);
        let before = state.x();
        // The keyboard takes over from a resting pointer.
        state.pointer = None;
        if state.step_mark(by, to_end) {
            let moved = state.x() != before;
            self.announce(s, messages, tx);
            self.viewport(s, moved, tx);
        }
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        let mark = state
            .current_mark()
            .and_then(|m| state.marks()?.marks.get(m).copied());
        if let Some(mark) = mark {
            let (first, last) = (mark.first, mark.last);
            self.send(s, FinancialEvent::Activated { first, last }, tx);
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
        let used = self.chart_key(s, &event.key, messages, tx);
        // Stepping or panning out of the window pauses.
        self.switched(s, followed, tx);
        used
    }

    /// The keys of the panes.
    fn chart_key(&self, s: &mut S, key: &Key, messages: &Messages, tx: &mut Tx) -> bool {
        match key {
            Key::Left => self.step(s, Some(false), None, messages, tx),
            Key::Right => self.step(s, Some(true), None, messages, tx),
            Key::Home => self.step(s, None, Some(false), messages, tx),
            Key::End => self.step(s, None, Some(true), messages, tx),
            Key::PageUp | Key::PageDown => {
                let by = if *key == Key::PageUp { -1.0 } else { 1.0 };
                let changed = (self.get_mut)(s).pan(by);
                self.viewport(s, changed, tx);
            }
            Key::Enter => self.activate(s, tx),
            // Without a current mark the key belongs to what is around the chart.
            Key::Escape => return (self.get_mut)(s).clear_current(),
            Key::Text(c) if c == "+" || c == "=" => self.zoom(s, ZOOM, tx),
            Key::Text(c) if c == "-" => self.zoom(s, 1.0 / ZOOM, tx),
            Key::Text(c) if c == "0" => self.show_all(s, tx),
            _ => return false,
        }
        true
    }
}
