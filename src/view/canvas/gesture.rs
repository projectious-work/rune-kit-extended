//! What a press, a drag and a release do with each tool. Places are points of the drawing.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::grip::{Around, Grip, dragged, middle};
use super::state::{CanvasState, GRID};
use super::tool::CanvasTool;
use super::writing::{Fonts, make_room};
use crate::model::base::Id;
use crate::model::base::target::LinkTarget;
use crate::model::canvas::{
    Course, Element, Form, Head, Look, POINTS, PenLine, Snapped, TextAlign, Words, around, attach,
    bounds, end_of, fitted, free_part, hit, inside, loop_out, move_part, outline, remove_points,
    resize, rotate, settle, snap, turned, with_framed,
};

/// The least way of the pointer that is a drag and not a press, in points of the view.
const STILL: f32 = 4.0;
/// How far away a thing snaps, in points of the view.
const SNAP: f32 = 8.0;
/// How near a handle must be, as a share of how near an element must be.
const GRIP: f32 = 0.68;
/// The size of a shape that is set down with a press, in points of the drawing.
const USUAL: [f32; 2] = [160.0, 100.0];
/// The size of a frame that is set down with a press.
const FRAMED: [f32; 2] = [480.0, 320.0];
/// The steps in which Shift turns.
const STEP: f32 = PI / 12.0;
/// How long the trail of the laser stays, in seconds.
const TRAIL: f64 = 0.9;
/// The most elements that something snaps to.
const OTHERS: usize = 400;

/// A press or a drag, at a point of the drawing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pointer {
    pub(super) at: [f32; 2],
    /// How far around it a thing still counts as hit.
    pub(super) reach: f32,
    pub(super) shift: bool,
    pub(super) alt: bool,
    /// Whether Ctrl or Command is held, which turns snapping round.
    pub(super) cmd: bool,
    pub(super) clicks: u32,
    /// Whether it moves the drawing, whatever the tool is.
    pub(super) pans: bool,
    pub(super) pressure: Option<f32>,
    pub(super) time: f64,
}

/// What goes on between a press and its release.
#[derive(Clone, Debug)]
pub(super) enum Doing {
    /// The drawing moves in the view; where the pointer is in the view.
    Pan([f32; 2]),
    /// A box is drawn, and what is in it gets chosen, beside what was.
    Band {
        from: [f32; 2],
        to: [f32; 2],
        base: Vec<Id>,
    },
    /// What is chosen moves.
    Move {
        from: [f32; 2],
        area: [f32; 4],
        moved: bool,
        /// What a press without a drag chooses alone.
        only: Option<Vec<Id>>,
        /// The copies that move instead, while Alt is held.
        copies: Vec<Id>,
    },
    /// A side of what is chosen moves.
    Resize { side: [i8; 2], area: Around },
    /// What is chosen turns.
    Turn {
        around: [f32; 2],
        from: f32,
        old: f32,
    },
    /// A shape is drawn.
    Shape { id: Id, from: [f32; 2] },
    /// The last point of a line moves; whether it has moved since the press.
    Line { id: Id, moved: bool, from: [f32; 2] },
    /// A line is drawn by hand.
    Pen { id: Id },
    /// A point of a line moves.
    Point { id: Id, index: usize },
    /// A part of an elbow line moves.
    Part { id: Id, part: usize },
    /// Elements are removed.
    Erase { gone: Vec<Id>, last: [f32; 2] },
    /// Something is shown.
    Laser,
    /// A record of the list in which the user is moves beside it. The list tells where.
    Carry,
}

/// What a gesture asks of the view beyond the state.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Asks {
    /// Whether the keyboard goes to the text that is being written.
    pub(super) writes: bool,
    /// Where the user wants a picture.
    pub(super) picture: Option<[f32; 2]>,
    /// An element whose link the user wants to open.
    pub(super) link: Option<String>,
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The box between two points; Shift makes it a square, Alt grows it to both sides.
fn between(from: [f32; 2], to: [f32; 2], even: bool, both: bool) -> [f32; 4] {
    let mut by = [to[0] - from[0], to[1] - from[1]];
    if even {
        let side = by[0].abs().max(by[1].abs());
        by = by.map(|v| if v < 0.0 { -side } else { side });
    }
    let start = if both {
        [from[0] - by[0], from[1] - by[1]]
    } else {
        from
    };
    around(&[start, [from[0] + by[0], from[1] + by[1]]])
}

