//! The lines, areas and texts that an element shows, for a drawing that scales.
//!
//! # Gap: an element does not give its shapes
//!
//! Rune gives the pixels of an element, but no list of what it draws.
//!
//! ```compile_fail,E0599
//! rune::el().size(10.0, 10.0).shapes();
//! ```

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col, el};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().child(el().key("part").size(20.0, 10.0))
    }

    #[test]
    fn only_the_pixels_of_an_element_are_there() {
        let mut runtime = Runtime::new((), view, (100.0, 100.0), Env::default());
        runtime.frame(0.0);
        let pixels = runtime
            .paint_subtree_at_scale("part", 2.0)
            .expect("the element is mounted");
        assert_eq!(pixels.size, (40, 20));
    }
}
