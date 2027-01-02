//! Pointer, wheel, touch and keys over a 3D scene.

use rune::{Drag, El, Key, KeyEvent, MagnifyEvent, Phase, PointerEvent, Tx, WheelEvent};
use rune_kit::Kit;

use super::{Link, Tool};
use crate::solid::{Camera3, Direction, Hit3};
use crate::tools::Axis;
use crate::view::base::{SceneEvent, messages};
use crate::view::flat::{NEAR, SLOP, ZOOM, takes_wheel};
use crate::view::state::{Hold3, Moving};

/// How far the scene turns for each point that the pointer moves, in radians.
const TURN: f32 = 0.008;
/// How far an arrow key turns the scene, in radians.
const TURN_KEY: f32 = 0.15;
/// How far an arrow key with Shift moves the look, in points.
const PAN_KEY: f32 = 44.0;
/// How far a key flies, as a part of the distance to the target, and how much more with Shift.
const FLY_KEY: f32 = 0.06;
const FLY_FAST: f32 = 4.0;
/// How near a press has to be to an arrow, in points.
const ARROW_NEAR: f32 = 10.0;

impl<S: 'static> Link<S> {
    pub(super) fn change_camera(
        &self,
        s: &mut S,
        tx: &mut Tx,
        with: impl FnOnce(&mut Camera3, [f32; 2]),
    ) {
        let (mut camera, size) = self.look(s);
        with(&mut camera, size);
        let state = (self.get_mut)(s);
        (state.camera, state.fitting) = (camera, false);
        tx.instant();
    }

    pub(super) fn turn_to(&self, s: &mut S, from: Direction, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.camera.look(from);
        state.fitting = true;
        tx.instant();
    }

    pub(super) fn hit<'a>(&self, s: &'a S, at: [f32; 2]) -> Option<Hit3<'a>> {
        let (camera, size) = self.look(s);
        (self.scene)(s).pick(camera.ray(at, size), (self.get)(s).section)
    }

    /// What a press on an arrow of the move tool holds.
    fn grab(&self, s: &S, at: [f32; 2], touch: bool) -> Option<Hold3> {
        let (arrows, _) = self.handles(s)?;
        let (camera, size) = self.look(s);
        let near = ARROW_NEAR + NEAR[usize::from(touch)];
        let axis = arrows.pick(at, near, &camera, size)?;
        let object = self.movable(s)?;
        let start = axis.nearest(object.at, camera.ray(at, size))?;
        let moving = Moving {
            id: object.id.clone(),
            from: object.at,
            to: object.at,
        };
        Some(Hold3::Move(moving, axis, start))
    }

    fn drag(&self, s: &mut S, d: &Drag, kit: &Kit, tx: &mut Tx) {
        let at = [d.x, d.y];
        match d.phase {
            Phase::Down => {
                let hold = self.grab(s, at, d.touch).unwrap_or(Hold3::Pressed);
                (self.get_mut)(s).hold = hold;
            }
            Phase::Move => self.drag_on(s, d, tx),
            Phase::Up => {
                let hold = std::mem::take(&mut (self.get_mut)(s).hold);
                if d.cancelled() {
                    return;
                }
                match hold {
                    Hold3::Pressed => self.press(s, d, kit, tx),
                    Hold3::Move(Moving { id, from, to }, ..) if from != to => {
                        self.base.send(s, SceneEvent::Moved { id, from, to }, tx);
                    }
                    _ => {}
                }
            }
        }
    }

    fn drag_on(&self, s: &mut S, d: &Drag, tx: &mut Tx) {
        let at = [d.x, d.y];
        let (camera, size) = self.look(s);
        if matches!((self.get)(s).hold, Hold3::Pressed) {
            if d.dx.hypot(d.dy) < SLOP {
                return;
            }
            if self.guided {
                return;
            }
            // Shift turns one way of dragging into the other.
            let own = (self.get)(s).tool;
            let tool = match (own == Tool::Pan, tx.mods().shift) {
                (true, false) | (false, true) => Tool::Pan,
                _ if own == Tool::Fly => Tool::Fly,
                _ => Tool::Turn,
            };
            (self.get_mut)(s).hold = Hold3::Look([d.start_x, d.start_y], tool);
        }
        match (self.get)(s).hold.clone() {
            Hold3::Look(last, tool) => {
                let way = [at[0] - last[0], at[1] - last[1]];
                self.change_camera(s, tx, |camera, size| match tool {
                    Tool::Pan => camera.pan([-way[0], -way[1]], size),
                    Tool::Fly => {
                        // What is as far as the target stays under the pointer.
                        let turn = camera.unit(size) / camera.distance;
                        camera.turn_head(way[0] * turn, way[1] * turn);
                    }
                    _ => camera.orbit(-way[0] * TURN, way[1] * TURN),
                });
                (self.get_mut)(s).hold = Hold3::Look(at, tool);
            }
            Hold3::Move(mut moving, axis, start) => {
                let now = axis.nearest(moving.from, camera.ray(at, size));
                if let Some(now) = now.filter(|now| now.abs() <= crate::MAX_NUMBER) {
                    moving.to = along(moving.from, axis, now - start);
                }
                let state = (self.get_mut)(s);
                // The look must not follow an object that leaves the whole scene.
                (state.camera, state.fitting) = (camera, false);
                state.hold = Hold3::Move(moving, axis, start);
                tx.instant();
            }
            _ => {}
        }
    }

    /// A press without a drag.
    fn press(&self, s: &mut S, d: &Drag, kit: &Kit, tx: &mut Tx) {
        let hit = self.hit(s, [d.x, d.y]);
        let hit = hit.map(|hit| {
            let object = hit.object;
            ((object.id.clone(), object.name.clone()), hit.at, hit.part)
        });
        if self.chart.is_some() {
            self.read(s, [d.x, d.y], kit, tx);
            return;
        }
        if (self.get)(s).tool == Tool::Measure {
            let done = hit.and_then(|(_, at, _)| (self.get_mut)(s).measuring.take(at));
            if let Some(done) = done {
                self.base.send(s, SceneEvent::Measured(done), tx);
            }
            return;
        }
        let mods = tx.mods();
        let more = mods.shift || mods.cmd || mods.ctrl;
        let chosen = hit.as_ref().map(|(own, ..)| own.clone());
        self.base.choose(s, chosen, more, &messages(kit), tx);
        let Some(((id, _), at, part)) = hit else {
            return;
        };
        let opened = id.clone();
        self.base.send(s, SceneEvent::Pressed { id, at, part }, tx);
        if d.clicks == 2 {
            self.base.send(s, SceneEvent::Opened(opened), tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, kit: &Kit, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl {
            return false;
        }
        let way = match &event.key {
            Key::Left => [-1.0, 0.0],
            Key::Right => [1.0, 0.0],
            Key::Up => [0.0, 1.0],
            Key::Down => [0.0, -1.0],
            Key::Text(t) => return self.letter(s, t.as_str(), mods.shift, tx),
            Key::Enter => {
                let Some(id) = (self.get)(s).shared.current.clone() else {
                    return false;
                };
                self.base.enter(s, id, tx);
                return true;
            }
            Key::Escape if !(self.get)(s).shared.selection.is_empty() => {
                self.base.choose(s, None, false, &messages(kit), tx);
                return true;
            }
            _ => return false,
        };
        if self.flying(s) {
            self.change_camera(s, tx, |camera, _| {
                if mods.alt {
                    camera.turn_head(-way[0] * TURN_KEY, way[1] * TURN_KEY);
                } else {
                    fly(camera, [way[0], 0.0, way[1]], mods.shift);
                }
            });
            return true;
        }
        if mods.alt {
            return self.nudge(s, way, mods.shift, tx);
        }
        if self.guided {
            return false;
        }
        self.change_camera(s, tx, |camera, size| {
            if mods.shift {
                camera.pan([way[0] * PAN_KEY, -way[1] * PAN_KEY], size);
            } else {
                camera.orbit(way[0] * TURN_KEY, way[1] * TURN_KEY);
            }
        });
        true
    }

    /// Whether keys and wheel fly.
    fn flying(&self, s: &S) -> bool {
        (self.get)(s).tool == Tool::Fly && !self.guided
    }

    fn letter(&self, s: &mut S, letter: &str, fast: bool, tx: &mut Tx) -> bool {
        if self.guided {
            return false;
        }
        if self.flying(s) {
            let way = match letter.to_lowercase().as_str() {
                "w" => Some([0.0, 0.0, 1.0]),
                "s" => Some([0.0, 0.0, -1.0]),
                "a" => Some([-1.0, 0.0, 0.0]),
                "d" => Some([1.0, 0.0, 0.0]),
                "e" => Some([0.0, 1.0, 0.0]),
                "q" => Some([0.0, -1.0, 0.0]),
                _ => None,
            };
            if let Some(way) = way {
                self.change_camera(s, tx, |camera, _| fly(camera, way, fast));
                return true;
            }
        }
        match letter {
            "+" | "=" => self.change_camera(s, tx, |camera, _| camera.zoom(ZOOM)),
            "-" => self.change_camera(s, tx, |camera, _| camera.zoom(1.0 / ZOOM)),
            "0" => (self.get_mut)(s).fitting = true,
            "1" => self.turn_to(s, Direction::Front, tx),
            "3" => self.turn_to(s, Direction::Right, tx),
            "5" => self.turn_to(s, Direction::Corner, tx),
            "7" => self.turn_to(s, Direction::Top, tx),
            _ => return false,
        }
        true
    }

    /// Goes nearer to what the view shows above 1, and farther away below.
    fn nearer(&self, s: &mut S, factor: f32, tx: &mut Tx) {
        let flies = self.flying(s);
        self.change_camera(s, tx, |camera, _| {
            if flies {
                // The distance stays, so that every step is as long as the one before.
                let part = 1.0 - 1.0 / factor.max(0.1);
                camera.go([0.0, 0.0, part * camera.distance]);
            } else {
                camera.zoom(factor);
            }
        });
    }

    /// Asks to move the selected object by one step: along x or z, or along y with Shift.
    fn nudge(&self, s: &mut S, [right, up]: [f32; 2], high: bool, tx: &mut Tx) -> bool {
        let (camera, size) = self.look(s);
        let step = (self.scene)(s).grid_distance();
        let step = step.unwrap_or(10.0 * camera.unit(size));
        let Some(object) = self.movable(s) else {
            return false;
        };
        let (id, from) = (object.id.clone(), object.at);
        let to = match (right != 0.0, high) {
            (true, _) => along(from, Axis::X, right * step),
            (false, true) => along(from, Axis::Y, up * step),
            (false, false) => along(from, Axis::Z, -up * step),
        };
        self.base.send(s, SceneEvent::Moved { id, from, to }, tx);
        true
    }

    pub(super) fn input(&self, canvas: El, kit: &Kit) -> El {
        let of = || (self.clone(), kit.clone());
        let ((drag, drag_kit), (keys, key_kit)) = (of(), of());
        let [hover, leave, wheel, pinch, resize] = std::array::from_fn(|_| self.clone());
        canvas
            .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                (resize.get_mut)(s).shared.size = [width, height];
            })
            .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
                if !p.pressing {
                    let id = hover.hit(s, [p.x, p.y]).map(|hit| hit.object.id.clone());
                    let state = (hover.get_mut)(s);
                    if state.shared.hover != id {
                        state.shared.hover = id;
                        tx.instant();
                    }
                }
            })
            .on_hover_change(move |s: &mut S, inside, _| {
                if !inside {
                    (leave.get_mut)(s).shared.hover = None;
                }
            })
            .on_drag(move |s: &mut S, d: &mut Drag, tx| drag.drag(s, d, &drag_kit, tx))
            .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
                if wheel.guided || !takes_wheel(&(wheel.get)(s).shared.key, &e, tx) {
                    return false;
                }
                let factor = (e.dy * 0.004).clamp(-1.0, 1.0).exp();
                wheel.nearer(s, factor, tx);
                true
            })
            .on_magnify(move |s: &mut S, e: MagnifyEvent, tx| {
                if !pinch.guided {
                    pinch.nearer(s, 1.0 + e.delta, tx);
                }
                !pinch.guided
            })
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, &key_kit, tx))
    }
}

fn fly(camera: &mut Camera3, way: [f32; 3], fast: bool) {
    let step = camera.distance * FLY_KEY * if fast { FLY_FAST } else { 1.0 };
    camera.go(way.map(|part| part * step));
}

fn along(mut place: [f32; 3], axis: Axis, by: f32) -> [f32; 3] {
    place[axis.index()] += by;
    place
}