/// The point on a line from `from` whose direction is one of 24.
fn straight(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    let by = [to[0] - from[0], to[1] - from[1]];
    let angle = (by[1].atan2(by[0]) / STEP).round() * STEP;
    let long = by[0].hypot(by[1]);
    [from[0] + angle.cos() * long, from[1] + angle.sin() * long]
}

impl CanvasState {
    /// The top element at a point that the user can choose.
    pub(super) fn found(&self, at: [f32; 2], reach: f32, locked: bool) -> Option<&Element> {
        let elements = self.canvas.elements().rev();
        let mut elements = elements.filter(|e| e.locked == locked);
        elements.find(|e| hit(e, at, reach))
    }

    fn snaps_now(&self, pointer: &Pointer) -> bool {
        self.snaps != pointer.cmd
    }

    fn snapped(&mut self, area: [f32; 4], sides: [bool; 4], ids: &[Id], p: &Pointer) -> [f32; 2] {
        self.guides.clear();
        let grid = self.grid.then_some(GRID);
        let camera = self.look_at();
        let others: Vec<[f32; 4]> = if self.snaps_now(p) && !self.grid {
            let shown = camera.shown(self.view.get());
            let still = self.seen(shown);
            let still = still.filter(|e| !ids.contains(&e.id));
            let still = still.filter(|e| !matches!(e.form, Form::Line(_) | Form::Pen(_)));
            still.take(OTHERS).map(|e| bounds(e)).collect()
        } else {
            Vec::new()
        };
        if others.is_empty() && grid.is_none() {
            return [0.0; 2];
        }
        let Snapped { by, guides } = snap(area, sides, &others, SNAP / camera.scale, grid);
        self.guides = guides;
        by
    }

    /// A point of a shape that is drawn, snapped.
    fn point_snapped(&mut self, at: [f32; 2], ids: &[Id], p: &Pointer) -> [f32; 2] {
        let by = self.snapped([at[0], at[1], 0.0, 0.0], [true; 4], ids, p);
        [at[0] + by[0], at[1] + by[1]]
    }

    /// Begins a gesture.
    pub(super) fn press(&mut self, p: Pointer, there: [f32; 2]) -> Asks {
        let mut asks = Asks::default();
        // The ground must not move away under the pointer because the drawing grows.
        self.camera_mut();
        if p.pans || self.holds {
            self.cancel();
            self.doing = Some(Doing::Pan(there));
            return asks;
        }
        // A press in the object that the user went into is for its parts, one beside it leaves it.
        let live = self.live.as_ref().and_then(|id| self.canvas.get(id));
        if live.is_some_and(|e| inside(p.at, &outline(e).0)) {
            return asks;
        }
        self.leave();
        // A press beside a text ends the writing, and does nothing else.
        if self.finish_writing() && self.tool == CanvasTool::Select && p.clicks < 2 {
            self.chosen.clear();
        }
        self.menu = None;
        let laying = matches!(self.doing, Some(Doing::Line { .. }));
        if !laying {
            self.cancel();
            self.canvas.hold_names();
            self.before = Some(self.canvas.clone());
        }
        match self.tool {
            CanvasTool::Hand => self.doing = Some(Doing::Pan(there)),
            CanvasTool::Select => self.press_select(&p, &mut asks),
            CanvasTool::Arrow | CanvasTool::Line => self.press_line(&p),
            CanvasTool::Pen => {
                let id = self.canvas.free_id("pen");
                let line = PenLine {
                    points: vec![[0.0; 2]],
                    pressures: p.pressure.into_iter().collect(),
                };
                let mut element = self.fresh(id.clone(), Form::Pen(line));
                element.area = [p.at[0], p.at[1], 0.0, 0.0];
                if self.canvas.add(element).is_ok() {
                    self.doing = Some(Doing::Pen { id });
                }
            }
            CanvasTool::Text => {
                self.write_at(p.at);
                asks.writes = self.writing.is_some();
            }
            CanvasTool::Image => {
                asks.picture = Some(p.at);
                self.tool = CanvasTool::Select;
            }
            CanvasTool::Comment => {
                self.tool = self.usual_tool();
                self.remark_at(p.at, p.reach);
            }
            CanvasTool::Eraser => {
                self.doing = Some(Doing::Erase {
                    gone: Vec::new(),
                    last: p.at,
                });
                self.erase(&p);
            }
            CanvasTool::Laser => {
                self.trail = vec![(p.at, p.time)];
                self.doing = Some(Doing::Laser);
            }
            tool => {
                let from = self.point_snapped(p.at, &[], &p);
                let id = self.canvas.free_id(tool.part());
                if let Some(form) = tool.boxed(&id) {
                    let mut element = self.fresh(id.clone(), form);
                    element.area = [from[0], from[1], 0.0, 0.0];
                    if self.canvas.add(element).is_ok() {
                        self.doing = Some(Doing::Shape { id, from });
                    }
                }
            }
        }
        asks
    }

