//! What pointer, touch and keyboard do to a special chart.

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::kind::Step;
use super::rail::SpecialMove;
use super::state::{SpecialEvent, SpecialState};
use super::zoom::ZOOM;
use crate::model::base::Id;
use crate::model::plot::PlotInput;
use crate::view::charts::grip::{is_press, on_handle};
use crate::view::charts::texts::Texts;
use crate::view::messages::{SpecialMessages, fill};
use crate::view::render::Pull;

/// How far a press moves before it draws a range.
const MOVED: f32 = 4.0;

pub(super) type Handler<S> = Rc<dyn Fn(&mut S, SpecialEvent, &mut Tx)>;
/// Answers a value that the user wants to move.
pub(super) type Mover<S> = Rc<dyn Fn(&mut S, SpecialMove, &mut Tx)>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: Rc<dyn Fn(&S) -> &SpecialState>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut SpecialState>,
    pub(super) emit: Option<Handler<S>>,
    /// Who puts moved values into the data; without it no value moves.
    pub(super) mover: Option<Mover<S>>,
    /// The height of a row of the table, of the `Kit` of the last build.
    pub(super) row: f32,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            mover: self.mover.clone(),
            row: self.row,
        }
    }
}

/// The name of an item: the cells that name it.
pub(super) fn name(state: &SpecialState, at: usize, texts: &Texts<SpecialMessages>) -> String {
    let words = state.look(texts).words;
    let cells = state.kind().cells(at, &words);
    let named = cells.into_iter().take(state.kind().named());
    named.collect::<Vec<_>>().join(", ")
}

/// The other cells of an item, each with its header.
pub(super) fn values(
    state: &SpecialState,
    at: usize,
    texts: &Texts<SpecialMessages>,
) -> Vec<String> {
    let (kind, words) = (state.kind(), state.look(texts).words);
    let pairs = kind.headers(&words).into_iter().zip(kind.cells(at, &words));
    // What says nothing about this item has no text.
    let rest = pairs
        .skip(kind.named())
        .filter(|(_, value)| !value.is_empty());
    rest.map(|(name, value)| words.pair(&name, &value))
        .collect()
}

/// The range of an axis in words.
fn range_text(state: &SpecialState, axis: usize, texts: &Texts<SpecialMessages>) -> String {
    let Some(variable) = state.records().and_then(|r| r.variables().get(axis)) else {
        return String::new();
    };
    let words = state.look(texts).words;
    let Some([from, to]) = state.ranges().get(axis).copied().flatten() else {
        return fill(&texts.no_range, &[("name", &variable.title)]);
    };
    let [from, to] =
        [from, to].map(|v| words.with(texts.numbers.places().computed(v), &variable.unit));
    let ends = [
        ("name", variable.title.as_str()),
        ("from", &from),
        ("to", &to),
    ];
    fill(&texts.range, &ends)
}

