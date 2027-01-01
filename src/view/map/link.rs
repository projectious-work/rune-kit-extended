//! How the input of a map reaches the host: one event for each completed action.

use std::rc::Rc;

use rune::{Key, KeyEvent, LiveRegion, Phase, Tx};

use super::moving::PlaceMove;
use super::state::{Ended, MapEvent, MapState, Target};
use super::text::{Formats, Words};
use crate::model::map::Toward;
use crate::model::plot::PlotInput;
use crate::view::charts::shared::{is_press, on_handle};
use crate::view::messages::{MapMessages, MoveMessages, fill};
use crate::view::render::Pull;

/// The factor of one step of zooming.
pub(super) const ZOOM: f64 = 1.6;
/// How far a key moves the map, in points.
const STEP: f32 = 60.0;

type Handler<S> = Rc<dyn Fn(&mut S, MapEvent, &mut Tx)>;

/// Answers a place that the user wants to move.
type Mover<S> = Rc<dyn Fn(&mut S, PlaceMove, &mut Tx)>;

/// How the handlers find the state and the host.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &MapState,
    pub(super) get_mut: fn(&mut S) -> &mut MapState,
    pub(super) emit: Option<Handler<S>>,
    /// Who puts moved places into the data; without it no place moves.
    pub(super) mover: Option<Mover<S>>,
    pub(super) formats: Formats,
    /// Of the `Kit` of the last build: the height of a row of the table, the largest radius of a
    /// circle, and the radius of one without a value.
    pub(super) row: f32,
    pub(super) circle: [f32; 2],
    pub(super) messages: Rc<MapMessages>,
    pub(super) moves: Rc<MoveMessages>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            mover: self.mover.clone(),
            formats: self.formats.clone(),
            row: self.row,
            circle: self.circle,
            messages: Rc::clone(&self.messages),
            moves: Rc::clone(&self.moves),
        }
    }
}