    /// A new element with the look of the next one.
    fn fresh(&self, id: Id, form: Form) -> Element {
        let mut element = Element::new(id, form, [0.0; 4]);
        element.look = match element.form {
            // A frame keeps out of the way.
            Form::Frame(_) => Look::default(),
            _ => self.look,
        };
        element
    }

    fn press_select(&mut self, p: &Pointer, asks: &mut Asks) {
        let camera = self.look_at();
        let there = camera.place(p.at);
        // The edge of an element stays free, so that it can be dragged there.
        let near = p.reach * camera.scale * GRIP;
        let grips = self.grips(&camera).into_iter();
        // Points of a line come before the middles between them.
        let grip = grips
            .filter(|(_, at)| apart(*at, there) <= near)
            .min_by(|a, b| {
                let rank = |g: &(Grip, [f32; 2])| {
                    let late = matches!(g.0, Grip::Between(_));
                    apart(g.1, there) + if late { near } else { 0.0 }
                };
                rank(a).total_cmp(&rank(b))
            });
        if let Some((grip, _)) = grip
            && p.clicks < 2
        {
            self.press_grip(grip, p);
            return;
        }
        if let Some((grip, _)) = grip
            && self.press_grip_twice(grip)
        {
            return;
        }
        let found = self.found(p.at, p.reach, false).cloned();
        if p.clicks == 2 {
            self.press_twice(p, found.as_ref(), asks);
            return;
        }
        let Some(found) = found else {
            // Inside the frame of what is chosen, it moves.
            if let Some(Around { area, angle }) = self.around() {
                let [x, y] = turned(p.at, middle(area), -angle);
                let within = x >= area[0]
                    && x <= area[0] + area[2]
                    && y >= area[1]
                    && y <= area[1] + area[3];
                let line = matches!(self.picked().as_slice(), [e] if !e.holds_arrows());
                if within && !line && !p.shift && !self.picked().iter().any(|e| e.locked) {
                    self.begin_move(p, Some(Vec::new()));
                    return;
                }
            }
            let base = if p.shift {
                self.chosen.clone()
            } else {
                self.chosen.clear();
                self.inside = None;
                Vec::new()
            };
            self.doing = Some(Doing::Band {
                from: p.at,
                to: p.at,
                base,
            });
            return;
        };
        if let Some(inside) = &self.inside
            && !found.groups.contains(inside)
        {
            self.inside = None;
        }
        let whole = self.together(&found);
        let chosen = self.chosen.contains(&found.id);
        if p.shift {
            if chosen {
                self.chosen.retain(|id| !whole.contains(id));
                return;
            }
            self.chosen.extend(whole);
            self.begin_move(p, None);
        } else if chosen {
            self.begin_move(p, Some(whole));
        } else {
            self.chosen = whole;
            self.begin_move(p, None);
        }
    }

    /// The second press of a double click on a point of a line takes it away, and one on a part of an
    /// elbow line lets that part find its place itself again. Gives whether something happened.
    fn press_grip_twice(&mut self, grip: Grip) -> bool {
        let [id] = self.chosen.as_slice() else {
            return false;
        };
        let id = id.clone();
        let last = self.canvas.get(&id).map_or(0, |e| e.points().len());
        let changed = match grip {
            // At its ends a line gets its label, as elsewhere on it.
            Grip::Point(index) if index > 0 && index + 1 < last => {
                remove_points(&mut self.canvas, &id, &[index])
            }
            Grip::Between(part) if self.is_elbow(&id) => free_part(&mut self.canvas, &id, part),
            _ => false,
        };
        if changed {
            self.keep();
        }
        changed
    }

