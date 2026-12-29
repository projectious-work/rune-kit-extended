//! Rune's pointer, wheel and layout events as plot inputs (`surface_input`).

use std::rc::Rc;

use rune::{Drag, El, Phase, PointerEvent, Tx, WheelEvent};

use crate::model::plot::PlotInput;

/// What a press, move or release of a drag gesture means to the plot.
fn drag_input(d: &Drag) -> PlotInput {
    let at = [d.x, d.y];
    match d.phase {
        Phase::Down => PlotInput::Press { at },
        Phase::Move => PlotInput::Drag { at },
        Phase::Up if d.cancelled() => PlotInput::Cancel,
        Phase::Up => PlotInput::Release { at },
    }
}

/// Makes `root` pass its input to `handler`.
pub(super) fn wire<S: 'static>(
    root: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    wheel_within: Option<String>,
) -> El {
    let handler = Rc::new(handler);
    let (layout, hover, leave, drag) = (
        handler.clone(),
        handler.clone(),
        handler.clone(),
        handler.clone(),
    );
    root.on_layout_tx(move |s: &mut S, [_, _, width, height], tx| {
        let scale = tx.scale();
        layout(
            s,
            PlotInput::Resize {
                width,
                height,
                scale,
            },
            tx,
        );
    })
    .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
        // With a button down the moves belong to the drag.
        if !p.pressing {
            let at = Some([p.x, p.y]);
            hover(s, PlotInput::Hover { at }, tx);
        }
    })
    .on_hover_change(move |s: &mut S, inside, tx| {
        if !inside {
            leave(s, PlotInput::Hover { at: None }, tx);
        }
    })
    .on_drag(move |s: &mut S, d: &mut Drag, tx| drag(s, drag_input(d), tx))
    .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
        if leaves_wheel(wheel_within.as_deref(), &e, tx) {
            return false;
        }
        let input = PlotInput::Wheel {
            at: [e.x, e.y],
            dx: e.dx,
            dy: e.dy,
        };
        handler(s, input, tx);
        // Nothing around the plot scrolls with it.
        true
    })
}

/// Whether the wheel belongs to the page around a plot: `within` is set, the focus is not inside
/// that element and no modifier key is held.
fn leaves_wheel(within: Option<&str>, e: &WheelEvent, tx: &mut Tx) -> bool {
    let held = e.mods.shift || e.mods.cmd || e.mods.ctrl || e.mods.alt;
    within.is_some_and(|key| !held && !tx.focus_within(key))
}

/// Makes `element` pass its size, pointer and drags to `handler`. The wheel stays with the
/// page around it.
#[cfg(any(feature = "charts-network", feature = "charts-special"))]
pub(crate) fn pointed<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    // No element has this key, so the wheel scrolls the page.
    let none = "hierarchy-charts/no-wheel".to_owned();
    wire(element, handler, Some(none))
}

/// Makes `element` pass the wheel over it to `handler` as an input of a plot beside it, whose
/// position means nothing then.
#[cfg(feature = "planning")]
pub(super) fn wheel<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    within: Option<String>,
) -> El {
    element.on_wheel(move |s: &mut S, e: WheelEvent, tx| {
        if leaves_wheel(within.as_deref(), &e, tx) {
            return false;
        }
        let input = PlotInput::Wheel {
            at: [0.0, 0.0],
            dx: e.dx,
            dy: e.dy,
        };
        handler(s, input, tx);
        true
    })
}
