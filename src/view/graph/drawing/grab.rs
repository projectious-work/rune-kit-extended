//! Moves a part of a drawing by a drag or by keys, and tells the host how far or onto what
//! (`edit-beside`, `drag-parts`).

use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{Drag, Key, KeyEvent, Phase, Tx};
use rune_kit::zoom_pan::DRAG_THRESHOLD;

use super::super::board::Tap;
use super::{DrawingEvent, Hands, PartShift, look, middle_of};
use crate::model::base::Id;
use crate::model::drawing::grip::Grip;
use crate::model::drawing::{Area, Drawing, Part};

/// A part under the pressed pointer.
pub(super) struct Grabbed {
    id: Id,
    /// Where it was pressed, in points of the drawing.
    from: [f32; 2],
    /// How far it has gone, in units of its place; none while the pointer has not left the spot.
    by: Option<[f32; 2]>,
    /// The part that it would land on.
    onto: Option<Id>,
}

impl Grabbed {
    pub(super) fn is_moving(&self) -> bool {
        self.by.is_some()
    }

    /// Where the part will be.
    pub(super) fn shadow(&self, drawing: &Drawing) -> Option<Area> {
        let way = drawing.grip(&self.id)?.points(self.by?);
        Some(part(drawing, &self.id)?.area.moved(way))
    }

    /// The part that it would land on.
    pub(super) fn target<'a>(&self, drawing: &'a Drawing) -> Option<&'a Area> {
        Some(drawing.landing(part(drawing, self.onto.as_ref()?)?))
    }
}

fn part<'a>(drawing: &'a Drawing, id: &Id) -> Option<&'a Part> {
    drawing.parts().iter().find(|part| part.id == *id)
}

/// The parts that one can go onto.
fn targets<'a>(drawing: &'a Drawing, id: &Id) -> impl Iterator<Item = &'a Part> {
    let all: BTreeSet<_> = drawing.targets(id).collect();
    let parts = drawing.parts().iter();
    parts.filter(move |part| all.contains(&part.id))
}

/// The part under a point onto which one can go. The smallest one counts; if that is where the part is
/// already, there is none, also if a larger one lies around it.
fn under(drawing: &Drawing, id: &Id, at: [f32; 2]) -> Option<Id> {
    let size = |part: &Part| {
        let [_, _, w, h] = drawing.landing(part).bounds();
        w * h
    };
    let all: BTreeSet<_> = drawing.grip(id)?.around().iter().collect();
    let parts = drawing.parts().iter();
    let parts = parts.filter(|part| all.contains(&part.id));
    let parts = parts.filter(|part| drawing.landing(part).distance(at) <= 0.0);
    let found = &parts.min_by(|a, b| size(a).total_cmp(&size(b)))?.id;
    let goes = drawing.targets(id).any(|target| target == found);
    goes.then(|| found.clone())
}

/// The nearest of these parts in a direction. What lies to the side counts as farther, but is found.
pub(super) fn beyond(drawing: &Drawing, id: &Id, way: [f32; 2]) -> Option<Id> {
    let [x, y] = middle_of(part(drawing, id)?);
    let far = |part: &Part| {
        let [a, b] = middle_of(part);
        let along = (a - x) * way[0] + (b - y) * way[1];
        let aside = ((a - x) * way[1]).abs() + ((b - y) * way[0]).abs();
        (along > 0.5).then_some(along + 2.0 * aside)
    };
    let found = targets(drawing, id).filter_map(|part| Some((&part.id, far(part)?)));
    let found = found.min_by(|a, b| a.1.total_cmp(&b.1));
    found.map(|(id, _)| id.clone())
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
                from: at,
                by: None,
                onto: None,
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
            state.board.follow_edge(drag, &self.kit, tx);
            let at = state.board.content([drag.x, drag.y]);
            let made = state.made.borrow();
            let drawing = made.as_ref().map(|(_, _, drawing)| drawing);
            let Some((drawing, grip)) = drawing.and_then(|d| Some((d, d.grip(&grabbed.id)?)))
            else {
                drop(made);
                state.grabbed = None;
                return true;
            };
            grabbed.by = Some(grip.units([at[0] - grabbed.from[0], at[1] - grabbed.from[1]]));
            if matches!(grip, Grip::Onto(..)) {
                grabbed.onto = under(drawing, &grabbed.id, at);
            }
            drop(made);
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
        let (made, id) = (state.made.borrow(), &grabbed.id);
        let lands = made.as_ref().and_then(|(_, _, d)| d.grip(id));
        let lands = matches!(lands, Some(Grip::Onto(..)));
        drop(made);
        match grabbed.by {
            Some(_) if lands => {
                if let Some(onto) = grabbed.onto {
                    self.dropped(s, grabbed.id, onto, tx);
                }
            }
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

    /// Alt and an arrow key move the selected part by one step, or onto the next part in that direction.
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
        if matches!(grip, Grip::Onto(..)) {
            if let Some(onto) = beyond(&drawing, &id, way) {
                self.dropped(s, id, onto, tx);
            }
        } else {
            let by = grip.step(way);
            self.moved(s, id, by, tx);
        }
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

    fn moved(&self, s: &mut S, id: Id, by: [f32; 2], tx: &mut Tx) {
        // Neither a step of nothing nor one that is no number.
        if by == [0.0; 2] || by.iter().any(|v| !v.is_finite()) {
            return;
        }
        self.change(
            s,
            DrawingEvent::Moved {
                id,
                by: PartShift(by),
            },
            tx,
        );
    }

    fn dropped(&self, s: &mut S, id: Id, onto: Id, tx: &mut Tx) {
        self.change(s, DrawingEvent::Dropped { id, onto }, tx);
    }

    /// Tells the host, and keeps in their place the parts that did not move: the drawing begins at its
    /// outermost part, which may be the moved one.
    fn change(&self, s: &mut S, event: DrawingEvent, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.board.still(tx);
        let before = state.drawing(&self.kit);
        let there = state.board.place([0.0; 2]);
        self.report(s, event, tx);
        let state = (self.get_mut)(s);
        let after = state.drawing(&self.kit);
        if !Rc::ptr_eq(&before, &after) {
            let (a, b) = (before.origin(), after.origin());
            let at = [a[0] - b[0], a[1] - b[1]];
            // The new drawing can have another edge around it.
            look(state, &after, state.board.viewport(), &self.kit);
            state.board.pin(after.size(), at, there, tx);
        }
        tx.instant();
    }
}
