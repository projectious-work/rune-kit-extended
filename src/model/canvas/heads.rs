//! What stands at the ends of lines: arrows, bars, circles, diamonds and the signs of tables.

use std::f32::consts::TAU;

use super::element::Head;
use super::rough::path::{before_end, length};

/// Half of the width of a head, as a share of its length.
const HALF: f32 = 0.42;
/// The straight parts of a circle.
const ROUND: usize = 20;

/// A part of a head.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    /// A line.
    Line(Vec<[f32; 2]>),
    /// A filled area with its edge.
    Area(Vec<[f32; 2]>),
}

/// A head at the end of a line.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Drawn {
    /// How long before its end the line stops, so that it does not show within the head.
    pub(super) cut: f32,
    pub(super) parts: Vec<Part>,
}

/// The length of a head on a line of this width, in points.
fn long(width: f32) -> f32 {
    8.0 + 5.0 * width
}

/// The head at the last point of a way, at most `room` long.
pub(super) fn head(head: Head, way: &[[f32; 2]], width: f32, room: f32) -> Drawn {
    let (Some(tip), long) = (way.last().copied(), long(width).min(room)) else {
        return Drawn::default();
    };
    if long <= 0.0 {
        return Drawn::default();
    }
    let [ux, uy] = direction(way, long);
    // A point so far before the tip and so far beside the line.
    let at = |back: f32, side: f32| {
        [
            tip[0] - ux * back - uy * side,
            tip[1] - uy * back + ux * side,
        ]
    };
    let half = long * HALF;
    let across = |back: f32| Part::Line(vec![at(back, -half), at(back, half)]);
    let foot = || Part::Line(vec![at(0.0, -half), at(long, 0.0), at(0.0, half)]);
    let ends = |points: Vec<[f32; 2]>| {
        let mut closed = points;
        closed.push(closed[0]);
        Part::Line(closed)
    };
    let triangle = || vec![tip, at(long, half), at(long, -half)];
    let diamond = || {
        let middle = long / 2.0;
        vec![
            tip,
            at(middle, half * 0.8),
            at(long, 0.0),
            at(middle, -half * 0.8),
        ]
    };
    let radius = long * 0.3;
    let circle = || -> Vec<[f32; 2]> {
        let part = |i: usize| {
            let (sin, cos) = (i as f32 / ROUND as f32 * TAU).sin_cos();
            at(radius * (1.0 - cos), radius * sin)
        };
        (0..ROUND).map(part).collect()
    };
    let (cut, parts) = match head {
        Head::None => (0.0, Vec::new()),
        Head::Arrow => {
            let open = vec![at(long, -half), tip, at(long, half)];
            (0.0, vec![Part::Line(open)])
        }
        Head::Triangle => (long, vec![Part::Area(triangle())]),
        Head::TriangleEdge => (long, vec![ends(triangle())]),
        Head::Bar => (0.0, vec![across(0.0)]),
        Head::Dot => (2.0 * radius, vec![Part::Area(circle())]),
        Head::Circle => (2.0 * radius, vec![ends(circle())]),
        Head::Diamond => (long, vec![Part::Area(diamond())]),
        Head::DiamondEdge => (long, vec![ends(diamond())]),
        Head::One => (0.0, vec![across(long * 0.5)]),
        Head::Many => (0.0, vec![foot()]),
        Head::OneOrMany => (0.0, vec![foot(), across(long * 1.25)]),
    };
    Drawn { cut, parts }
}

/// Where a line goes at its end: along its last part, or along the whole head where that part is short,
/// as in curves.
fn direction(way: &[[f32; 2]], long: f32) -> [f32; 2] {
    let toward = |far: f32| {
        let (tip, from) = (before_end(way, 0.0), before_end(way, far));
        let [dx, dy] = [tip[0] - from[0], tip[1] - from[1]];
        let far = dx.hypot(dy);
        (far > 0.0).then(|| [dx / far, dy / far])
    };
    let last = way
        .len()
        .checked_sub(2)
        .map_or(0.0, |at| length(&way[at..]));
    let far = if last >= long / 2.0 { last } else { long };
    toward(far).or_else(|| toward(last)).unwrap_or([1.0, 0.0])
}