impl<S: 'static> Link<S> {
    fn send(&self, s: &mut S, event: MapEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    fn moved(&self, s: &mut S, changed: bool, tx: &mut Tx) {
        if changed {
            let view = (self.get)(s).viewport();
            self.send(s, MapEvent::ViewChanged(view), tx);
        }
    }

    fn selected(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get)(s);
        if let Some(target) = state.current() {
            let words = Words {
                state,
                messages: &self.messages,
                formats: &self.formats,
            };
            tx.announce(words.said(target), LiveRegion::Polite);
        }
        let item = state.selected();
        self.send(s, MapEvent::Selected(item), tx);
    }

    fn activate(&self, s: &mut S, tx: &mut Tx) {
        if let Some(item) = (self.get)(s).selected() {
            self.send(s, MapEvent::Activated(item), tx);
        }
    }

    pub(super) fn zoom(&self, s: &mut S, factor: f64, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let [width, height] = state.frame.size;
        let middle = [width / 2.0, height / 2.0];
        // Around what is selected, where that is in view.
        let at = state.current().and_then(|t| state.anchor(t));
        let seen = at.filter(|&[x, y]| (0.0..=width).contains(&x) && (0.0..=height).contains(&y));
        let changed = state.frame.zoom_at(seen.unwrap_or(middle), factor);
        self.moved(s, changed, tx);
    }

    pub(super) fn show_all(&self, s: &mut S, tx: &mut Tx) {
        let changed = (self.get_mut)(s).show_all();
        self.moved(s, changed, tx);
    }

    pub(super) fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let on = !state.shows_table();
        state.set_table(on);
        self.send(s, MapEvent::TableToggled(on), tx);
    }

    /// Two fingers move the map, on a screen that is touched.
    pub(super) fn slide(&self, s: &mut S, [dx, dy]: [f32; 2], tx: &mut Tx) {
        let changed = (self.get_mut)(s).frame.pan(dx, dy);
        self.moved(s, changed, tx);
    }

    /// Makes what is at a place of the view the selected item, or reports it where it was that.
    pub(super) fn click(&self, s: &mut S, at: [f32; 2], tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let [most, plain] = self.circle;
        let target = state.under(at, most, plain);
        match state.choose(target) {
            Some(true) => self.activate(s, tx),
            Some(false) => self.selected(s, tx),
            None => {}
        }
    }

    fn propose(&self, s: &mut S, moved: PlaceMove, tx: &mut Tx) {
        if let Some(mover) = &self.mover {
            mover(s, moved, tx);
        }
    }

    /// A finger on the handle of the selected place.
    pub(super) fn pull(&self, s: &mut S, pull: Pull, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let Some(place) = state.current_place() else {
            return;
        };
        let from = state.anchor(Target::Place(place));
        if let Some([x, y]) = from.filter(|_| pull.phase != Phase::Down && !pull.cancelled) {
            state.carry(place, [x + pull.by[0], y + pull.by[1]]);
        }
        if pull.cancelled {
            state.carried = None;
        } else if pull.phase == Phase::Up
            && let Some(moved) = state.put_down()
        {
            self.propose(s, moved, tx);
        }
    }

    /// Alt and an arrow move the selected place by a step. Whether they did.
    fn nudge(&self, s: &mut S, key: &Key, tx: &mut Tx) -> bool {
        let toward = match key {
            Key::Left => Toward::Left,
            Key::Right => Toward::Right,
            Key::Up => Toward::Up,
            Key::Down => Toward::Down,
            _ => return false,
        };
        let state = (self.get)(s);
        let Some(place) = state.current_place().filter(|_| !state.shows_table()) else {
            return false;
        };
        if self.mover.is_none() {
            return false;
        }
        if let Some(moved) = state.nudged(toward) {
            self.propose(s, moved, tx);
        }
        // Where it is now, also where the host refused.
        if let Some(place) = (self.get)(s).spec().places.get(place) {
            let at = self.degrees(place.at);
            let said = fill(&self.moves.place, &[("name", &place.title), ("at", &at)]);
            tx.announce(said, LiveRegion::Polite);
        }
        true
    }

    /// A place in words.
    pub(super) fn degrees(&self, at: [f64; 2]) -> String {
        let [east, north] = at.map(|v| self.formats.numbers.number(v));
        fill(&self.moves.degrees, &[("north", &north), ("east", &east)])
    }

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
        match input {
            PlotInput::Resize { width, height, .. } => {
                if state.frame.size != [width, height] {
                    state.frame.resize([width, height]);
                }
            }
            PlotInput::Hover { at } => state.pointer = at,
            PlotInput::Wheel { at, dx, dy } => {
                let zoomed = dy != 0.0 && {
                    let factor = 2f64.powf(f64::from(dy) / 100.0);
                    state.frame.zoom_at(at, factor)
                };
                let panned = dx != 0.0 && state.frame.pan(dx, 0.0);
                self.moved(s, zoomed || panned, tx);
            }
            PlotInput::Zoom { at, factor } => {
                let changed = state.frame.zoom_at(at, f64::from(factor));
                self.moved(s, changed, tx);
            }
            PlotInput::Press { at } => {
                let [most, plain] = self.circle;
                // A finger on the map moves the map; it pulls the handle of a place.
                let under = (self.mover.is_some() && !finger).then(|| state.under(at, most, plain));
                let held = match under.flatten() {
                    Some(Target::Place(place)) => Some(place),
                    _ => None,
                };
                state.press(at, held);
                tx.focus(format!("{}/plot", state.key), false);
            }
            PlotInput::Drag { at } => {
                let before = state.current();
                state.drag_to(at);
                // A place that the mouse takes is selected, as after a click.
                if state.current() != before {
                    let item = state.selected();
                    self.send(s, MapEvent::Selected(item), tx);
                }
            }
            PlotInput::Release { at } => match state.release(at) {
                Ended::Click(at) => self.click(s, at, tx),
                Ended::Placed(moved) => self.propose(s, moved, tx),
                Ended::Moved => self.moved(s, true, tx),
                Ended::Nothing => {}
            },
            PlotInput::Cancel => state.cancel(),
        }
    }

    /// Tells what a step of the keyboard selected.
    fn stepped(&self, s: &mut S, step: Option<bool>, tx: &mut Tx) {
        if let Some(moved) = step {
            self.selected(s, tx);
            self.moved(s, moved, tx);
        }
    }

    fn arrow(&self, s: &mut S, toward: Toward, shift: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if shift {
            let (dx, dy) = match toward {
                Toward::Left => (STEP, 0.0),
                Toward::Right => (-STEP, 0.0),
                Toward::Up => (0.0, STEP),
                Toward::Down => (0.0, -STEP),
            };
            let changed = state.frame.pan(dx, dy);
            self.moved(s, changed, tx);
        } else {
            let step = state.walk_toward(toward);
            self.stepped(s, step, tx);
        }
    }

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

    /// The keys of the map. `true` keeps the key from what is around it.
    pub(super) fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.alt && !mods.cmd && !mods.ctrl && !mods.shift {
            return self.nudge(s, &event.key, tx);
        }
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        let letter = match &event.key {
            Key::Text(text) => text.to_lowercase(),
            _ => String::new(),
        };
        if letter == "t" {
            self.toggle_table(s, tx);
            return true;
        }
        if (self.get)(s).shows_table() {
            return self.table_key(s, &event.key, tx);
        }
        let by = |s: &mut S, steps| (self.get_mut)(s).walk_by(steps);
        let step = match (&event.key, letter.as_str()) {
            (Key::Home, _) => by(s, isize::MIN),
            (Key::End, _) => by(s, isize::MAX),
            (Key::PageDown, _) | (_, "n") => by(s, 1),
            (Key::PageUp, _) | (_, "p") => by(s, -1),
            _ => return self.map_key(s, event, &letter, tx),
        };
        self.stepped(s, step, tx);
        true
    }

    fn map_key(&self, s: &mut S, event: &KeyEvent, letter: &str, tx: &mut Tx) -> bool {
        let shift = event.mods.shift;
        match (&event.key, letter) {
            (Key::Left, _) => self.arrow(s, Toward::Left, shift, tx),
            (Key::Right, _) => self.arrow(s, Toward::Right, shift, tx),
            (Key::Up, _) => self.arrow(s, Toward::Up, shift, tx),
            (Key::Down, _) => self.arrow(s, Toward::Down, shift, tx),
            (Key::Enter, _) => self.activate(s, tx),
            (_, "+" | "=") => self.zoom(s, ZOOM, tx),
            (_, "-") => self.zoom(s, 1.0 / ZOOM, tx),
            (_, "0") => self.show_all(s, tx),
            (Key::Escape, _) => {
                // Without a selection the key belongs to what is around the map.
                if (self.get_mut)(s).choose(None).is_none() {
                    return false;
                }
                self.selected(s, tx);
            }
            _ => return false,
        }
        true
    }
}
