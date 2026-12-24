//! Stepping a view and reading its frame without a window. The gap of the frame snapshot with
//! strokes is reproduced in `canvas_shapes`.

#[cfg(test)]
mod tests {
    use rune::{Color, Cx, El, Env, PaintCommand, Runtime, col, el, text};

    fn view(label: &&'static str, _: &mut Cx<&'static str>) -> El {
        let card = el().key("card").size(80.0, 30.0).fill(Color::WHITE);
        col().child(card).child(text(*label))
    }

    #[test]
    fn a_frame_can_be_stepped_read_and_repainted() {
        let mut runtime = Runtime::new("first", view, (200.0, 100.0), Env::default());

        assert!(runtime.step_headless(0.0));
        assert!(!runtime.step_headless(0.0));

        let frame = runtime.frame_snapshot(0.0);
        let texts: Vec<&str> = frame
            .snapshot
            .commands
            .iter()
            .filter_map(|command| match command {
                PaintCommand::Text(run) => Some(&*run.display),
                _ => None,
            })
            .collect();
        assert_eq!(texts, ["first"]);

        runtime.frame(0.0);
        let scaled = runtime
            .paint_subtree_at_scale("card", 2.0)
            .expect("the element is mounted");
        assert_eq!(scaled.size, (160, 60));
    }
}
