//! The head of an arrow as every drawing has it: slender, with a notched back.

use rune::{Color, Shape};

use crate::view::tokens::ArrowTip;

/// Where a line ends whose arrow points from `from` to `end`, so that it neither blunts the point
/// nor leaves a gap at the notch.
pub(crate) fn before_tip(from: [f32; 2], end: [f32; 2], tip: ArrowTip) -> [f32; 2] {
    let [dx, dy] = [end[0] - from[0], end[1] - from[1]];
    let long = dx.hypot(dy).max(f32::EPSILON);
    // A little into the head, whose edges are soft.
    let by = (tip.length - tip.notch - 0.5).clamp(0.0, long);
    [end[0] - dx / long * by, end[1] - dy / long * by]
}

/// The head itself, with its point at `end`.
pub(super) fn tipped(
    shape: Shape,
    [from, end]: [[f32; 2]; 2],
    tip: ArrowTip,
    color: Color,
) -> Shape {
    let [dx, dy] = [end[0] - from[0], end[1] - from[1]];
    let long = dx.hypot(dy);
    if long <= f32::EPSILON || tip.length <= 0.0 {
        return shape;
    }
    let (ux, uy) = (dx / long, dy / long);
    let at = |back: f32, side: f32| {
        [
            end[0] - ux * back - uy * side,
            end[1] - uy * back + ux * side,
        ]
    };
    let half = tip.breadth / 2.0;
    let notch = at(tip.length - tip.notch, 0.0);
    let corners = vec![
        end,
        at(tip.length, half),
        notch,
        end,
        notch,
        at(tip.length, -half),
    ];
    shape.triangles(corners, [color])
}
