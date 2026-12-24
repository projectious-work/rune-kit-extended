//! What planning views need of Rune's drawing and input interfaces: the drawing of a calendar
//! axis, the wheel beside it and clipping.

use rune::{El, Tx, canvas, el};
use rune_kit::Kit;

use super::input::{wheel, wire};
use super::paint::{Paints, shape};
use crate::model::plot::{PlotInput, Primitive};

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
    element.clip_rounded(0.0)
}
