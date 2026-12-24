//! A slot in the view that the application paints with its own GPU pass. Class V: the pass itself
//! needs a GPU and is only compiled. No gap.

#[cfg(test)]
mod tests {
    use rune::{App, Compositor, Cx, El, Env, Frame, Runtime, col, effect};

    struct Pass;

    impl Compositor<()> for Pass {
        fn render(&mut self, frame: &mut Frame<'_, ()>) {
            frame.draw_ui();
        }
    }

    /// Compiles the hook-up; running the application needs a window.
    fn attach(app: App<()>) -> App<()> {
        app.compositor(Pass)
    }

    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().child(effect(7).key("slot").size(40.0, 20.0))
    }

    #[test]
    fn the_slot_takes_its_place_in_the_layout() {
        let _hook_up: fn(App<()>) -> App<()> = attach;
        let mut runtime = Runtime::new((), view, (200.0, 100.0), Env::default());
        runtime.frame(0.0);

        let elements = runtime.elements();
        let slot = elements
            .iter()
            .find(|element| element.key.as_deref() == Some("slot"))
            .expect("the slot is mounted");

        assert_eq!(slot.rect[2..], [40.0, 20.0]);
    }
}
