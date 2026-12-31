//! What presentations and the overview map of a canvas need of Rune's drawing and input interfaces: the
//! trail of a pointer, small shapes, and where the pointer is.

use rune::{Color, El, LineCap, PointerEvent, Shape, Tx, canvas};

/// One thing on an overview map, in points of the map.
pub(crate) enum Small {
    /// A filled box: left, top, width and height.
    Box([f32; 4], Color),
    /// A filled ellipse in such a box.
    Oval([f32; 4], Color),
    /// A line through points, of a width.
    Line(Vec<[f32; 2]>, f32, Color),
    /// The outline of a box, of a width.
    Frame([f32; 4], f32, Color),
}

/// The straight parts of a small ellipse.
const OVAL: usize = 16;

/// The drawing of these things in their order, over the whole of its parent.
pub(crate) fn miniature(key: String, things: Vec<Small>) -> El {
    let all = Shape::with_capacity(things.len());
    let shape = things.into_iter().fold(all, |shape, thing| match thing {
        Small::Box(at, color) => shape.rect(at, color),
        Small::Oval([x, y, w, h], color) => {
            let corner = |i: usize| {
                let (sin, cos) = (i as f32 / OVAL as f32 * std::f32::consts::TAU).sin_cos();
                [x + (1.0 + cos) * w / 2.0, y + (1.0 + sin) * h / 2.0]
            };
            shape.fill((0..OVAL).map(corner).collect::<Vec<_>>(), color)
        }
        Small::Line(points, width, color) => shape.stroke(points, width, color),
        Small::Frame([x, y, w, h], width, color) => {
            let corners = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            shape.stroke_with(corners, true, width, LineCap::Round, color)
        }
    });
    filling(key, shape)
}

/// The trail of a pointer from its oldest point, where it is thin, to a dot of `size` at its newest one.
pub(crate) fn trail(key: String, points: &[[f32; 2]], size: f32, color: Color) -> El {
    let mut shape = Shape::with_capacity(points.len() + 1);
    let count = points.len().max(2) - 1;
    for (at, part) in points.windows(2).enumerate() {
        let width = size * (at + 1) as f32 / count as f32 / 2.0;
        shape = shape.segment(part[0], part[1], width, LineCap::Round, color);
    }
    if let Some([x, y]) = points.last() {
        let half = size / 2.0;
        shape = shape.rounded_rect([x - half, y - half, size, size], half, color);
    }
    filling(key, shape)
}

fn filling(key: String, shape: Shape) -> El {
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// Tells `handler` where the pointer is over `element`, and `None` when it leaves.
pub(crate) fn pointed_at<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, Option<[f32; 2]>, &mut Tx) + Clone + 'static,
) -> El {
    let leave = handler.clone();
    element
        .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
            // With a button down the moves belong to the drag.
            if !p.pressing {
                handler(s, Some([p.x, p.y]), tx);
            }
        })
        .on_hover_change(move |s: &mut S, inside, tx| {
            if !inside {
                leave(s, None, tx);
            }
        })
}
