//! Rune's pointer, wheel, touch and layout events as plot inputs (`surface_input`, `touch-input`).

use std::rc::Rc;

#[cfg(feature = "planning-base")]
use rune::GestureArenaHandler;
#[cfg(feature = "charts-base")]
use rune::TapRecognizer;
use rune::{
    Drag, El, GesturePhase, Haptic, ImpactStrength, MagnifyEvent, Phase, PointerEvent, PointerKind,
    Tx, WheelEvent,
};
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
use rune::{PanRecognizer, RecognizerOutput};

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

/// How much fingers spread for one step of a view whose zoom has steps.
#[cfg(feature = "planning-base")]
const PINCH_STEP: f64 = 1.4;

/// Turns the factors of [`PlotInput::Zoom`] into steps, for a view whose zoom has steps.
#[cfg(feature = "planning-base")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct PinchSteps(f64);

#[cfg(feature = "planning-base")]
impl Default for PinchSteps {
    fn default() -> PinchSteps {
        PinchSteps(1.0)
    }
}

#[cfg(feature = "planning-base")]
impl PinchSteps {
    /// The steps closer, or farther where negative, that this factor completes.
    pub(crate) fn steps(&mut self, factor: f32) -> isize {
        // A gesture begins with exactly 1 and forgets what an earlier one left.
        self.0 = if factor == 1.0 {
            1.0
        } else {
            self.0 * f64::from(factor)
        };
        let steps = (self.0.ln() / PINCH_STEP.ln()).trunc();
        if steps == 0.0 || !steps.is_finite() {
            return 0;
        }
        self.0 /= PINCH_STEP.powf(steps);
        steps as isize
    }
}

/// What fingers do on a surface, beside the drag of one finger, which is that of a mouse.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fingers {
    /// Two fingers zoom, and move the content while they do (`TCH-001`, `TCH-002`).
    pub(super) zoom: bool,
    /// Whether two fingers move the content up and down too. On a chart that distance would zoom.
    pub(super) both_ways: bool,
    /// A finger that rests tells what is under it, and then follows it (`TCH-010`).
    pub(super) hold: bool,
    /// One finger that starts up or down scrolls the page around the surface (`TCH-020`).
    pub(super) page: bool,
}

#[cfg(feature = "charts-base")]
impl Fingers {
    /// On a drawing that nothing zooms; a finger that moves up or down scrolls the page.
    pub(super) const STILL: Fingers = Fingers {
        zoom: false,
        both_ways: false,
        hold: true,
        page: true,
    };
}

/// Makes `root` pass its input to `handler`.
pub(super) fn wire<S: 'static>(
    root: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    wheel_within: Option<String>,
    fingers: Fingers,
) -> El {
    let handler = move |s: &mut S, input, _, tx: &mut Tx| handler(s, input, tx);
    wire_by(root, handler, wheel_within, fingers)
}

/// Like [`wire`]; `handler` also gets whether a finger did it.
pub(super) fn wire_by<S: 'static>(
    root: El,
    handler: impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static,
    wheel_within: Option<String>,
    fingers: Fingers,
) -> El {
    let handler = Rc::new(handler);
    let moved = Rc::clone(&handler);
    // The content of a plot follows the wheel, and up and down only where it does not zoom.
    let moved = move |s: &mut S, at: [f32; 2], [dx, dy]: [f32; 2], tx: &mut Tx| {
        let dy = if fingers.both_ways { dy } else { 0.0 };
        if dx != 0.0 || dy != 0.0 {
            moved(s, PlotInput::Wheel { at, dx, dy }, false, tx);
        }
    };
    wire_moved(root, handler, moved, wheel_within, fingers)
}

/// Like [`wire`], with `moved` for two fingers that move the content: where they are and how far they
/// went.
pub(super) fn wire_moved<S: 'static>(
    root: El,
    handler: Rc<impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static>,
    moved: impl Fn(&mut S, [f32; 2], [f32; 2], &mut Tx) + 'static,
    wheel_within: Option<String>,
    fingers: Fingers,
) -> El {
    let (layout, hover, leave, drag) = (
        handler.clone(),
        handler.clone(),
        handler.clone(),
        handler.clone(),
    );
    let mut root = touched(root, &handler, fingers);
    root = root
        .on_layout_tx(move |s: &mut S, [_, _, width, height], tx| {
            let scale = tx.scale();
            layout(
                s,
                PlotInput::Resize {
                    width,
                    height,
                    scale,
                },
                false,
                tx,
            );
        })
        .on_pointer_move_local(move |s: &mut S, p: PointerEvent, tx| {
            // With a button down the moves belong to the drag.
            if !p.pressing {
                let at = Some([p.x, p.y]);
                hover(s, PlotInput::Hover { at }, false, tx);
            }
        })
        .on_hover_change(move |s: &mut S, inside, tx| {
            if !inside {
                leave(s, PlotInput::Hover { at: None }, false, tx);
            }
        })
        .on_drag(move |s: &mut S, d: &mut Drag, tx| drag(s, drag_input(d), d.touch(), tx))
        .on_wheel(move |s: &mut S, e: WheelEvent, tx| {
            let (at, dx, dy) = ([e.x, e.y], e.dx, e.dy);
            if e.touch {
                // Two fingers are meant for the surface wherever the focus is.
                if !fingers.zoom {
                    return false;
                }
                moved(s, at, [dx, dy], tx);
            } else if leaves_wheel(wheel_within.as_deref(), &e, tx) {
                return false;
            } else {
                handler(s, PlotInput::Wheel { at, dx, dy }, false, tx);
            }
            // Nothing around the plot scrolls with it.
            true
        });
    root
}

