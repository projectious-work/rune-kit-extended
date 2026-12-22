//! Pointer position in the element's own points. No gap.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, PointerEvent, Runtime, col, el};

    #[derive(Default)]
    struct Seen {
        event: Option<PointerEvent>,
    }

    fn view(_: &Seen, _: &mut Cx<Seen>) -> El {
        let target = el()
            .size(100.0, 50.0)
            .on_pointer_move_local(|s: &mut Seen, event, _| {
                s.event = Some(event);
            });
        col().padding(20.0).child(target)
    }

    #[test]
    fn the_position_is_relative_to_the_element() {
        let mut runtime = Runtime::new(Seen::default(), view, (200.0, 200.0), Env::default());
        runtime.frame(0.0);

        runtime.pointer_move(30.0, 45.0);
        runtime.frame(0.0);

        let event = runtime.state.event.expect("the element saw the pointer");
        assert_eq!((event.x, event.y), (10.0, 25.0));
        assert_eq!((event.w, event.h), (100.0, 50.0));
        assert_eq!((event.window_x, event.window_y), (30.0, 45.0));
    }
}
