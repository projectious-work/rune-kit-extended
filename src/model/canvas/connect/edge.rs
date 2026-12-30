//! The edge of an element, and where an arrow meets it.

use super::super::element::{Attachment, Element, Form};
use super::super::geometry::{around, inside, middle, outline, turned};

/// The straight parts of a round corner.
const CORNER: usize = 6;
/// The largest radius of a round corner, in points.
const ROUND: f32 = 32.0;
/// The least length of an arrow between two elements that stand close to each other, in points.
const SHORT: f64 = 4.0;

/// The edge of an element in the drawing, with its round corners.
pub(super) fn edge_of(element: &Element) -> Vec<[f32; 2]> {
    let corners = outline(element).0;
    if !element.look.round || !matches!(element.form, Form::Rectangle | Form::Diamond) {
        return corners;
    }
    let radius = (element.area[2].min(element.area[3]) / 4.0).min(ROUND);
    let len = corners.len();
    let mut out = Vec::with_capacity(len * (CORNER + 1));
    for at in 0..len {
        let (before, corner, after) = (
            corners[(at + len - 1) % len],
            corners[at],
            corners[(at + 1) % len],
        );
        let toward = |to: [f32; 2]| {
            let [dx, dy] = [to[0] - corner[0], to[1] - corner[1]];
            let share = radius / dx.hypot(dy).max(f32::MIN_POSITIVE);
            [corner[0] + dx * share, corner[1] + dy * share]
        };
        if radius <= 0.0 {
            out.push(corner);
            continue;
        }
        let (from, to) = (toward(before), toward(after));
        for step in 0..=CORNER {
            let t = step as f32 / CORNER as f32;
            let s = 1.0 - t;
            out.push([0, 1].map(|i| s * s * from[i] + 2.0 * s * t * corner[i] + t * t * to[i]));
        }
    }
    out
}

/// A point of the drawing as shares of the box of an element before it is turned.
pub(super) fn share_of(element: &Element, point: [f32; 2]) -> [f32; 2] {
    let [x, y, w, h] = element.area;
    let [px, py] = turned(point, middle(element.area), -element.angle);
    let share = |at: f32, size: f32| if size > 0.0 { at / size } else { 0.5 };
    [share(px - x, w), share(py - y, h)]
}

/// The point of the drawing at these shares of the box of an element.
pub(super) fn place_of(element: &Element, at: [f32; 2]) -> [f32; 2] {
    let [x, y, w, h] = element.area;
    let place = [x + at[0] * w, y + at[1] * h];
    turned(place, middle(element.area), element.angle)
}

/// The parts of a closed line.
pub(super) fn parts(edge: &[[f32; 2]]) -> impl Iterator<Item = ([f32; 2], [f32; 2])> + '_ {
    let next = edge.iter().cycle().skip(1);
    edge.iter().copied().zip(next.copied())
}

