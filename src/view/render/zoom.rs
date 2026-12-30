//! The wheel and the pinch over a pane with a drawing.

use rune::{El, MagnifyEvent, Tx, WheelEvent};

/// Tells `wheel` and `pinch` what happens over `element`, in place of what it did before. Each says
/// whether it used the event; what surrounds the pane gets the others.
pub(crate) fn zoomed<S: 'static>(
    element: El,
    wheel: impl Fn(&mut S, WheelEvent, &mut Tx) -> bool + 'static,
    pinch: impl Fn(&mut S, MagnifyEvent, &mut Tx) -> bool + 'static,
) -> El {
    element.on_wheel(wheel).on_magnify(pinch)
}
