//! Lines with arrows between boxes (`task-network`, `diagram-view`), in points of the drawing.

use rune::{Color, El, LineCap, Shape, canvas};

/// How many straight parts make a rounded corner.
const CORNER_PARTS: usize = 6;
/// How much wider than its line the band is that keeps it apart from the lines below it.
const BAND: f32 = 4.0;

/// One line with an arrow at its end.
pub(crate) struct Arrow {
    /// Its corners; each part runs along an axis.
    pub(crate) points: Vec<[f32; 2]>,
    pub(crate) width: f32,
    pub(crate) color: Color,
    /// The length of the arrow head; none for 0.
    pub(crate) head: f32,
    /// How far from a corner the line starts to bend.
    pub(crate) bend: f32,
}

/// A point at a distance from `from` towards `to`.
fn towards(from: [f32; 2], to: [f32; 2], by: f32) -> [f32; 2] {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let long = dx.hypot(dy).max(f32::EPSILON);
    [from[0] + dx / long * by, from[1] + dy / long * by]
}

fn length(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The line with its corners rounded.
fn rounded(points: &[[f32; 2]], bend: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(points.len() * CORNER_PARTS);
    out.extend(points.first());
    for part in points.windows(3) {
        let (a, corner, b) = (part[0], part[1], part[2]);
        let bend = bend
            .min(length(a, corner) / 2.0)
            .min(length(corner, b) / 2.0);
        let (start, end) = (towards(corner, a, bend), towards(corner, b, bend));
        for step in 0..=CORNER_PARTS {
            let t = step as f32 / CORNER_PARTS as f32;
            let (p, q, r) = ((1.0 - t).powi(2), 2.0 * t * (1.0 - t), t * t);
            out.push([0, 1].map(|i| p * start[i] + q * corner[i] + r * end[i]));
        }
    }
    out.extend(points.last());
    out
}

/// The drawing of `arrows` over its parent, the later ones above the earlier ones. Each has a
/// narrow band of the color `ground` around it, so that crossing lines read as one above the other.
pub(crate) fn arrows(key: String, arrows: &[Arrow], ground: Color) -> El {
    let mut shape = Shape::with_capacity(3 * arrows.len());
    for arrow in arrows {
        let [.., before, end] = arrow.points.as_slice() else {
            continue;
        };
        let (before, end) = (*before, *end);
        let mut points = arrow.points.clone();
        if let Some(last) = points.last_mut() {
            // The line ends inside the head, whose tip would else be blunt.
            *last = towards(end, before, arrow.head / 2.0);
        }
        let line = rounded(&points, arrow.bend);
        shape = shape
            .stroke_with(
                line.clone(),
                false,
                arrow.width + BAND,
                LineCap::Butt,
                ground,
            )
            .stroke_with(line, false, arrow.width, LineCap::Butt, arrow.color);
        if arrow.head > 0.0 {
            let back = towards(end, before, arrow.head);
            let half = arrow.head / 2.0;
            let [dx, dy] = [end[0] - back[0], end[1] - back[1]].map(|d| d / arrow.head * half);
            let head = vec![
                end,
                [back[0] - dy, back[1] + dx],
                [back[0] + dy, back[1] - dx],
            ];
            shape = shape.triangles(head, [arrow.color]);
        }
    }
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}
