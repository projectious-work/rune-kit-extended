//! Role and name in the accessibility tree. No gap.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col, el};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().child(el().role("button").label("Export rows").size(80.0, 20.0))
    }

    #[test]
    fn role_and_name_reach_the_tree() {
        let mut runtime = Runtime::new((), view, (200.0, 100.0), Env::default());
        runtime.frame(0.0);

        let tree = runtime.accessibility_json().to_string();

        assert!(tree.contains("\"Export rows\""), "{tree}");
        assert!(tree.to_lowercase().contains("button"), "{tree}");
        assert!(runtime.find_by_role("button", "Export rows").is_ok());
    }
}
