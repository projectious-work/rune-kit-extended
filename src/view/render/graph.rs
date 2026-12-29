//! What large networks, tree diagrams and system topologies need of Rune's drawing and input
//! interfaces: lines and dots in colors of the tokens, and the pointer over them.

use rune::{Color, El, LineCap, MagnifyEvent, PointerEvent, Shape, Tx, WheelEvent, canvas};
use rune_kit::zoom_pan::{magnify_zoom_factor, wheel_zoom_factor};

/// One thing to draw, in points of the drawing.
pub(crate) enum Mark {
    /// A straight line of a width.
    Line([[f32; 2]; 2], f32, Color),
    /// A line through points, of a width.
    Path(Vec<[f32; 2]>, f32, Color),
    /// A box `[left, top, width, height]` with corners of a radius.
    Filled([f32; 4], f32, Color),
    /// The outline of a box, of a width.
    Frame([f32; 4], f32, Color),
    /// The head of an arrow that ends at a point, coming from another one, of a length.
    Head([[f32; 2]; 2], f32, Color),
}

fn head(shape: Shape, [from, tip]: [[f32; 2]; 2], long: f32, color: Color) -> Shape {
    let (dx, dy) = (tip[0] - from[0], tip[1] - from[1]);
    let length = dx.hypot(dy);
    if length <= f32::EPSILON {
        return shape;
    }
    let (ux, uy) = (dx / length * long, dy / length * long);
    let back = [tip[0] - ux, tip[1] - uy];
    let wing = |side: f32| [back[0] - uy * side, back[1] + ux * side];
    shape.fill(vec![tip, wing(0.5), wing(-0.5)], color)
}

/// The drawing of `marks` in their order, over the whole of its parent.
pub(crate) fn marks(key: String, marks: Vec<Mark>) -> El {
    let shape = marks
        .into_iter()
        .fold(Shape::new(), |shape, mark| match mark {
            Mark::Line([from, to], width, color) => {
                shape.segment(from, to, width, LineCap::Butt, color)
            }
            Mark::Path(points, width, color) => shape.stroke(points, width, color),
            Mark::Filled(rect, radius, color) => shape.rounded_rect(rect, radius, color),
            Mark::Frame([x, y, w, h], width, color) => {
                let corners = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
                shape.stroke_with(corners, true, width, LineCap::Round, color)
            }
            Mark::Head(line, long, color) => head(shape, line, long, color),
        });
    canvas(shape)
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// Tells `handler` where the pointer is over `element`, and `None` when it leaves.
pub(crate) fn hovered<S: 'static>(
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

/// What the wheel, two fingers or a pinch mean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Roll {
    /// The content moves by this.
    Pan([f32; 2]),
    /// The scale grows by this factor about a point.
    Zoom(f32, [f32; 2]),
}

/// Tells `handler` what the wheel over `element` and a pinch mean: a wheel zooms, with Shift, Ctrl
/// or Command it pans, as two fingers on a touch screen do.
pub(crate) fn rolled<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, Roll, &mut Tx) + Clone + 'static,
) -> El {
    let pinch = handler.clone();
    element
        .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
            let held = e.mods.shift || e.mods.ctrl || e.mods.cmd || e.mods.alt;
            let roll = if e.touch || held {
                Roll::Pan([e.dx, e.dy])
            } else {
                Roll::Zoom(wheel_zoom_factor(-e.dy), [e.x, e.y])
            };
            handler(s, roll, tx);
            // Nothing around the drawing scrolls with it.
            true
        })
        .on_magnify(move |s: &mut S, e: MagnifyEvent, tx| {
            pinch(s, Roll::Zoom(magnify_zoom_factor(e.delta), [e.x, e.y]), tx);
            true
        })
}
