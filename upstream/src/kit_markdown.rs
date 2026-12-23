//! Markdown renderer. No gap: an outline can be built from `rune_kit::markdown::parse`.

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col};
    use rune_kit::{Markdown, MarkdownStyle};

    #[derive(Default)]
    struct Opened {
        links: Vec<String>,
    }

    fn view(_: &Opened, _: &mut Cx<Opened>) -> El {
        let source = "# Report\n\nRead the [manual](https://example.invalid/manual).";
        let document = Markdown::new(source)
            .on_link(|s: &mut Opened, target| s.links.push(target.to_owned()))
            .render(&MarkdownStyle::neutral(true));
        col().size(300.0, 200.0).child(document)
    }

    #[test]
    fn a_link_is_handed_to_the_application_and_not_opened() {
        let mut runtime = Runtime::new(Opened::default(), view, (300.0, 200.0), Env::default());
        runtime.frame(0.0);
        let tree = runtime.accessibility_json().to_string();

        runtime.click_by_role("link", "manual");

        assert!(tree.contains("Report"), "{tree}");
        assert_eq!(runtime.state.links, ["https://example.invalid/manual"]);
    }
}
