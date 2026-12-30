//! Where elements are: their outlines, boxes, and what a pointer hits.

use std::f32::consts::TAU;

use super::element::{Course, Element, Form};

/// The straight parts of an ellipse.
const ELLIPSE: usize = 64;
/// The straight parts of one curve between two points.
const CURVE: usize = 12;

/// The box around points: left, top, width and height.
pub fn around(points: &[[f32; 2]]) -> [f32; 4] {
    let first = points.first().copied().unwrap_or_default();
    let (mut low, mut high) = (first, first);
    for [x, y] in points {
        low = [low[0].min(*x), low[1].min(*y)];
        high = [high[0].max(*x), high[1].max(*y)];
    }
    [low[0], low[1], high[0] - low[0], high[1] - low[1]]
}

/// A point turned around another one, in radians, with the clock.
pub fn turned(point: [f32; 2], around: [f32; 2], angle: f32) -> [f32; 2] {
    if angle == 0.0 {
        return point;
    }
    let (sin, cos) = angle.sin_cos();
    let [dx, dy] = [point[0] - around[0], point[1] - around[1]];
    [
        around[0] + dx * cos - dy * sin,
        around[1] + dx * sin + dy * cos,
    ]
}

pub(super) fn middle([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    [x + w / 2.0, y + h / 2.0]
}

/// The way of a line through points: straight, or a smooth curve that touches each of them.
pub(super) fn course(points: &[[f32; 2]], course: Course) -> Vec<[f32; 2]> {
    if course != Course::Curved || points.len() < 3 {
        return points.to_vec();
    }
    let at = |i: usize| points[i.min(points.len() - 1)];
    let mut out = vec![points[0]];
    for i in 0..points.len() - 1 {
        let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
        for step in 1..=CURVE {
            let t = step as f32 / CURVE as f32;
            let (t2, t3) = (t * t, t * t * t);
            // Catmull and Rom's curve.
            out.push([0, 1].map(|i| {
                0.5 * (2.0 * b[i]
                    + (c[i] - a[i]) * t
                    + (2.0 * a[i] - 5.0 * b[i] + 4.0 * c[i] - d[i]) * t2
                    + (3.0 * b[i] - a[i] - 3.0 * c[i] + d[i]) * t3)
            }));
        }
    }
    out
}

/// The way of a line from its first to its last point, from the left top corner of its box.
pub fn way(line: &super::Connector) -> Vec<[f32; 2]> {
    course(&line.points, line.course)
}

/// Whether a line ends where it starts, so that it has an area.
pub(super) fn closed(points: &[[f32; 2]]) -> bool {
    points.len() > 3 && points.first() == points.last()
}

/// The edge of an element in the drawing, turned, as a line of straight parts, and whether it is closed.
/// Corners count as sharp.
pub fn outline(element: &Element) -> (Vec<[f32; 2]>, bool) {
    let [x, y, w, h] = element.area;
    let (points, closed) = match &element.form {
        Form::Diamond => (
            vec![
                [x + w / 2.0, y],
                [x + w, y + h / 2.0],
                [x + w / 2.0, y + h],
                [x, y + h / 2.0],
            ],
            true,
        ),
        Form::Ellipse => {
            let [mx, my] = middle(element.area);
            let part = |i: usize| {
                let (sin, cos) = (i as f32 / ELLIPSE as f32 * TAU).sin_cos();
                [mx + cos * w / 2.0, my + sin * h / 2.0]
            };
            ((0..ELLIPSE).map(part).collect(), true)
        }
        Form::Line(line) => {
            let points = element.points();
            (course(&points, line.course), closed(&points))
        }
        Form::Pen(_) => (element.points(), false),
        Form::Shape(shape) => {
            let (points, closed) = shape.edge([w, h]);
            let points = points.into_iter().map(|[px, py]| [x + px, y + py]);
            (points.collect(), closed)
        }
        _ => (vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]], true),
    };
    let around = middle(element.area);
    let turn = |p: [f32; 2]| turned(p, around, element.angle);
    (points.into_iter().map(turn).collect(), closed)
}

fn open_shape(element: &Element) -> bool {
    matches!(&element.form, Form::Shape(shape) if !shape.is_closed())
}

/// The box around an element as it is turned.
pub fn bounds(element: &Element) -> [f32; 4] {
    if open_shape(element) {
        // Its text stands beside its line.
        let mut whole = element.clone();
        whole.form = Form::Rectangle;
        return around(&outline(&whole).0);
    }
    around(&outline(element).0)
}

fn distance(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

/// Whether a point is inside a closed line.
pub fn inside([x, y]: [f32; 2], corners: &[[f32; 2]]) -> bool {
    let mut within = false;
    let mut before = corners.last().copied().unwrap_or_default();
    for &corner in corners {
        if (corner[1] > y) != (before[1] > y)
            && x < (before[0] - corner[0]) * (y - corner[1]) / (before[1] - corner[1]) + corner[0]
        {
            within = !within;
        }
        before = corner;
    }
    within
}

/// Whether a pointer at `at` hits the element, `reach` around it still counting. A shape that is not
/// filled and has no label is hit on its edge only, so that what lies inside it can be reached.
pub fn hit(element: &Element, at: [f32; 2], reach: f32) -> bool {
    let [x, y, w, h] = bounds(element);
    let reach = reach + element.look.width / 2.0;
    if at[0] < x - reach || at[0] > x + w + reach || at[1] < y - reach || at[1] > y + h + reach {
        return false;
    }
    if open_shape(element) && element.label.is_some() {
        let own = turned(at, middle(element.area), -element.angle);
        let [x, y, w, h] = element.area;
        if (x..=x + w).contains(&own[0]) && (y..=y + h).contains(&own[1]) {
            return true;
        }
    }
    let (points, is_closed) = outline(element);
    let solid = match &element.form {
        Form::Text(_) | Form::Image(_) | Form::Object(_) => true,
        Form::Frame(_) => false,
        _ => is_closed && (element.look.fill.is_some() || element.label.is_some()),
    };
    if solid && inside(at, &points) {
        return true;
    }
    let ends = points.last().copied().zip(points.first().copied());
    let closing = ends.filter(|_| is_closed);
    let mut parts = points.windows(2).map(|p| (p[0], p[1])).chain(closing);
    match points.as_slice() {
        [only] => distance(at, *only, *only) <= reach,
        _ => parts.any(|(a, b)| distance(at, a, b) <= reach),
    }
}

/// The element in another box, before it is turned. Lines and pen lines scale their points; letters
/// keep their size, which the caller changes where it wants to.
#[must_use]
pub fn fitted(element: &Element, to: [f32; 4]) -> Element {
    let [_, _, w, h] = element.area;
    let mut out = element.clone();
    let share = [
        if w > 0.0 { to[2] / w } else { 1.0 },
        if h > 0.0 { to[3] / h } else { 1.0 },
    ];
    let scale = |points: &mut Vec<[f32; 2]>| {
        for p in points {
            *p = [p[0] * share[0], p[1] * share[1]];
        }
    };
    match &mut out.form {
        Form::Line(line) => scale(&mut line.points),
        Form::Pen(line) => scale(&mut line.points),
        _ => {}
    }
    out.area = to;
    out
}

/// The element moved.
#[must_use]
pub fn moved(element: &Element, by: [f32; 2]) -> Element {
    let mut out = element.clone();
    out.area[0] += by[0];
    out.area[1] += by[1];
    out
}
