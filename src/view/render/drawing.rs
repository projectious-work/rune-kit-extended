//! What the drawings of `model.drawing` need of Rune's drawing interface: lines with patterns and
//! ends, shapes with holes, and round corners, in colors that the view has chosen.

use rune::{Color, El, FillRule, LineCap, LineJoin, Path, Shape, StrokeStyle, canvas};

use crate::model::drawing::{Dash, Tip};

/// How long an arrow head is, from its line: a part of its own and this many times the width.
const HEAD: [f32; 2] = [3.0, 4.0];
/// How wide it is, and how far its back is notched, as shares of its length.
const HEAD_WIDE: f32 = 0.75;
const HEAD_NOTCH: f32 = 0.325;
/// How far an arrow ends before the point that it leads to.
const HEAD_APART: f32 = 1.0;
/// The radius of a dot and of a ring, and half the length of a bar, each and how it grows.
const DOT: [f32; 2] = [1.5, 1.0];
const RING: [f32; 2] = [2.5, 1.0];
const BAR: [f32; 2] = [3.0, 1.5];

/// A color and a width with what goes with them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pen {
    pub(crate) color: Color,
    pub(crate) width: f32,
    pub(crate) dash: Dash,
}

/// One thing to draw, in points of the drawing.
#[derive(Clone, Debug)]
pub(crate) enum Drawn {
    /// A line with its two ends; `ground` fills a ring.
    Line(Vec<[f32; 2]>, Pen, [Tip; 2], Color),
    /// The outline of a closed line.
    Closed(Vec<[f32; 2]>, Pen),
    /// The area within closed lines, with holes.
    Filled(Vec<Vec<[f32; 2]>>, Color),
    /// A rectangle with corners of a radius.
    Round([f32; 4], f32, Color),
}

fn stroke(shape: Shape, points: Vec<[f32; 2]>, closed: bool, pen: Pen) -> Shape {
    let width = pen.width;
    let style = StrokeStyle::new().with_join(LineJoin::Round);
    let style = match pen.dash {
        Dash::Solid => return shape.stroke_with(points, closed, width, LineCap::Round, pen.color),
        Dash::Dashed => style
            .with_cap(LineCap::Butt)
            .with_dash_array([4.0 * width, 2.5 * width]),
        // A dash of almost no length with round ends is a dot.
        Dash::Dotted => style
            .with_cap(LineCap::Round)
            .with_dash_array([0.25 * width, 2.75 * width]),
    };
    shape.stroke_styled(points, closed, width, style, pen.color)
}

/// The line without its last `by` points of length, and the point where it is cut.
fn shortened(points: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let mut left = by;
    let mut out = points.to_vec();
    while left > 0.0 && out.len() > 1 {
        let (end, before) = (out[out.len() - 1], out[out.len() - 2]);
        let [dx, dy] = [end[0] - before[0], end[1] - before[1]];
        let long = dx.hypot(dy);
        out.pop();
        if long > left {
            let share = 1.0 - left / long;
            out.push([before[0] + dx * share, before[1] + dy * share]);
        }
        left -= long;
    }
    out
}

/// The direction from one point to another, of length one.
fn way(from: [f32; 2], to: [f32; 2]) -> Option<[f32; 2]> {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let long = dx.hypot(dy);
    (long > f32::EPSILON).then(|| [dx / long, dy / long])
}

/// Draws the end `tip` at the last of `points` and gives back the line that leads to it.
fn end(
    shape: &mut Shape,
    points: Vec<[f32; 2]>,
    tip: Tip,
    pen: Pen,
    scale: f32,
    ground: Color,
) -> Vec<[f32; 2]> {
    let Some(&last) = points.last() else {
        return points;
    };
    let sized = |[own, times]: [f32; 2]| own * scale + times * pen.width;
    let mut put = |draw: &dyn Fn(Shape) -> Shape| *shape = draw(std::mem::take(shape));
    let solid = Pen {
        dash: Dash::Solid,
        ..pen
    };
    let disc = |[x, y]: [f32; 2], r: f32| [x - r, y - r, 2.0 * r, 2.0 * r];
    match tip {
        Tip::Arrow => {
            let points = shortened(&points, HEAD_APART * scale);
            let long = sized(HEAD);
            let (Some(&tip), Some(&back)) = (points.last(), shortened(&points, long).last()) else {
                return points;
            };
            let Some([dx, dy]) = way(back, tip) else {
                return points;
            };
            let at = |along: f32, side: f32| {
                [
                    tip[0] - dx * along - dy * side,
                    tip[1] - dy * along + dx * side,
                ]
            };
            let (half, notch) = (long * HEAD_WIDE / 2.0, long * (1.0 - HEAD_NOTCH));
            // Its corners are a little round, as those of the lines are.
            let round = pen.width * 0.4;
            let head = vec![
                at(round, 0.0),
                at(long - round / 2.0, half - round / 2.0),
                at(notch, 0.0),
                at(long - round / 2.0, round / 2.0 - half),
            ];
            put(&|shape| {
                shape.fill(head.clone(), pen.color).stroke_with(
                    head.clone(),
                    true,
                    round,
                    LineCap::Round,
                    pen.color,
                )
            });
            shortened(&points, notch)
        }
        Tip::Dot => {
            let r = sized(DOT);
            put(&|shape| shape.rounded_rect(disc(last, r), r, pen.color));
            points
        }
        Tip::Bar => {
            let before = shortened(&points, 1.0).last().copied().unwrap_or(last);
            if let Some([dx, dy]) = way(before, last) {
                let r = sized(BAR);
                let side = |r: f32| [last[0] - dy * r, last[1] + dx * r];
                put(&|shape| stroke(shape, vec![side(r), side(-r)], false, solid));
            }
            points
        }
        Tip::Ring => {
            let r = sized(RING);
            let short = shortened(&points, 2.0 * r);
            let middle = shortened(&points, r).last().copied().unwrap_or(last);
            let ring = crate::model::drawing::arc(middle, [r - pen.width / 2.0; 2], 0.0, 360.0);
            put(&|shape| {
                let shape = shape.rounded_rect(disc(middle, r), r, ground);
                stroke(shape, ring.clone(), true, solid)
            });
            short
        }
        Tip::None => points,
    }
}

/// The drawing of `all` in their order, over the whole of its parent, at a scale that its places
/// and widths have already.
pub(crate) fn drawing(key: String, all: Vec<Drawn>, scale: f32) -> El {
    let mut shape = Shape::with_capacity(all.len() * 2);
    for one in all {
        shape = match one {
            Drawn::Line(points, pen, tips, ground) => {
                let mut ends = Shape::new();
                let mut points = end(&mut ends, points, tips[1], pen, scale, ground);
                points.reverse();
                let points = end(&mut ends, points, tips[0], pen, scale, ground);
                let mut points = points;
                points.reverse();
                let mut shape = shape;
                if points.len() > 1 {
                    shape = stroke(shape, points, false, pen);
                }
                shape.ops.extend(ends.ops);
                shape
            }
            Drawn::Closed(points, pen) => stroke(shape, points, true, pen),
            Drawn::Filled(rings, color) => {
                let path = rings.into_iter().fold(Path::new(), Path::polygon);
                shape.fill_path_with(&path, FillRule::EvenOdd, color)
            }
            Drawn::Round(rect, radius, color) => shape.rounded_rect(rect, radius, color),
        };
    }
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// The width and height of a piece of text in one line.
pub(crate) fn text_size(text: &str, style: rune::TextStyle) -> [f32; 2] {
    let (width, height) = rune::text::measure(text, &[], style, None);
    [width.ceil(), height]
}
