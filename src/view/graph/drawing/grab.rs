//! Moves a part of a drawing by a drag or by keys, and tells the host how far (`edit-beside`).

use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, Phase, Tx};
use rune_kit::zoom_pan::DRAG_THRESHOLD;

use super::super::board::Tap;
use super::{DrawingEvent, Hands, PartShift};
use crate::model::base::Id;
use crate::model::drawing::{Area, Drawing};

/// A part under the pressed pointer.
pub(super) struct Grabbed {
    id: Id,
    /// How far it has gone, in units of its place; none while the pointer has not left the spot.
    by: Option<[f32; 2]>,
}

impl Grabbed {
    pub(super) fn is_moving(&self) -> bool {
        self.by.is_some()
    }

    /// Where the part will be.
    pub(super) fn shadow(&self, drawing: &Drawing) -> Option<Area> {
        let by = self.by?;
        let unit = drawing.grip(&self.id)?.unit;
        let part = drawing.parts().iter().find(|p| p.id == self.id)?;
        Some(part.area.moved([by[0] * unit[0], by[1] * unit[1]]))
    }
}

impl<S: 'static> Hands<S> {
    /// Takes a drag that begins on a part that can be moved; `false` leaves it to the pane, which pans.
    /// A finger moves only the selected part, so that it can still pan everywhere else.
    pub(super) fn grab(&self, s: &mut S, drag: &Drag, tx: &mut Tx) -> bool {
        if !self.edits {
            return false;
        }
        let state = (self.get_mut)(s);
        if drag.phase == Phase::Down {
            state.grabbed = None;
            let at = state.board.content([drag.x, drag.y]);
            let reach = self.near / state.scale().max(0.01);
            let made = state.made.borrow();
            let Some((_, _, drawing)) = made.as_ref() else {
                return false;
            };
            let part = drawing.hit(at, reach).map(|at| &drawing.parts()[at].id);
            let part = part.filter(|id| drawing.is_movable(id));
            let part = part.filter(|id| !drag.touch || state.selected.as_ref() == Some(*id));
            let grabbed = part.map(|id| Grabbed {
                id: id.clone(),
                by: None,
            });
            drop(made);
            state.grabbed = grabbed;
            return state.grabbed.is_some();
        }
        let Some(grabbed) = &mut state.grabbed else {
            return false;
        };
        if drag.phase == Phase::Move {
            let begins = grabbed.by.is_none();
            if begins && drag.dx.hypot(drag.dy) < DRAG_THRESHOLD {
                return true;
            }
            let made = state.made.borrow();
            let grip = made.as_ref().and_then(|(_, _, d)| d.grip(&grabbed.id));
            drop(made);
            let Some(grip) = grip else {
                state.grabbed = None;
                return true;
            };
            let scale = state.board.scale().max(0.01);
            let way = [drag.dx / scale, drag.dy / scale];
            grabbed.by = Some([0, 1].map(|i| {
                let steps = (way[i] / grip.unit[i] / grip.step).round();
                steps * grip.step
            }));
            if begins {
                let id = grabbed.id.clone();
                self.select(s, &id, tx);
            }
            return true;
        }
        let Some(grabbed) = state.grabbed.take() else {
            return false;
        };
        if drag.cancelled() {
            return true;
        }
        match grabbed.by {
            Some(by) => self.moved(s, grabbed.id, by, tx),
            None => {
                let tap = Tap {
                    at: state.board.content([drag.x, drag.y]),
                    twice: drag.clicks == 2,
                };
                self.tap(s, tap, tx);
            }
        }
        true
    }

    /// Alt and an arrow key move the selected part by one step.
    pub(super) fn nudge(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if !self.edits || !mods.alt || mods.ctrl || mods.cmd || mods.shift {
            return false;
        }
        let way = match event.key {
            Key::Left => [-1.0, 0.0],
            Key::Right => [1.0, 0.0],
            Key::Up => [0.0, -1.0],
            Key::Down => [0.0, 1.0],
            _ => return false,
        };
        let Some((at, drawing)) = (self.get_mut)(s).current() else {
            return false;
        };
        let id = drawing.parts()[at].id.clone();
        let Some(grip) = drawing.grip(&id) else {
            return false;
        };
        self.moved(s, id, way.map(|v| v * grip.step), tx);
        true
    }

    fn select(&self, s: &mut S, id: &Id, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let made = state.made.borrow();
        let at = made.as_ref();
        let at = at.and_then(|(_, _, d)| d.parts().iter().position(|p| p.id == *id));
        drop(made);
        self.choose(s, at, tx);
    }

    /// Tells the host, and keeps in their place the parts that did not move: the drawing begins at its
    /// outermost part, which may be the moved one.
    fn moved(&self, s: &mut S, id: Id, by: [f32; 2], tx: &mut Tx) {
        // Neither a step of nothing nor one that is no number.
        if by == [0.0; 2] || by.iter().any(|v| !v.is_finite()) {
            return;
        }
        let by = PartShift(by);
        let state = (self.get_mut)(s);
        state.board.still(tx);
        let before = state.drawing(&self.kit);
        let there = state.board.place([0.0; 2]);
        self.report(s, DrawingEvent::Moved { id, by }, tx);
        let state = (self.get_mut)(s);
        let after = state.drawing(&self.kit);
        if !Rc::ptr_eq(&before, &after) {
            let (a, b) = (before.origin(), after.origin());
            let at = [a[0] - b[0], a[1] - b[1]];
            state.board.loosen();
            state.board.pin(after.size(), at, there, tx);
        }
        tx.instant();
    }
}