/// Adds what only fingers and a trackpad do.
fn touched<S: 'static>(
    root: El,
    handler: &Rc<impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static>,
    fingers: Fingers,
) -> El {
    let mut root = root;
    if fingers.page {
        root = root.touch_drag_axis(true);
    }
    if fingers.hold {
        let (hold, slide) = (Rc::clone(handler), Rc::clone(handler));
        root = root
            .long_press_pointer_kinds([PointerKind::Touch])
            .on_long_press(move |s: &mut S, p: PointerEvent, tx| {
                tx.haptic(Haptic::Impact(ImpactStrength::Light));
                hold(
                    s,
                    PlotInput::Hover {
                        at: Some([p.x, p.y]),
                    },
                    true,
                    tx,
                );
            })
            .on_long_press_drag(move |s: &mut S, d: &mut Drag, tx| {
                if d.phase == Phase::Move {
                    slide(
                        s,
                        PlotInput::Hover {
                            at: Some([d.x, d.y]),
                        },
                        true,
                        tx,
                    );
                }
            });
    }
    if fingers.zoom {
        let zoom = Rc::clone(handler);
        root = root.on_magnify(move |s: &mut S, e: MagnifyEvent, tx| {
            let at = [e.x, e.y];
            // A factor of exactly 1 says that a gesture begins, so a movement in the middle of
            // one that changes nothing is not passed on.
            if e.phase == GesturePhase::Began {
                zoom(s, PlotInput::Zoom { at, factor: 1.0 }, true, tx);
            }
            if e.delta != 0.0 {
                let factor = 1.0 + e.delta;
                zoom(s, PlotInput::Zoom { at, factor }, true, tx);
            }
            true
        });
    }
    root
}

/// Whether the wheel belongs to the page around a plot: `within` is set, the focus is not inside
/// that element and no modifier key is held.
fn leaves_wheel(within: Option<&str>, e: &WheelEvent, tx: &mut Tx) -> bool {
    let held = e.mods.shift || e.mods.cmd || e.mods.ctrl || e.mods.alt;
    within.is_some_and(|key| !held && !tx.focus_within(key))
}

/// Makes `element` pass its size, pointer and drags to `handler`. The wheel stays with the
/// page around it.
#[cfg(any(feature = "charts-network-base", feature = "charts-special-base"))]
pub(crate) fn pointed<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
) -> El {
    // No element has this key, so the wheel scrolls the page.
    let none = "hierarchy-charts/no-wheel".to_owned();
    wire(element, handler, Some(none), Fingers::STILL)
}

/// Like [`pointed`]; `handler` also gets whether a finger did it.
#[cfg(feature = "charts-special-base")]
pub(crate) fn pointed_by<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static,
) -> El {
    let none = "hierarchy-charts/no-wheel".to_owned();
    wire_by(element, handler, Some(none), Fingers::STILL)
}

/// Makes `element` pass its input to `handler` as a plot that zooms both ways. The wheel stays with
/// the page until the focus is inside `within` or a modifier key is held.
#[cfg(feature = "charts-special-base")]
pub(crate) fn plane<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, bool, &mut Tx) + 'static,
    within: String,
) -> El {
    let fingers = Fingers {
        zoom: true,
        both_ways: false,
        hold: true,
        page: true,
    };
    wire_by(element, handler, Some(within), fingers)
}

/// Makes `element` pass the wheel over it to `handler` as an input of a plot beside it, whose
/// position means nothing then. Where the wheel always belongs to the element, a finger scrolls it
/// too, also one that starts on a control in it (`TCH-021`).
#[cfg(feature = "planning-base")]
pub(super) fn wheel<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, PlotInput, &mut Tx) + 'static,
    within: Option<String>,
) -> El {
    let handler = Rc::new(handler);
    let element = match within {
        Some(_) => element,
        None => finger_scrolls(element, Rc::clone(&handler)),
    };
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

/// How far a finger goes before it pulls.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
const FINGER_SLOP: f32 = 8.0;

/// A pointer that pulls an element: where it is in it, how far it went since it was pressed, and
/// how the pull goes on.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pull {
    pub(crate) phase: Phase,
    #[cfg(any(feature = "charts-special-base", feature = "planning-base"))]
    pub(crate) at: [f32; 2],
    pub(crate) by: [f32; 2],
    pub(crate) cancelled: bool,
}