/// The nearest point of a closed line, and how far away it is.
pub(super) fn nearest(p: [f32; 2], edge: &[[f32; 2]]) -> ([f32; 2], f32) {
    let mut best = (p, f32::INFINITY);
    for (a, b) in parts(edge) {
        let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
        let long = dx * dx + dy * dy;
        let t = if long > 0.0 {
            (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let on = [a[0] + t * dx, a[1] + t * dy];
        let away = (p[0] - on[0]).hypot(p[1] - on[1]);
        if away < best.1 {
            best = (on, away);
        }
    }
    best
}

/// What an end of an arrow holds on to.
#[derive(Clone, Debug)]
pub(super) struct Held {
    /// The edge in the drawing.
    pub(super) edge: Vec<[f32; 2]>,
    /// The box around the edge.
    pub(super) bounds: [f32; 4],
    /// The point that the arrow aims at, in the drawing.
    pub(super) aim: [f32; 2],
    /// The room between the middle of the edge's line and the end of the arrow.
    pub(super) gap: f32,
    /// Whether the arrow aims at the middle, so that each side is as good as the others.
    pub(super) central: bool,
}

impl Held {
    pub(super) fn new(element: &Element, end: &Attachment) -> Held {
        let edge = edge_of(element);
        let line = match element.form {
            Form::Text(_) | Form::Image(_) | Form::Object(_) => 0.0,
            _ => element.look.width / 2.0,
        };
        Held {
            bounds: around(&edge),
            edge,
            aim: place_of(element, end.at),
            gap: (end.gap + line).max(0.0),
            central: end.at.iter().all(|v| (v - 0.5).abs() <= 0.2),
        }
    }

    /// Which axis the side that the aim is nearest to lies across, compared with the size of the element.
    fn side(&self) -> usize {
        let [level, upright] = [0, 1].map(|axis| {
            let size = self.bounds[axis + 2].max(f32::MIN_POSITIVE);
            let share = (self.aim[axis] - self.bounds[axis]) / size;
            share.min(1.0 - share)
        });
        usize::from(upright < level)
    }

    /// Aims beside the point, if that is still in the element. The aim of an elbow arrow stays at its side.
    pub(super) fn shift(&mut self, mut by: [f32; 2], elbow: bool) {
        if elbow && !self.central {
            by[self.side()] = 0.0;
        }
        let to = [self.aim[0] + by[0], self.aim[1] + by[1]];
        if by != [0.0; 2] && (inside(to, &self.edge) || nearest(to, &self.edge).1 < 1.0) {
            self.aim = to;
        }
    }

    /// Where an arrow that comes from `from` ends.
    pub(super) fn stop(&self, from: [f32; 2], gap: f32) -> [f32; 2] {
        // Who comes from right beside the edge goes up to it.
        let close = nearest(from, &self.edge).1 <= gap;
        let gap = if close { 0.0 } else { gap };
        match meets(from, self.aim, &self.edge, f64::from(gap)) {
            Some(t) => {
                [0, 1].map(|i| (f64::from(from[i]) * (1.0 - t) + f64::from(self.aim[i]) * t) as f32)
            }
            None => self.aim,
        }
    }
}

/// The two ends of a straight arrow between two elements, each on the way to the aim of the other one.
pub(super) fn between(a: &Held, b: &Held) -> [[f32; 2]; 2] {
    let way = [b.aim[0] - a.aim[0], b.aim[1] - a.aim[1]].map(f64::from);
    let long = way[0].hypot(way[1]);
    let ends = |share: f32| [a.stop(b.aim, a.gap * share), b.stop(a.aim, b.gap * share)];
    let length = |[from, to]: [[f32; 2]; 2]| {
        let part = |i: usize| f64::from(to[i] - from[i]) * way[i];
        (part(0) + part(1)) / long.max(f64::MIN_POSITIVE)
    };
    // Elements close to each other leave no room for the gaps, and those that cover each other no
    // way between their edges.
    [1.0, 0.5, 0.0]
        .into_iter()
        .map(ends)
        .find(|ends| length(*ends) >= SHORT)
        .unwrap_or([a.aim, b.aim])
}

/// How far on the way from `from` to `to`, from 0 to 1, a point comes as near as `gap` to the edge.
fn meets(from: [f32; 2], to: [f32; 2], edge: &[[f32; 2]], gap: f64) -> Option<f64> {
    let [fx, fy] = from.map(f64::from);
    let [dx, dy] = [f64::from(to[0]) - fx, f64::from(to[1]) - fy];
    let long = dx * dx + dy * dy;
    if long <= 0.0 {
        return None;
    }
    let mut best: Option<f64> = None;
    let mut offer = |t: f64| {
        if (0.0..=1.0).contains(&t) && best.is_none_or(|best| t < best) {
            best = Some(t);
        }
    };
    for (a, b) in parts(edge) {
        let [ax, ay] = a.map(f64::from);
        let [ex, ey] = [f64::from(b[0]) - ax, f64::from(b[1]) - ay];
        let side = ex.hypot(ey);
        if gap > 0.0 {
            // The circle around the corner.
            let [cx, cy] = [fx - ax, fy - ay];
            let half = cx * dx + cy * dy;
            let root = half * half - long * (cx * cx + cy * cy - gap * gap);
            if root >= 0.0 {
                offer((-half - root.sqrt()) / long);
            }
        }
        let cross = dx * ey - dy * ex;
        if side <= 0.0 || cross == 0.0 {
            continue;
        }
        // The lines on both sides of the edge.
        for sign in if gap > 0.0 { &[-1.0, 1.0][..] } else { &[0.0] } {
            let [ox, oy] = [
                ax - ey / side * gap * sign - fx,
                ay + ex / side * gap * sign - fy,
            ];
            let along = (ox * dy - oy * dx) / cross;
            if (0.0..=1.0).contains(&along) {
                offer((ox * ey - oy * ex) / cross);
            }
        }
    }
    best
}