    /// The second press of a double click: goes into a group, or writes.
    fn press_twice(&mut self, p: &Pointer, found: Option<&Element>, asks: &mut Asks) {
        // The label of a shape without a fill is reached through its middle.
        let within = |e: &&Element| {
            let shape = matches!(e.form, Form::Rectangle | Form::Diamond | Form::Ellipse);
            shape && !e.locked && {
                let (points, _) = outline(e);
                inside(p.at, &points)
            }
        };
        let found = found.or_else(|| self.canvas.elements().rev().find(within));
        let Some(found) = found.cloned() else {
            asks.writes = self.write_free(p.at);
            return;
        };
        let depth = match &self.inside {
            Some(inside) => found.groups.iter().position(|g| g == inside),
            None => Some(found.groups.len()),
        };
        if let Some(group) = depth
            .and_then(|depth| depth.checked_sub(1))
            .and_then(|at| found.groups.get(at))
        {
            self.inside = Some(group.clone());
            self.chosen = self.together(&found);
            return;
        }
        self.chosen = vec![found.id.clone()];
        asks.writes = self.write(&found.id);
        if !asks.writes && !self.enter(&found.id) {
            // It can also come from others, who draw along or whose elements were pasted.
            asks.link = found.link.filter(|link| LinkTarget::is_address(link));
        }
    }

    /// Writes at a point: into the shape there, or a text of its own.
    fn write_at(&mut self, at: [f32; 2]) {
        let shape = self.canvas.elements().rev().find(|e| {
            let text = matches!(e.form, Form::Text(_));
            !e.locked && (text || !matches!(e.form, Form::Frame(_))) && {
                let (points, closed) = outline(e);
                (e.takes_label() || text) && closed && inside(at, &points)
            }
        });
        if let Some(id) = shape.map(|e| e.id.clone()) {
            self.write(&id);
        } else {
            self.write_free(at);
        }
        if !self.keeps {
            self.tool = CanvasTool::Select;
        }
    }

    /// Adds an empty text at a point and writes it.
    fn write_free(&mut self, at: [f32; 2]) -> bool {
        let before = self.canvas.clone();
        let id = self.canvas.free_id("text");
        let words = Words {
            text: String::new(),
            align: TextAlign::Left,
            wraps: false,
            ..self.words.clone()
        };
        let high = words.size * 1.25;
        let mut element = self.fresh(id.clone(), Form::Text(words));
        element.area = [at[0], at[1] - high / 2.0, 1.0, high];
        if self.canvas.add(element).is_err() {
            return false;
        }
        self.write_new(&id, before)
    }

    /// Writes the label of the one element that is chosen.
    pub(super) fn write_chosen(&mut self) -> bool {
        match self.chosen.as_slice() {
            [only] => {
                let id = only.clone();
                self.write(&id)
            }
            _ => false,
        }
    }

    fn begin_move(&mut self, p: &Pointer, only: Option<Vec<Id>>) {
        let area = CanvasState::box_of(self.picked()).unwrap_or_default();
        self.doing = Some(Doing::Move {
            from: p.at,
            area,
            moved: false,
            only,
            copies: Vec::new(),
        });
    }

    fn press_grip(&mut self, grip: Grip, p: &Pointer) {
        let Some(area) = self.around() else {
            return;
        };
        self.doing = match grip {
            Grip::Side(side) => Some(Doing::Resize { side, area }),
            Grip::Turn => {
                let around = middle(area.area);
                Some(Doing::Turn {
                    around,
                    from: angle(around, p.at),
                    old: area.angle,
                })
            }
            Grip::Point(index) => {
                let id = self.chosen[0].clone();
                Some(Doing::Point { id, index })
            }
            Grip::Between(before) => {
                let id = self.chosen[0].clone();
                if self.is_elbow(&id) {
                    self.doing = Some(Doing::Part { id, part: before });
                    return;
                }
                let index = before + 1;
                self.canvas.change(std::slice::from_ref(&id), |element| {
                    let mut points = plain(element);
                    if points.len() < POINTS {
                        points.insert(index.min(points.len()), p.at);
                        lay(element, &points);
                    }
                });
                // The change is part of the gesture, and each move begins from here.
                Some(Doing::Point { id, index })
            }
        };
    }

    fn is_elbow(&self, id: &Id) -> bool {
        let form = self.canvas.get(id).map(|e| &e.form);
        matches!(form, Some(Form::Line(line)) if line.course == Course::Elbow)
    }