/// Makes a pointer pull `element`. With `finger` it stands in a surface that one finger scrolls,
/// and a finger on it pulls it instead.
#[cfg(feature = "planning-base")]
pub(crate) fn pulled<S: 'static>(
    element: El,
    finger: bool,
    handler: impl Fn(&mut S, Pull, &mut Tx) + 'static,
) -> El {
    if !finger {
        return element.on_drag(move |s: &mut S, d: &mut Drag, tx| {
            let pull = Pull {
                phase: d.phase,
                at: [d.x, d.y],
                by: [d.dx, d.dy],
                cancelled: d.cancelled(),
            };
            handler(s, pull, tx);
        });
    }
    // The innermost of those that know a pan wins, so the surface around it does not scroll.
    element.on_gesture_arena(
        |arena| {
            arena.add(PanRecognizer::new().with_slop(FINGER_SLOP));
        },
        move |s: &mut S, out, tx: &mut Tx| panned(s, &out.output, &handler, tx),
    )
}

/// Tells `handler` of a finger that pulls.
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
fn panned<S>(
    s: &mut S,
    out: &RecognizerOutput,
    handler: &impl Fn(&mut S, Pull, &mut Tx),
    tx: &mut Tx,
) {
    let &RecognizerOutput::Pan {
        phase,
        #[cfg(any(feature = "charts-special-base", feature = "planning-base"))]
            pos: (x, y),
        total_dx,
        total_dy,
        cancelled,
        ..
    } = out
    else {
        return;
    };
    let far = total_dx.hypot(total_dy).max(f32::EPSILON);
    let mut pull = Pull {
        phase: Phase::Move,
        #[cfg(any(feature = "charts-special-base", feature = "planning-base"))]
        at: [x, y],
        // The pan leaves out what the finger went before it counted.
        by: [total_dx, total_dy].map(|by| by * (1.0 + FINGER_SLOP / far)),
        cancelled,
    };
    if phase == GesturePhase::Began {
        let down = Pull {
            phase: Phase::Down,
            ..pull
        };
        handler(s, down, tx);
    } else if phase == GesturePhase::Ended {
        pull.phase = Phase::Up;
    }
    handler(s, pull, tx);
}

/// Makes `element` a handle that a finger pulls, also where it would scroll the page. A tap on it is
/// for what lies under it: `tapped` gets its place in the element.
#[cfg(feature = "charts-base")]
pub(crate) fn gripped<S: 'static>(
    element: El,
    handler: impl Fn(&mut S, Pull, &mut Tx) + 'static,
    tapped: impl Fn(&mut S, [f32; 2], &mut Tx) + 'static,
) -> El {
    element.on_gesture_arena(
        |arena| {
            arena.add(PanRecognizer::new().with_slop(FINGER_SLOP));
            arena.add(TapRecognizer::new());
        },
        move |s: &mut S, out, tx: &mut Tx| match out.output {
            RecognizerOutput::Tap { pos: (x, y), .. } => tapped(s, [x, y], tx),
            _ => panned(s, &out.output, &handler, tx),
        },
    )
}

/// Makes one finger scroll `element` as the wheel does. A press of a mouse is left alone.
#[cfg(feature = "planning-base")]
fn finger_scrolls<S: 'static>(
    element: El,
    handler: Rc<impl Fn(&mut S, PlotInput, &mut Tx) + 'static>,
) -> El {
    element.on_gesture_arena_handler_when(
        |_, touch| touch,
        |arena| {
            arena.add(PanRecognizer::new());
        },
        GestureArenaHandler::new(move |s: &mut S, out, tx: &mut Tx| {
            if let RecognizerOutput::Pan { dx, dy, .. } = out.output
                && (dx != 0.0 || dy != 0.0)
            {
                let at = [0.0, 0.0];
                handler(s, PlotInput::Wheel { at, dx, dy }, tx);
            }
        }),
    )
}

#[cfg(all(test, feature = "planning-base"))]
mod tests {
    use super::PinchSteps;

    #[test]
    fn tch003_small_changes_add_up_to_one_step_and_a_new_gesture_starts_afresh() {
        let mut pinch = PinchSteps::default();
        assert_eq!(pinch.steps(1.0), 0);
        let steps: Vec<isize> = [1.2, 1.2, 1.2, 1.2].map(|f| pinch.steps(f)).into();
        assert_eq!(steps, [0, 1, 0, 1]);
        pinch.steps(1.3);
        assert_eq!(pinch.steps(1.0), 0);
        assert_eq!(pinch.steps(1.2), 0);
        assert_eq!(pinch.steps(0.5), -1);
        assert_eq!(pinch.steps(f32::MIN_POSITIVE).signum(), -1);
    }
}
