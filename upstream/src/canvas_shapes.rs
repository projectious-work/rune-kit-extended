//! Drawing shapes, clipped to the element. Gap: the frame snapshot records no shape, shown by the
//! test `gap_shapes_are_missing_from_the_frame_snapshot`.

#[cfg(test)]
mod tests {
    use rune::{Color, Cx, El, Env, LineCap, Runtime, Shape, SnapshotFrame, canvas, col};

    fn frame(view: fn(&(), &mut Cx<()>) -> El) -> SnapshotFrame {
        Runtime::new((), view, (200.0, 100.0), Env::default()).frame_snapshot(0.0)
    }

    fn oversized() -> Shape {
        Shape::new().rect([0.0, 0.0, 400.0, 400.0], Color::WHITE)
    }

    /// Whether the canvas keyed `plot` clips what it draws to its own box.
    fn clips(view: fn(&(), &mut Cx<()>) -> El) -> bool {
        let mut runtime = Runtime::new((), view, (200.0, 100.0), Env::default());
        runtime.frame(0.0);
        runtime
            .elements()
            .iter()
            .any(|element| element.key.as_deref() == Some("plot") && element.clips)
    }

    #[test]
    fn clip_rounded_limits_a_shape_to_its_element() {
        let clipped = clips(|_, _| {
            let plot = canvas(oversized()).key("plot").size(50.0, 20.0);
            col().child(plot.clip_rounded(4.0))
        });
        // Without the call nothing limits the shape, so every component must ask for the clip.
        let open = clips(|_, _| col().child(canvas(oversized()).key("plot").size(50.0, 20.0)));

        assert!(clipped);
        assert!(!open);
    }

    #[test]
    fn gap_shapes_are_missing_from_the_frame_snapshot() {
        let drawn = frame(|_, _| {
            let shape =
                oversized().line([0.0, 0.0], [40.0, 10.0], 2.0, LineCap::Round, Color::WHITE);
            col().child(canvas(shape).size(50.0, 20.0))
        });
        let empty = frame(|_, _| col().child(canvas(Shape::new()).size(50.0, 20.0)));

        // Neither the filled rectangle nor the line becomes a paint command; the snapshot only
        // says that it dropped a shape.
        assert_eq!(drawn.snapshot.commands, empty.snapshot.commands);
        assert!(
            drawn
                .snapshot
                .diagnostics
                .iter()
                .any(|d| d.feature == "shape")
        );
    }
}