    fn press_line(&mut self, p: &Pointer) {
        if let Some(Doing::Line { id, .. }) = self.doing.clone() {
            if self.is_elbow(&id) {
                // It has two ends and finds the points between them itself.
                self.pull_line(&id, p);
                self.end_line(false);
                return;
            }
            // A further point of a line that is set down point by point.
            let points = self.canvas.get(&id).map(Element::points);
            let points = points.unwrap_or_default();
            let last = points.len().saturating_sub(1);
            let near = |i: usize| points.get(i).is_some_and(|at| apart(*at, p.at) <= p.reach);
            if p.clicks >= 2 || (points.len() > 2 && last > 0 && near(last - 1)) {
                self.end_line(true);
                return;
            }
            if points.len() > 3 && near(0) {
                self.shape_line(&id, |points| {
                    if let (Some(first), Some(last)) = (points.first().copied(), points.last_mut())
                    {
                        *last = first;
                    }
                });
                self.end_line(false);
                return;
            }
            self.doing = Some(Doing::Line {
                id,
                moved: false,
                from: p.at,
            });
            return;
        }
        let from = self.point_snapped(p.at, &[], p);
        let id = self.canvas.free_id(self.tool.part());
        let heads = match self.tool {
            CanvasTool::Arrow => self.heads,
            _ => [Head::None; 2],
        };
        let mut element = Element::line(id.clone(), &[from, from], heads);
        element.look = self.look;
        if let Form::Line(line) = &mut element.form {
            line.course = self.course;
            if self.tool == CanvasTool::Arrow {
                line.ends[0] = attach(&self.canvas, p.at, p.reach, &[]);
            }
        }
        if self.canvas.add(element).is_ok() {
            self.doing = Some(Doing::Line {
                id,
                moved: false,
                from: p.at,
            });
        }
    }

    fn shape_line(&mut self, id: &Id, f: impl Fn(&mut Vec<[f32; 2]>)) {
        self.canvas.change(std::slice::from_ref(id), |element| {
            let mut points = plain(element);
            f(&mut points);
            lay(element, &points);
        });
    }

    /// Moves the last point of a line that is being drawn, also between two presses.
    fn pull_line(&mut self, id: &Id, p: &Pointer) {
        let arrow = self
            .canvas
            .get(id)
            .is_some_and(|e| matches!(&e.form, Form::Line(line) if line.heads != [Head::None; 2]));
        let points = self.canvas.get(id).map(Element::points);
        let points = points.unwrap_or_default();
        let before = points.len().checked_sub(2).map(|at| points[at]);
        let held = arrow
            .then(|| attach(&self.canvas, p.at, p.reach, std::slice::from_ref(id)))
            .flatten();
        self.aim = held.as_ref().map(|held| held.to.clone());
        let to = match (&held, before) {
            (Some(held), Some(before)) => end_of(&self.canvas, held, before).unwrap_or(p.at),
            (None, Some(before)) if p.shift => straight(before, p.at),
            _ => self.point_snapped(p.at, std::slice::from_ref(id), p),
        };
        self.canvas.change(std::slice::from_ref(id), |element| {
            let mut points = plain(element);
            if let Some(last) = points.last_mut() {
                *last = to;
            }
            lay(element, &points);
            if let Form::Line(line) = &mut element.form {
                line.ends[1].clone_from(&held);
            }
        });
        settle(&mut self.canvas, std::slice::from_ref(id));
    }

    /// Ends a line. `shorter` leaves out its last point, which only followed the pointer.
    pub(super) fn end_line(&mut self, shorter: bool) {
        let Some(Doing::Line { id, .. }) = self.doing.take() else {
            return;
        };
        if shorter && !self.is_elbow(&id) {
            self.shape_line(&id, |points| {
                if points.len() > 2 {
                    points.pop();
                }
            });
        }
        let long = self.canvas.get(&id).is_some_and(|e| {
            let points = e.points();
            points.windows(2).any(|p| apart(p[0], p[1]) > 1.0)
        });
        if !long {
            self.canvas.remove(std::slice::from_ref(&id));
        }
        // An arrow from an element to itself would lie under it.
        loop_out(&mut self.canvas, &id);
        self.finish(long.then_some(id));
    }

