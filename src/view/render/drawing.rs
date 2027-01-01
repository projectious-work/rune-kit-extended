//! What the drawings of `model.drawing` need of Rune's drawing interface: lines with patterns and
//! ends, shapes with holes, and round corners, in colors that the view has chosen.

use rune::{Color, El, FillRule, LineCap, LineJoin, Path, Shape, StrokeStyle, canvas};

use super::dashes::{DASHES, count, dashed};
use crate::model::drawing::{Dash, Tip};
use crate::view::tokens::ArrowTip;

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

/// A line with more points than this is drawn dash by dash, which also suits a line that crosses itself often.
const FEW: usize = 8;
/// The most dashes of such lines in one drawing; the lines after that are drawn without them.
const ALL_DASHES: f32 = 12_000.0;

/// How often the edges of all areas of one drawing may cross each other, and how many pairs of edges are
/// looked at for that. An area beyond it is left unfilled and keeps its outline.
const CROSSINGS: usize = 10_000;
const PAIRS: usize = 4_000_000;

/// Takes the crossings of the edges of an area from what is left. Whether they still fit.
fn fits(rings: &[Vec<[f32; 2]>], crossings: &mut usize, pairs: &mut usize) -> bool {
    let edges = rings.iter().flat_map(|ring| {
        let next = ring.iter().cycle().skip(1);
        ring.iter().zip(next).map(|(&a, &b)| [a, b])
    });
    let mut edges: Vec<_> = edges.collect();
    let low = |edge: &[[f32; 2]; 2], axis: usize| edge[0][axis].min(edge[1][axis]);
    let high = |edge: &[[f32; 2]; 2], axis: usize| edge[0][axis].max(edge[1][axis]);
    edges.sort_by(|a, b| low(a, 0).total_cmp(&low(b, 0)));
    let side = |[a, b]: [[f32; 2]; 2], p: [f32; 2]| {
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    };
    for (at, one) in edges.iter().enumerate() {
        let end = high(one, 0);
        for other in edges[at + 1..].iter().take_while(|e| low(e, 0) <= end) {
            let Some(left) = pairs.checked_sub(1) else {
                return false;
            };
            *pairs = left;
            if low(other, 1) > high(one, 1) || high(other, 1) < low(one, 1) {
                continue;
            }
            let apart =
                |line: [[f32; 2]; 2], [p, q]: [[f32; 2]; 2]| side(line, p) * side(line, q) < 0.0;
            if apart(*one, *other) && apart(*other, *one) {
                let Some(left) = crossings.checked_sub(1) else {
                    return false;
                };
                *crossings = left;
            }
        }
    }
    true
}

/// `left` is how many dashes the drawing may still have.
fn stroke(
    shape: Shape,
    mut points: Vec<[f32; 2]>,
    closed: bool,
    pen: Pen,
    left: &mut f32,
) -> Shape {
    let width = pen.width;
    let (cap, dash, gap) = match pen.dash {
        Dash::Solid => return shape.stroke_with(points, closed, width, LineCap::Round, pen.color),
        Dash::Dashed => (LineCap::Butt, 4.0 * width, 2.5 * width),
        // A dash of almost no length with round ends is a dot.
        Dash::Dotted => (LineCap::Round, 0.25 * width, 2.75 * width),
    };
    if points.len() <= FEW {
        let style = StrokeStyle::new().with_join(LineJoin::Round);
        let style = style.with_cap(cap).with_dash_array([dash, gap]);
        return shape.stroke_styled(points, closed, width, style, pen.color);
    }
    if closed {
        points.extend(points.first().copied());
    }
    let dashes = count(&points, dash + gap);
    if dashes > DASHES.min(*left) {
        return shape.stroke_with(points, false, width, LineCap::Round, pen.color);
    }
    *left -= dashes;
    let parts = dashed(&points, dash, gap).into_iter();
    parts.fold(shape, |shape, part| {
        shape.stroke_with(part, false, width, cap, pen.color)
    })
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
            let head = ArrowTip::of(pen.width / scale);
            let [long, wide, notch] = [head.length, head.breadth, head.notch].map(|v| v * scale);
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
            let (half, notch) = (wide / 2.0, long - notch);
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
                put(&|shape| stroke(shape, vec![side(r), side(-r)], false, solid, &mut 0.0));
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
                stroke(shape, ring.clone(), true, solid, &mut 0.0)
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
    let mut left = ALL_DASHES;
    let (mut crossings, mut pairs) = (CROSSINGS, PAIRS);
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
                    shape = stroke(shape, points, false, pen, &mut left);
                }
                shape.ops.extend(ends.ops);
                shape
            }
            Drawn::Closed(points, pen) => stroke(shape, points, true, pen, &mut left),
            Drawn::Filled(rings, _) if !fits(&rings, &mut crossings, &mut pairs) => shape,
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

#[cfg(test)]
mod tests {
    use super::fits;

    #[test]
    fn sec006_the_crossings_of_an_area_are_counted() {
        let bow = [vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]]];
        let square = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let inner = square.iter().map(|p| p.map(|v| v / 2.0 + 2.0)).collect();
        let (mut crossings, mut pairs) = (1, 100);
        assert!(fits(&[square, inner], &mut crossings, &mut pairs));
        assert_eq!(crossings, 1);
        assert!(fits(&bow, &mut crossings, &mut pairs));
        assert_eq!(crossings, 0);
        assert!(!fits(&bow, &mut crossings, &mut pairs));
    }
}
