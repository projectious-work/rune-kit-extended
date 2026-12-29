//! What treemaps, sunbursts and Sankey diagrams need of Rune's drawing and input interfaces
//! (`hierarchy-charts`): filled areas and lines in colors of the tokens, and the input of the
//! element that holds them.

use rune::{Color, El, LineCap, Shape, Tx, canvas};

use super::input::{Fingers, wire};
use crate::model::plot::PlotInput;

/// One thing to draw, in points of the drawing.
pub(crate) enum Patch {
    /// A rectangle `[left, top, width, height]`.
    Rect([f32; 4], Color),
    /// The band between a line and another one `0` below or beside it: two lines of the same
    /// number of points, drawn as triangles, which may bend as no single polygon may.
    Band(Vec<[f32; 2]>, Vec<[f32; 2]>, Color),
    /// A line through points, of a width.
    Line(Vec<[f32; 2]>, f32, Color),
}

fn band(shape: Shape, a: &[[f32; 2]], b: &[[f32; 2]], color: Color) -> Shape {
    let mut corners = Vec::with_capacity(a.len().saturating_sub(1) * 6);
    for (a, b) in a.windows(2).zip(b.windows(2)) {
        corners.extend([a[0], a[1], b[1], a[0], b[1], b[0]]);
    }
    shape.triangles(corners, [color])
}

/// The drawing of `patches` in their order, over the whole of its parent.
pub(crate) fn patches(key: String, patches: &[Patch]) -> El {
    let shape = patches.iter().fold(
        Shape::with_capacity(patches.len()),
        |shape, patch| match patch {
            Patch::Rect(rect, color) => shape.rect(*rect, *color),
            Patch::Band(a, b, color) => band(shape, a, b, *color),
            Patch::Line(points, width, color) => match points.as_slice() {
                [from, to] => shape.segment(*from, *to, *width, LineCap::Butt, *color),
                _ => shape.stroke(points.clone(), *width, *color),
            },
        },
    );
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// Makes `element` pass its size, pointer and drags to `handler`. The wheel stays with the
/// page around it.
pub(crate) fn pointed<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    // No element has this key, so the wheel scrolls the page.
    wire(
        element,
        handler,
        Some("hierarchy-charts/no-wheel".to_owned()),
        // Nothing zooms here; a finger that moves scrolls the page.
        Fingers {
            zoom: false,
            both_ways: false,
            hold: true,
            page: true,
        },
    )
}