/// How many records are inside the ranges.
pub(super) fn inside_text(state: &SpecialState, texts: &Texts<SpecialMessages>) -> String {
    let [count, all] = state.inside().map(|n| texts.numbers.count(n));
    fill(&texts.inside, &[("count", &count), ("all", &all)])
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: SpecialEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, SpecialEvent::TableToggled(on), tx);
    }

    pub(super) fn toggle_magnifier(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.magnifies();
        if state.set_magnifier(on) {
            self.send(s, SpecialEvent::MagnifierToggled(on), tx);
        }
    }

    pub(super) fn show_shape(&self, s: &mut S, shape: usize, tx: &mut Tx) {
        if (self.get_mut)(s).set_shape(shape) {
            self.send(s, SpecialEvent::ShapeChanged(shape), tx);
        }
    }

    pub(super) fn toggle_series(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let shown = !state.is_shown(id);
        if state.set_shown(id, shown) {
            let id = id.clone();
            self.send(s, SpecialEvent::SeriesToggled { id, shown }, tx);
        }
    }

    pub(super) fn clear_ranges(&self, s: &mut S, texts: &Texts<SpecialMessages>, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        for axis in 0..state.ranges().len() {
            state.set_range(axis, None);
        }
        tx.announce(inside_text(state, texts), LiveRegion::Polite);
        self.send(s, SpecialEvent::RangesChanged, tx);
    }

    fn say(&self, s: &S, texts: &Texts<SpecialMessages>, tx: &mut Tx) {
        let state = (self.get)(s);
        let said = match state.current {
            Some(at) => {
                let (name, values) = (name(state, at, texts), values(state, at, texts).join(", "));
                fill(&texts.said, &[("name", &name), ("values", &values)])
            }
            None => state.kind().summary(&state.look(texts).words),
        };
        tx.announce(said, LiveRegion::Polite);
    }

    fn ranged(&self, s: &mut S, axis: usize, texts: &Texts<SpecialMessages>, tx: &mut Tx) {
        let state = (self.get)(s);
        let words = state.look(texts).words;
        let said = words.both(&range_text(state, axis, texts), &inside_text(state, texts));
        tx.announce(said, LiveRegion::Polite);
        self.send(s, SpecialEvent::RangesChanged, tx);
    }

    /// Zooms around a place, or the middle.
    pub(super) fn zoom(&self, s: &mut S, at: Option<[f32; 2]>, factor: f64, tx: &mut Tx) {
        if (self.get_mut)(s).zoom(at, factor) {
            self.send(s, SpecialEvent::ViewChanged, tx);
        }
    }

    pub(super) fn show_all(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.view().is_some() && state.set_view(None) {
            self.send(s, SpecialEvent::ViewChanged, tx);
        }
    }

    /// The input of a chart whose plane moves. Whether it was one for the plane.
    fn plane(&self, s: &mut S, input: PlotInput, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if state.kind().home().is_none() {
            return false;
        }
        // Only the first picture moves; the part beside it is the host's.
        let part = |at| {
            state
                .drawn()
                .and_then(|p| p.part)
                .is_some_and(|p| p.holds(at))
        };
        match input {
            PlotInput::Wheel { at, .. } | PlotInput::Zoom { at, .. } if part(at) => {}
            PlotInput::Wheel { at, dx, dy } => {
                let moved = dx != 0.0 && state.shift([dx, 0.0]);
                let zoomed = dy != 0.0 && state.zoom(Some(at), 2_f64.powf(f64::from(dy) / 100.0));
                if moved || zoomed {
                    state.grab_again(at);
                    self.send(s, SpecialEvent::ViewChanged, tx);
                }
            }
            PlotInput::Zoom { at, factor } => {
                state.let_go(true);
                self.zoom(s, Some(at), f64::from(factor), tx);
            }
            PlotInput::Press { at } => {
                let part = part(at);
                tx.focus(format!("{}/plot", state.key), false);
                // The magnifier goes with the finger, and the plane stays.
                state.pointer = state.magnifies().then_some(at);
                if !state.magnifies() && !part {
                    state.grab(at);
                }
            }
            PlotInput::Drag { at } if state.magnifies() => state.pointer = Some(at),
            PlotInput::Drag { at } => state.drag_to(at, MOVED),
            PlotInput::Release { at } => {
                if state.let_go(true) {
                    self.send(s, SpecialEvent::ViewChanged, tx);
                    return true;
                }
                state.current = state.item_under(at);
                if state.current.is_some() {
                    self.activate(s, tx);
                } else {
                    // What was read there stays after a finger is lifted.
                    state.pointer = Some(at);
                }
            }
            PlotInput::Cancel => {
                state.let_go(false);
            }
            _ => return false,
        }
        true
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        if let Some(item) = (self.get)(s).current() {
            self.send(s, SpecialEvent::Activated(item), tx);
        }
    }

    /// Whether the input moves a value. A mouse takes the value that it presses; a finger pulls the
    /// handle of the current item.
    fn moves(&self, s: &mut S, input: PlotInput, finger: bool, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Press { at } if !finger => {
                let Some(rail) = state.graspable(at) else {
                    return false;
                };
                state.grasp(rail, at);
                tx.focus(format!("{}/plot", state.key), false);
                true
            }
            _ if state.carried.is_none() => false,
            PlotInput::Drag { at } => {
                state.carry(at);
                true
            }
            PlotInput::Release { at } => {
                state.carry(at);
                if !self.put_down(s, tx) {
                    self.activate(s, tx);
                }
                true
            }
            PlotInput::Cancel => {
                state.carried = None;
                true
            }
            PlotInput::Resize { .. } => false,
            _ => true,
        }
    }

    /// Ends a drag and asks the host for the value. Whether there is another one.
    fn put_down(&self, s: &mut S, tx: &mut Tx) -> bool {
        let moved = (self.get_mut)(s).put_down();
        if let (Some(moved), Some(mover)) = (moved, &self.mover) {
            mover(s, moved, tx);
            return true;
        }
        false
    }

    /// A finger on the handle of the current item, which has its corner at `corner`.
    pub(super) fn pull(&self, s: &mut S, pull: Pull, corner: [f32; 2], tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let [x, y] = pull.by;
        // Where the finger came down.
        let from = [corner[0] + pull.at[0] - x, corner[1] + pull.at[1] - y];
        match pull.phase {
            Phase::Down => {
                if let Some(rail) = state.under_finger(from) {
                    state.grasp(rail, [0.0, 0.0]);
                }
            }
            Phase::Move => state.carry(pull.by),
            Phase::Up if pull.cancelled => state.carried = None,
            Phase::Up => {
                state.carry(pull.by);
                self.put_down(s, tx);
            }
        }
    }

    /// A tap on that handle is for the items under it.
    pub(super) fn tap(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if let Some(item) = state.item_under(at) {
            state.current = Some(item);
            self.activate(s, tx);
        }
    }

    /// Alt and an arrow move the value of the current item by a step, with Shift its second one.
    /// Whether they did.
    fn nudge(
        &self,
        s: &mut S,
        event: &KeyEvent,
        texts: &Texts<SpecialMessages>,
        tx: &mut Tx,
    ) -> bool {
        let up = match &event.key {
            Key::Up | Key::Right => true,
            Key::Down | Key::Left => false,
            _ => return false,
        };
        let state = (self.get)(s);
        let second = event.mods.shift;
        let Some(mover) = self.mover.as_ref().filter(|_| !state.shows_table()) else {
            return false;
        };
        if state.rail(second).is_none() {
            return false;
        }
        if let Some(moved) = state.nudged(second, up) {
            mover(s, moved, tx);
        }
        // What is there now, also where the host refused.
        self.say(s, texts, tx);
        true
    }

    pub(super) fn input(
        &self,
        s: &mut S,
        input: PlotInput,
        finger: bool,
        texts: &Texts<SpecialMessages>,
        tx: &mut Tx,
    ) {
        let state = (self.get_mut)(s);
        if matches!(input, PlotInput::Press { .. }) {
            let held = finger && state.finger && self.mover.is_some();
            state.gripped = held && on_handle(state.rail(false).map(|rail| rail.at()), input);
            state.finger = finger;
        }
        if state.gripped && is_press(input) {
            return;
        }
        if self.mover.is_some() && self.moves(s, input, finger, tx) {
            return;
        }
        if self.plane(s, input, tx) {
            return;
        }
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize { width, height, .. } => state.resize([width, height]),
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Press { at } => {
                state.pointer = None;
                tx.focus(format!("{}/plot", state.key), false);
                if let Some(axis) = state.axis_under(at) {
                    state.begin(axis, at);
                    return;
                }
                state.pressed = state.item_under(at);
                if state.pressed.is_some() {
                    // The readout stays after a finger is lifted.
                    state.current = state.pressed;
                }
            }
            PlotInput::Drag { at } => {
                if state
                    .pull
                    .is_some_and(|p| (at[1] - p.from[1]).abs() > MOVED)
                {
                    state.pull_to(at[1]);
                }
            }
            PlotInput::Release { at } => {
                if let Some(pull) = state.finish(true) {
                    let axis = pull.axis;
                    if (at[1] - pull.from[1]).abs() > MOVED {
                        self.ranged(s, axis, texts, tx);
                    } else if state.ranges()[axis].is_some() {
                        state.set_range(axis, None);
                        self.ranged(s, axis, texts, tx);
                    } else if let Some(item) = state.item_under(at) {
                        state.current = Some(item);
                        self.activate(s, tx);
                    }
                    return;
                }
                let pressed = state.pressed.take();
                if pressed.is_some() && pressed == state.item_under(at) {
                    self.activate(s, tx);
                }
            }
            PlotInput::Cancel => {
                state.pressed = None;
                state.finish(false);
            }
            // The wheel stays with the page.
            _ => {}
        }
    }

    /// The keys of parallel axes. Whether the key was one of them.
    fn axis_key(&self, s: &mut S, key: &Key, texts: &Texts<SpecialMessages>, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        let axis = state.axis;
        let last = state.ranges().len().saturating_sub(1);
        match key {
            Key::Left | Key::Right => {
                let back = matches!(key, Key::Left);
                state.axis = if back {
                    axis.saturating_sub(1)
                } else {
                    (axis + 1).min(last)
                };
                tx.announce(range_text(state, state.axis, texts), LiveRegion::Polite);
            }
            Key::Text(c) if c == "[" || c == "]" => {
                let records = state.records();
                let value = state.current.zip(records).and_then(|(at, r)| {
                    let record = r.records().get(at)?;
                    record.values.get(axis).copied().flatten()
                });
                let scale = records.and_then(|r| r.scales().get(axis).copied());
                let (Some(value), Some(scale)) = (value.filter(|v| v.is_finite()), scale) else {
                    return true;
                };
                let [from, to] = state.ranges()[axis].unwrap_or(scale);
                let range = if c == "[" {
                    [value, to.max(value)]
                } else {
                    [from.min(value), value]
                };
                state.set_range(axis, Some(range));
                self.ranged(s, axis, texts, tx);
            }
            Key::Backspace if state.ranges()[axis].is_some() => {
                state.set_range(axis, None);
                self.ranged(s, axis, texts, tx);
            }
            _ => return false,
        }
        true
    }

    /// The keys of the chart. `true` keeps the key from what is around the chart.
    pub(super) fn key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        texts: &Texts<SpecialMessages>,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl {
            return false;
        }
        if mods.alt && self.mover.is_some() && self.nudge(s, event, texts, tx) {
            return true;
        }
        if let Key::Text(c) = &event.key {
            if c.eq_ignore_ascii_case("t") {
                self.toggle_table(s, tx);
                return true;
            }
            let state = (self.get)(s);
            let shapes = state.kind().shapes(texts).len();
            if c.eq_ignore_ascii_case("v") && shapes > 1 && !state.shows_table() {
                self.show_shape(s, (state.shape() + 1) % shapes, tx);
                return true;
            }
        }
        let state = (self.get)(s);
        if state.shows_table() {
            return table_key(&state.key, self.row, &event.key, tx);
        }
        if state.kind().home().is_some()
            && let Key::Text(c) = &event.key
        {
            match c.as_str() {
                "+" | "=" => self.zoom(s, None, ZOOM, tx),
                "-" => self.zoom(s, None, 1.0 / ZOOM, tx),
                "0" => self.show_all(s, tx),
                "l" | "L" => self.toggle_magnifier(s, tx),
                _ => return false,
            }
            return true;
        }
        if state.ranged() && self.axis_key(s, &event.key, texts, tx) {
            return true;
        }
        let step = match &event.key {
            Key::Left => Step::Left,
            Key::Right => Step::Right,
            Key::Up => Step::Up,
            Key::Down => Step::Down,
            Key::Home => Step::First,
            Key::End => Step::Last,
            Key::Enter => {
                self.activate(s, tx);
                return true;
            }
            Key::Escape => {
                let state = (self.get_mut)(s);
                let pulled = state.finish(false).is_some();
                let moved = state.let_go(false);
                return state.current.take().is_some() || pulled || moved;
            }
            _ => return false,
        };
        let state = (self.get_mut)(s);
        if state.step(step) {
            let moved = state.follow();
            self.say(s, texts, tx);
            if moved {
                self.send(s, SpecialEvent::ViewChanged, tx);
            }
        }
        true
    }
}

/// The keys that scroll the table.
fn table_key(key: &str, row: f32, pressed: &Key, tx: &mut Tx) -> bool {
    let rows = format!("{key}/table/rows");
    let row = f64::from(row);
    match pressed {
        Key::Up => tx.scroll_by_f64(rows, None, Some(-row)),
        Key::Down => tx.scroll_by_f64(rows, None, Some(row)),
        Key::Left => tx.scroll_by_f64(format!("{key}/table/across"), Some(-2.0 * row), None),
        Key::Right => tx.scroll_by_f64(format!("{key}/table/across"), Some(2.0 * row), None),
        Key::PageUp => tx.scroll_page(rows, -1),
        Key::PageDown => tx.scroll_page(rows, 1),
        Key::Home => tx.scroll_to(rows, 0.0, 0.0),
        Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
        _ => return false,
    }
    true
}
