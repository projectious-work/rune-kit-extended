//! Wheel events on a drawing. No gap.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, WheelEvent, col, el};

    #[derive(Default)]
    struct Seen {
        event: Option<WheelEvent>,
    }

    fn view(_: &Seen, _: &mut Cx<Seen>) -> El {
        let target = el().size(100.0, 50.0).on_wheel(|s: &mut Seen, event, _| {
            s.event = Some(event);
            true // consumed: no scroll view under the drawing gets it
        });
        col().padding(20.0).child(target)
    }

    #[test]
    fn a_wheel_event_arrives_with_its_delta_and_the_local_position() {
        let mut runtime = Runtime::new(Seen::default(), view, (200.0, 200.0), Env::default());
        runtime.frame(0.0);

        runtime.wheel_event(WheelEvent::new(3.0, -12.0).at(30.0, 45.0));
        runtime.frame(0.0);

        let event = runtime.state.event.expect("the element saw the wheel");
        assert_eq!((event.dx, event.dy), (3.0, -12.0));
        assert_eq!((event.x, event.y), (10.0, 25.0));
    }
}
