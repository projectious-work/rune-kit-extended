//! What planning views need of Rune's drawing and input interfaces: the drawing of a calendar
//! axis, the wheel beside it and clipping.

use rune::{El, Tx, canvas, el};
use rune_kit::Kit;

use super::input::{wheel, wire};
use super::paint::{Paints, shape};
use crate::model::plot::{PlotInput, Primitive};

/// An axis that fills its room with `primitives`, in points from its top-left corner, and passes
/// its size and input on. Assistive technology does not see it: the rows say the same.
pub(crate) fn plan_axis<S: 'static>(
    key: String,
    kit: &Kit,
    primitives: &[Primitive],
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    let drawing = canvas(shape(primitives, &Paints::of(kit)))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full();
    let root = el()
        .key(key)
        .grow(1.0)
        .self_stretch()
        .min_w(0.0)
        .min_h(0.0)
        .clip_rounded(0.0)
        .a11y_hidden()
        .child(drawing);
    wire(root, handler, None)
}

/// The element, whose wheel scrolls the axis beside it.
pub(crate) fn scroll_beside<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    wheel(element, handler)
}

/// The element, which draws nothing of its children outside itself.
pub(crate) fn clip(element: El) -> El {
    element.clip_rounded(0.0)
}
