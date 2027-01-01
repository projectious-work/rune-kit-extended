//! The wheel and the pinch over a pane with a drawing.

use rune::{El, MagnifyEvent, Tx, WheelEvent};
use rune_kit::zoom_pan::{magnify_zoom_factor, wheel_zoom_factor};

/// Tells `wheel` and `pinch` what happens over `element`, in place of what it did before. Each says
/// whether it used the event; what surrounds the pane gets the others.
pub(crate) fn zoomed<S: 'static>(
    element: El,
    wheel: impl Fn(&mut S, WheelEvent, &mut Tx) -> bool + 'static,
    pinch: impl Fn(&mut S, MagnifyEvent, &mut Tx) -> bool + 'static,
) -> El {
    element.on_wheel(wheel).on_magnify(pinch)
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