    /// Goes on with a gesture. `there` is the place in the view.
    pub(super) fn drag(&mut self, p: Pointer, there: [f32; 2], fonts: &Fonts) {
        let Some(mut doing) = self.doing.take() else {
            return;
        };
        match &mut doing {
            Doing::Pan(last) => {
                let by = [there[0] - last[0], there[1] - last[1]];
                self.camera_mut().pan(by);
                *last = there;
            }
            Doing::Band { from, to, base } => {
                *to = p.at;
                let area = around(&[*from, *to]);
                let mut chosen = base.clone();
                let covered = |e: &&Element| {
                    let [x, y, w, h] = bounds(e);
                    x >= area[0]
                        && y >= area[1]
                        && x + w <= area[0] + area[2]
                        && y + h <= area[1] + area[3]
                };
                for element in self.canvas.elements().filter(|e| !e.locked).filter(covered) {
                    if !chosen.contains(&element.id) {
                        chosen.push(element.id.clone());
                    }
                }
                self.chosen = chosen;
            }
            Doing::Move {
                from,
                area,
                moved,
                copies,
                ..
            } => {
                let still = STILL / self.look_at().scale;
                if *moved || apart(*from, p.at) >= still {
                    *moved = true;
                    *copies = self.pull(*from, *area, &p);
                    self.pull_in(*from, &p);
                }
            }
            Doing::Resize { side, area } => self.stretch(*side, *area, &p, fonts),
            Doing::Turn { around, from, old } => {
                let mut by = angle(*around, p.at) - *from;
                if p.shift {
                    by = ((*old + by) / STEP).round() * STEP - *old;
                }
                self.renew();
                let ids = self.chosen.clone();
                rotate(&mut self.canvas, &ids, *around, by);
                settle(&mut self.canvas, &ids);
            }
            Doing::Shape { id, from } => {
                let ids = [id.clone()];
                let at = self.point_snapped(p.at, &ids, &p);
                let area = between(*from, at, p.shift, p.alt);
                self.canvas.change(&ids, |element| element.area = area);
            }
            Doing::Line { id, moved, from } => {
                if *moved || apart(*from, p.at) >= STILL / self.look_at().scale {
                    *moved = true;
                    let id = id.clone();
                    self.pull_line(&id, &p);
                }
            }
            Doing::Pen { id } => {
                let least = 0.7 / self.look_at().scale;
                self.canvas.change(std::slice::from_ref(id), |element| {
                    let mut points = element.points();
                    let near = points.last().is_some_and(|last| apart(*last, p.at) < least);
                    if near || points.len() >= POINTS {
                        return;
                    }
                    points.push(p.at);
                    if let Form::Pen(line) = &mut element.form
                        && !line.pressures.is_empty()
                    {
                        line.pressures
                            .push(p.pressure.unwrap_or(0.5).clamp(0.0, 1.0));
                    }
                    element.set_points(&points);
                });
            }
            Doing::Point { id, index } => {
                let (id, index) = (id.clone(), *index);
                self.pull_point(&id, index, &p);
            }
            Doing::Part { id, part } => self.pull_part(id, *part, p.at),
            Doing::Erase { .. } => {
                self.doing = Some(doing);
                self.erase(&p);
                return;
            }
            Doing::Laser => {
                self.trail.push((p.at, p.time));
                self.trail.retain(|(_, time)| p.time - time < TRAIL);
            }
            Doing::Carry => {}
        }
        self.doing = Some(doing);
    }

    /// Goes back to the drawing before the gesture.
    pub(super) fn renew(&mut self) {
        if let Some(before) = &self.before {
            self.canvas = before.clone();
            self.canvas.renew_names();
        }
    }

    fn pull(&mut self, from: [f32; 2], area: [f32; 4], p: &Pointer) -> Vec<Id> {
        let mut by = [p.at[0] - from[0], p.at[1] - from[1]];
        if p.shift {
            // Along the axis on which it went farther.
            let across = by[0].abs() >= by[1].abs();
            by[usize::from(across)] = 0.0;
        }
        self.renew();
        let mut ids = self.chosen.clone();
        let [x, y, w, h] = area;
        let more = self.snapped([x + by[0], y + by[1], w, h], [true; 4], &ids, p);
        for (by, more) in by.iter_mut().zip(more) {
            if *by != 0.0 || !p.shift {
                *by += more;
            }
        }
        if p.alt {
            // The original stays, and its copy moves.
            let new = self.double(&ids, by);
            settle(&mut self.canvas, &new);
            return new;
        }
        ids = with_framed(&self.canvas, &ids);
        self.shift_by(&ids, by);
        Vec::new()
    }

    /// Moves elements, and what holds on to them.
    pub(super) fn shift_by(&mut self, ids: &[Id], by: [f32; 2]) {
        self.canvas.change(ids, |element| {
            element.area[0] += by[0];
            element.area[1] += by[1];
            // An arrow that is moved without what it holds on to lets go.
            if let Form::Line(line) = &mut element.form {
                for end in &mut line.ends {
                    if end.as_ref().is_some_and(|end| !ids.contains(&end.to)) {
                        *end = None;
                    }
                }
            }
        });
        settle(&mut self.canvas, ids);
    }

