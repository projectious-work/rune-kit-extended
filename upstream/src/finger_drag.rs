//! Dragging a view with a finger, while the press of a mouse belongs to the controls in it.
//!
//! # Gap: a recognizer cannot be for fingers only
//!
//! The function that adds the recognizers does not learn what began the gesture.
//!
//! ```compile_fail,E0593
//! # use rune::{GestureArena, PanRecognizer, Tx, el};
//! el().on_gesture_arena(
//!     |arena: &mut GestureArena, touch: bool| {
//!         if touch {
//!             arena.add(PanRecognizer::new());
//!         }
//!     },
//!     |_: &mut (), _, _: &mut Tx| {},
//! );
//! ```
//!
//! So a mouse drags too: the test `gap_a_mouse_drags_like_a_finger`.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, PanRecognizer, RecognizerOutput, Runtime, TouchPhase, el};

    #[derive(Default)]
    struct Seen {
        moved: f32,
    }

    fn view(_: &Seen, _: &mut Cx<Seen>) -> El {
        el().size(200.0, 200.0).on_gesture_arena(
            |arena| {
                arena.add(PanRecognizer::new());
            },
            |s: &mut Seen, out, _| {
                if let RecognizerOutput::Pan { dy, .. } = out.output {
                    s.moved += dy;
                }
            },
        )
    }

    fn runtime() -> Runtime<Seen> {
        let mut runtime = Runtime::new(Seen::default(), view, (200.0, 200.0), Env::default());
        runtime.frame(0.0);
        runtime
    }

    #[test]
    fn a_finger_drags() {
        let mut runtime = runtime();
        runtime.touch(1, TouchPhase::Started, 100.0, 100.0, 0.0);
        for step in 1..=4_u8 {
            let time = 0.02 * f64::from(step);
            runtime.touch(
                1,
                TouchPhase::Moved,
                100.0,
                100.0 - 10.0 * f32::from(step),
                time,
            );
            runtime.frame(time);
        }
        runtime.touch(1, TouchPhase::Ended, 100.0, 60.0, 0.2);
        assert!(runtime.state.moved < 0.0);
    }

    #[test]
    fn gap_a_mouse_drags_like_a_finger() {
        let mut runtime = runtime();
        runtime.pointer_move(100.0, 100.0);
        runtime.pointer_down(100.0, 100.0);
        for step in 1..=4_u8 {
            runtime.pointer_move(100.0, 100.0 - 10.0 * f32::from(step));
            runtime.frame(0.02 * f64::from(step));
        }
        runtime.pointer_up(100.0, 60.0);
        assert!(runtime.state.moved < 0.0);
    }
}
