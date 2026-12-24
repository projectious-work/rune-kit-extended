//! What planning views need of Rune's drawing and input interfaces: the drawing of a calendar
//! axis, the wheel beside it and clipping.

use rune::{Color, El, Tx, canvas, canvas_with, el};
use rune_kit::Kit;

use super::input::{wheel, wire};
use super::paint::{Paints, shape};
use crate::model::plot::{PaintRole, PlotInput, Primitive, StrokePattern};

/// An axis that fills its room with `primitives`, in points from its top-left corner. Assistive
/// technology does not see it: the rows say the same.
pub(crate) fn plan_picture(key: String, kit: &Kit, primitives: &[Primitive]) -> El {
    let drawing = canvas(shape(primitives, &Paints::of(kit)))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full();
    el().key(key)
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .clip_rounded(0.0)
        .a11y_hidden()
        .child(drawing)
}

/// A drawing over its parent in which the lines between tasks have `color` instead of their own:
/// the critical links of a network.
pub(crate) fn lines_in(key: String, kit: &Kit, primitives: &[Primitive], color: Color) -> El {
    canvas(shape(primitives, &Paints::of(kit).with_dependency(color)))
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// A dashed line of this width along the edges of the parent, in the paint role `pending`, which
/// marks without color alone that a task waits for an answer (`PLV-059`).
pub(crate) fn pending_outline(kit: &Kit, width: f32) -> El {
    let paints = Paints::of(kit);
    canvas_with(move |[w, h], _| {
        // Inside the border of the parent, which would hide it.
        let near = 1.5 * width;
        let (right, bottom) = (w - near, h - near);
        let outline = Primitive::Polyline {
            points: vec![
                [near, near],
                [right, near],
                [right, bottom],
                [near, bottom],
                [near, near],
            ],
            width,
            pattern: StrokePattern::Dashed,
            role: PaintRole::Pending,
        };
        shape(&[outline], &paints)
    })
    .absolute(0.0, 0.0)
    .w_full()
    .h_full()
    .a11y_hidden()
}

/// The axis, which passes its size and input on. With `within` the wheel reaches it only while the
/// focus is inside the element with that key or a modifier key is held.
pub(crate) fn plan_input<S: 'static>(
    axis: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    within: Option<String>,
) -> El {
    wire(axis, handler, within)
}

/// The element, whose wheel scrolls the axis beside it; `within` as for [`plan_input`].
pub(crate) fn scroll_beside<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    within: Option<String>,
) -> El {
    wheel(element, handler, within)
}

/// The element, which draws nothing of its children outside itself.
pub(crate) fn clip(element: El) -> El {
    super::clipped(element, 0.0)
}