    fn stretch(&mut self, side: [i8; 2], old: Around, p: &Pointer, fonts: &Fonts) {
        self.renew();
        let ids = self.chosen.clone();
        let one = ids.len() == 1;
        let kind = self.picked().first().map(|e| e.form.clone());
        let corner = side[0] != 0 && side[1] != 0;
        // Pictures and texts keep their shape at a corner, others with Shift.
        let kept = one && matches!(kind, Some(Form::Image(_) | Form::Text(_)));
        let even = corner && (p.shift != (kept || !one));
        let mut at = p.at;
        if old.angle == 0.0 && !even {
            let sides = [side[0] < 0, side[1] < 0, side[0] > 0, side[1] > 0];
            let now = dragged(old, side, at, even, p.alt);
            let by = self.snapped(now, sides, &ids, p);
            at = [at[0] + by[0], at[1] + by[1]];
        }
        let area = dragged(old, side, at, even, p.alt);
        if !one {
            resize(&mut self.canvas, &ids, old.area, area);
        } else if let Some(Form::Text(_)) = kind {
            let share = area[3] / old.area[3].max(1.0);
            self.canvas.change(&ids, |element| {
                element.area = area;
                if let Form::Text(words) = &mut element.form {
                    if corner {
                        words.size = (words.size * share).clamp(4.0, 1_000.0);
                    } else {
                        words.wraps = true;
                    }
                }
            });
        } else {
            self.canvas
                .change(&ids, |element| *element = fitted(element, area));
        }
        make_room(&mut self.canvas, &ids, fonts);
        settle(&mut self.canvas, &ids);
    }

    /// Moves a part of an elbow line. Each move begins from the way before the gesture, in which the part
    /// has this number.
    fn pull_part(&mut self, id: &Id, part: usize, to: [f32; 2]) {
        self.renew();
        move_part(&mut self.canvas, id, part, to);
    }

    fn pull_point(&mut self, id: &Id, index: usize, p: &Pointer) {
        let Some(element) = self.canvas.get(id) else {
            return;
        };
        let points = plain(element);
        let last = points.len().saturating_sub(1);
        // The way of an elbow line gets more or fewer points while its end moves.
        let elbow = self.is_elbow(id);
        let index = if elbow && index > 0 { last } else { index };
        let arrow = matches!(&element.form, Form::Line(line) if line.heads != [Head::None; 2]);
        let end = match index {
            0 => Some((0, 1)),
            i if i == last => Some((1, last.saturating_sub(1))),
            _ => None,
        };
        let held = end
            .filter(|_| arrow)
            .and_then(|_| attach(&self.canvas, p.at, p.reach, std::slice::from_ref(id)));
        self.aim = held.as_ref().map(|held| held.to.clone());
        let beside = points.get(if index == 0 { 1 } else { index - 1 }).copied();
        let to = match beside {
            Some(beside) if p.shift && held.is_none() => straight(beside, p.at),
            _ if held.is_some() => p.at,
            _ => self.point_snapped(p.at, std::slice::from_ref(id), p),
        };
        self.canvas.change(std::slice::from_ref(id), |element| {
            let mut points = plain(element);
            if let Some(point) = points.get_mut(index) {
                *point = to;
            }
            lay(element, &points);
            if let (Form::Line(line), Some((end, _))) = (&mut element.form, end) {
                line.ends[end].clone_from(&held);
            }
        });
        settle(&mut self.canvas, std::slice::from_ref(id));
    }

    fn erase(&mut self, p: &Pointer) {
        let Some(Doing::Erase { mut gone, last }) = self.doing.take() else {
            return;
        };
        // A quick hand must not jump over anything.
        let way = apart(last, p.at);
        let steps = (way / p.reach.max(0.1)).ceil().clamp(1.0, 64.0) as usize;
        let mut hits = Vec::new();
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let at = [0, 1].map(|i| last[i] + (p.at[i] - last[i]) * t);
            let there = self.canvas.elements().filter(|e| !e.locked);
            let there = there.filter(|e| !gone.contains(&e.id) && hit(e, at, p.reach / 2.0));
            hits.extend(there.cloned());
        }
        for element in hits {
            for id in self.together(&element) {
                if !gone.contains(&id) {
                    gone.push(id);
                }
            }
        }
        self.doing = Some(Doing::Erase { gone, last: p.at });
    }

    /// Ends a gesture.
    pub(super) fn release(&mut self, p: Pointer) {
        self.guides.clear();
        self.aim = None;
        let Some(doing) = self.doing.take() else {
            return;
        };
        match doing {
            Doing::Move {
                moved: false, only, ..
            } => {
                if let Some(only) = only {
                    self.chosen = only;
                }
                self.before = None;
            }
            Doing::Move { copies, .. } => {
                if !copies.is_empty() {
                    self.chosen = copies;
                }
                self.keep();
                self.let_in();
            }
            Doing::Shape { id, .. } => {
                let ids = [id.clone()];
                let still = STILL / self.look_at().scale;
                self.canvas.change(&ids, |element| {
                    let [x, y, w, h] = element.area;
                    if w < still && h < still {
                        let [w, h] = match element.form {
                            Form::Frame(_) => FRAMED,
                            _ => USUAL,
                        };
                        element.area = [x - w / 2.0, y - h / 2.0, w, h];
                    }
                });
                self.finish(Some(id));
            }
            Doing::Line { id, moved, from } => {
                let two = self.canvas.get(&id).map_or(0, |e| e.points().len()) == 2;
                let dragged = (two || self.is_elbow(&id)) && moved;
                if dragged {
                    self.doing = Some(Doing::Line { id, moved, from });
                    self.end_line(false);
                    return;
                }
                // A press without a drag: the line goes on to the next press.
                self.shape_line(&id, |points| {
                    if let Some(last) = points.last().copied()
                        && points.len() < POINTS
                    {
                        points.push(last);
                    }
                });
                // The first press set both points of the new line to the same place.
                self.shape_line(&id, |points| {
                    if points.len() == 3 && points[0] == points[1] {
                        points.remove(1);
                    }
                });
                self.doing = Some(Doing::Line {
                    id,
                    moved: true,
                    from: p.at,
                });
            }
            Doing::Pen { .. } => self.finish(None),
            Doing::Erase { gone, .. } => {
                self.canvas.remove(&gone);
                self.finish(None);
            }
            Doing::Point { id, index } => {
                if !self.is_elbow(&id) {
                    self.drop_point(&id, index, p.reach);
                    loop_out(&mut self.canvas, &id);
                }
                self.keep();
            }
            Doing::Laser => {
                self.trail.clear();
                self.before = None;
            }
            Doing::Pan(_) | Doing::Band { .. } => self.before = None,
            _ => self.keep(),
        }
    }

    /// A point that was dragged onto the one beside it goes away.
    fn drop_point(&mut self, id: &Id, index: usize, reach: f32) {
        let near = reach / 2.0;
        self.shape_line(id, |points| {
            let Some(at) = points.get(index).copied() else {
                return;
            };
            let beside = [index.checked_sub(1), Some(index + 1)];
            let mut beside = beside.into_iter().flatten().filter_map(|i| points.get(i));
            if points.len() > 2 && beside.any(|other| apart(*other, at) < near) {
                points.remove(index);
            }
        });
    }

    /// Makes what the gesture did one step.
    fn keep(&mut self) {
        if let Some(before) = self.before.take() {
            self.commit(before);
        }
    }

    /// Ends drawing: the new element is chosen, and the arrow to choose comes back.
    fn finish(&mut self, id: Option<Id>) {
        self.keep();
        self.guides.clear();
        self.aim = None;
        if self.keeps || self.tool.stays() {
            return;
        }
        self.tool = CanvasTool::Select;
        self.chosen = id.into_iter().collect();
    }

    /// Takes back the gesture that goes on. Gives whether there was one.
    pub(super) fn cancel(&mut self) -> bool {
        self.guides.clear();
        self.trail.clear();
        self.aim = None;
        self.landing = None;
        let before = self.before.take();
        let Some(doing) = self.doing.take() else {
            return false;
        };
        if let Some(before) = before
            && !matches!(doing, Doing::Pan(_) | Doing::Band { .. } | Doing::Laser)
        {
            self.canvas = before;
        }
        true
    }

    /// The pointer moves without a button: a line that is set down point by point follows it.
    pub(super) fn hover(&mut self, p: Pointer) -> bool {
        let Some(Doing::Line { id, .. }) = self.doing.clone() else {
            return false;
        };
        self.pull_line(&id, &p);
        true
    }
}

/// The points of a line in the drawing as they are turned.
fn plain(element: &Element) -> Vec<[f32; 2]> {
    let around = middle(element.area);
    let points = element.points().into_iter();
    points.map(|p| turned(p, around, element.angle)).collect()
}

/// Gives a line these points, which are not turned any further.
fn lay(element: &mut Element, points: &[[f32; 2]]) {
    element.angle = 0.0;
    element.set_points(points);
}

fn angle(around: [f32; 2], at: [f32; 2]) -> f32 {
    ((at[1] - around[1]).atan2(at[0] - around[0]) + FRAC_PI_2).rem_euclid(TAU)
}
