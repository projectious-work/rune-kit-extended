//! The formula input (`formula-input@v1`), without a window. Its pictures go to
//! `target/gallery/formula-input/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "math")]

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::math::MathStyle;
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{FormulaDraft, FormulaInput, FormulaInputEvent};
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::tokens::Design;

#[path = "support/spacing.rs"]
mod spacing;
#[path = "support/window.rs"]
mod window;

use window::{click, focused, has, names, node, press, press_with, rect, save, settle, type_text};

const COMMAND: Mods = Mods {
    shift: false,
    cmd: true,
    alt: false,
    ctrl: false,
    logo: false,
};
const SHIFT: Mods = Mods {
    shift: true,
    cmd: false,
    ..COMMAND
};

struct App {
    kit: Kit,
    draft: FormulaDraft,
    events: Vec<FormulaInputEvent>,
    listens: bool,
    size: (f32, f32),
}

fn app(tex: &str) -> App {
    let mut draft = FormulaDraft::new(MathStyle::Display);
    draft.open(tex).unwrap();
    App {
        kit: Kit::neutral(false),
        draft,
        events: Vec::new(),
        listens: true,
        size: (460.0, 460.0),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut input = FormulaInput::new("f", "Law", &app.draft);
    if app.listens {
        input = input.on_event(
            |app: &mut App| &mut app.draft,
            |app, event, _| app.events.push(event),
        );
    }
    let page = col().size(app.size.0, app.size.1).fill(app.kit.c.bg_base);
    page.padding(16.0).child(input.build(&app.kit))
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

#[test]
fn foi001_the_preview_follows_and_every_change_is_reported() {
    let mut rt = run(app(""));
    assert!(has(&mut rt, "The formula appears here"));
    click(&mut rt, "f/tex");
    type_text(&mut rt, "x+1");
    assert_eq!(rt.state.draft.tex(), "x+1");
    assert_eq!(rt.state.draft.formula().unwrap().tex(), "x+1");
    assert_eq!(rt.state.events, [FormulaInputEvent::Changed; 3]);
    let pictures = names(&mut rt, "image");
    assert!(
        pictures.iter().any(|n| n.starts_with("Preview: ")),
        "{pictures:?}"
    );
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.last(), Some(&FormulaInputEvent::Submitted));
    assert_eq!(rt.state.draft.tex(), "x+1", "Enter writes nothing");
    press_with(&mut rt, Key::Enter, SHIFT);
    assert_eq!(rt.state.draft.tex(), "x+1\n");
}

#[test]
fn foi010_a_mistake_is_explained_and_the_last_formula_stays() {
    let mut rt = run(app("x^2"));
    click(&mut rt, "f/tex");
    press_with(&mut rt, Key::End, COMMAND);
    let before = rect(&rt, "f/signs");
    type_text(&mut rt, r"+\foo");
    assert!(rt.state.draft.formula().is_none());
    assert_eq!(rt.state.draft.mistake().unwrap().at(), Some(4..8));
    assert!(rt.find("f/mistake").is_some());
    assert!(
        rt.find("f/preview").is_some(),
        "the formula before the mistake"
    );
    assert_eq!(
        rect(&rt, "f/signs"),
        before,
        "nothing moves while one types"
    );
    let field = node(&mut rt, "multiline-text-input", "Law");
    assert!(field.to_string().contains("invalid"), "{field}");
    save(&mut rt, (460.0, 460.0), "formula-input", "mistake");
}

#[test]
fn foi020_a_button_wraps_the_selection_and_tab_goes_through_the_empty_groups() {
    let mut rt = run(app("a"));
    click(&mut rt, "f/tex");
    press_with(&mut rt, Key::Command('a'), COMMAND);
    click(&mut rt, "f/signs/fraction");
    assert_eq!(rt.state.draft.tex(), r"\frac{a}{}");
    assert_eq!(focused(&rt), "input", "one goes on typing");
    type_text(&mut rt, "b");
    assert_eq!(rt.state.draft.tex(), r"\frac{a}{b}");
    press_with(&mut rt, Key::Command('z'), COMMAND);
    press_with(&mut rt, Key::Command('z'), COMMAND);
    assert_eq!(rt.state.draft.tex(), "a", "the button is one step of undo");

    press_with(&mut rt, Key::End, COMMAND);
    click(&mut rt, "f/signs/matrix");
    for sign in ["1", "2", "3", "4"] {
        type_text(&mut rt, sign);
        if sign != "4" {
            press(&mut rt, Key::Tab);
        }
    }
    assert_eq!(
        rt.state.draft.tex(),
        r"a\begin{pmatrix} {1} & {2} \\ {3} & {4} \end{pmatrix}"
    );
    // Without an empty group the key leaves the field, as everywhere.
    press(&mut rt, Key::Tab);
    assert_ne!(focused(&rt), "input");
}

#[test]
fn foi021_the_groups_of_signs() {
    let mut rt = run(app(""));
    for (group, sign, tex) in [
        ("Greek", "alpha", r"\alpha "),
        ("Signs", "leq", r"\leq "),
        ("Arrows", "to", r"\to "),
    ] {
        rt.state.draft.open("").unwrap();
        rt.click_by_role("radio", group);
        settle(&mut rt);
        click(&mut rt, &format!("f/signs/{sign}"));
        assert_eq!(rt.state.draft.tex(), tex);
        assert!(rt.state.draft.formula().is_some());
        let name = group.to_lowercase();
        save(&mut rt, (460.0, 460.0), "formula-input", &name);
    }
}

#[test]
fn foi022_with_keys_alone() {
    let mut rt = run(app(""));
    window::tab_to(&mut rt, "f/signs/fraction");
    press(&mut rt, Key::Right);
    assert_eq!(focused(&rt), "f/signs/root");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.draft.tex(), r"\sqrt{}");
    assert_eq!(focused(&rt), "input", "there is a group to fill");
    type_text(&mut rt, "2");
    assert_eq!(rt.state.draft.tex(), r"\sqrt{2}");
}

#[test]
fn foi030_limits_and_a_field_without_a_handler() {
    let mut draft = FormulaDraft::new(MathStyle::Text);
    draft.open("a").unwrap();
    let limit = "formula_bytes";
    let refused = draft.open(&"x".repeat(4_001));
    assert_eq!(refused, Err(ModelError::LimitExceeded { limit }));
    assert_eq!(draft.tex(), "a");
    assert!(!format!("{draft:?}").contains("\"a\""));
    let mut still = app("x");
    still.listens = false;
    let mut rt = run(still);
    assert!(rt.find("f/signs").is_none());
    click(&mut rt, "f/tex");
    type_text(&mut rt, "y");
    assert_eq!(rt.state.draft.tex(), "x");
}

#[test]
fn foi040_a_finger_finds_every_button_on_a_phone() {
    let mut small = app(r"\frac{}{}");
    small.kit = german(small.kit).with_touch_controls(true);
    small.size = (360.0, 760.0);
    let mut rt = run(small);
    let mut found = 0;
    for part in window::nodes(&mut rt) {
        if part["role"] != "button" {
            continue;
        }
        found += 1;
        let bounds = [0, 1, 2, 3].map(|i| part["bounds"][i].as_f64().unwrap());
        assert!(bounds[2] >= 44.0 && bounds[3] >= 44.0, "{part}");
        assert!(bounds[0] >= 0.0 && bounds[0] + bounds[2] <= 360.0, "{part}");
    }
    assert!(found >= 16);
    assert!(has(&mut rt, "Bruch"));
    let space = rt.state.kit.ext::<Design>().spacing();
    assert_eq!(spacing::too_close(&rt, space, |_, _| false), [""; 0]);
    save(&mut rt, (360.0, 760.0), "formula-input", "phone");
}

#[test]
fn the_pictures() {
    for dark in [false, true] {
        let mut one = app(r"\int_{0}^{1} \frac{x^2}{} \, dx");
        one.kit = Kit::neutral(dark);
        let mut rt = run(one);
        let name = if dark { "dark" } else { "light" };
        save(&mut rt, (460.0, 460.0), "formula-input", name);
    }
}

#[cfg(feature = "editors")]
mod in_markdown {
    use super::*;
    use rune_kit_extended::view::editor::{EditorLayout, MarkdownEditor, MarkdownEditorState};

    struct Notes {
        kit: Kit,
        state: MarkdownEditorState,
        size: (f32, f32),
    }

    fn notes(text: &str) -> Notes {
        let mut state = MarkdownEditorState::new("e");
        state.open(text).unwrap();
        let (kit, size) = (Kit::neutral(false), (1100.0, 640.0));
        Notes { kit, state, size }
    }

    fn view(app: &Notes, _: &mut Cx<Notes>) -> El {
        let mut layer = Vec::new();
        let editor = MarkdownEditor::new(|app: &Notes| &app.state, |app| &mut app.state)
            .stacked(app.size.0 < 600.0)
            .on_event(|_, _, _| {})
            .build(app, &app.kit, &mut layer);
        let page = col().size(app.size.0, app.size.1).fill(app.kit.c.bg_base);
        page.child(editor).children(layer)
    }

    fn run(app: Notes) -> Runtime<Notes> {
        let size = app.size;
        let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
        rt.set_srgb_blend(true);
        attach_text(&mut rt.text.atlas);
        settle(&mut rt);
        rt
    }

    fn caret(rt: &mut Runtime<Notes>, behind: &str) {
        let at = rt.state.state.text().find(behind).unwrap() + behind.len();
        assert!(rt.state.state.select(at..at));
        settle(rt);
    }

    #[test]
    fn foi050_a_formula_goes_into_the_text_and_opens_again() {
        let mut rt = run(notes("The area is  for a circle.\n"));
        click(&mut rt, "e/source");
        caret(&mut rt, "area is ");
        click(&mut rt, "e/tools/formula");
        type_text(&mut rt, r"\pi r^2");
        save(&mut rt, (1100.0, 640.0), "formula-input", "markdown");
        press(&mut rt, Key::Enter);
        let text = "The area is $\\pi r^2$ for a circle.\n";
        assert_eq!(rt.state.state.text(), text);
        type_text(&mut rt, "!");
        assert!(rt.state.state.text().contains("$!"), "the focus is back");
        press_with(&mut rt, Key::Command('z'), COMMAND);

        // The same button changes the formula at the caret.
        caret(&mut rt, r"\pi");
        click(&mut rt, "e/tools/formula");
        assert!(has(&mut rt, "Change formula"));
        rt.click_by_role("radio", "On its own line");
        settle(&mut rt);
        click(&mut rt, "e/formula-box/insert");
        let text = rt.state.state.text();
        assert_eq!(text, "The area is \n\n$$\n\\pi r^2\n$$\n\n for a circle.\n");
        press_with(&mut rt, Key::Command('z'), COMMAND);
        let text = "The area is $\\pi r^2$ for a circle.\n";
        assert_eq!(rt.state.state.text(), text, "one step of undo");
    }

    #[test]
    fn foi052_escape_and_code_leave_the_text_alone() {
        let mut rt = run(notes("Run `echo $HOME` now\n"));
        click(&mut rt, "e/source");
        caret(&mut rt, "echo");
        click(&mut rt, "e/tools/formula");
        assert!(rt.find("e/formula-box/insert").is_none(), "not in code");
        caret(&mut rt, "now");
        click(&mut rt, "e/tools/formula");
        type_text(&mut rt, "x");
        press(&mut rt, Key::Escape);
        assert!(rt.find("e/formula-box/insert").is_none());
        assert_eq!(rt.state.state.text(), "Run `echo $HOME` now\n");
        type_text(&mut rt, "s");
        assert!(
            rt.state.state.text().ends_with("nows\n"),
            "the focus is back"
        );
    }

    #[test]
    fn foi051_the_button_works_in_a_fence_of_math_only() {
        let mut rt = run(notes("```math\nx\n```\n\n```\ny\n```\n"));
        click(&mut rt, "e/source");
        caret(&mut rt, "\ny");
        click(&mut rt, "e/tools/formula");
        assert!(rt.find("e/formula-box/insert").is_none());
        caret(&mut rt, "\nx");
        click(&mut rt, "e/tools/formula");
        type_text(&mut rt, "^2");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.state.text(), "$$\nx^2\n$$\n\n```\ny\n```\n");
    }

    #[test]
    fn foi053_the_box_fits_a_phone() {
        let mut app = notes("x\n");
        app.kit = app.kit.with_touch_controls(true);
        app.size = (360.0, 720.0);
        app.state.set_layout(EditorLayout::Write);
        let mut rt = run(app);
        window::tab_to(&mut rt, "e/tools/headings");
        while focused(&rt) != "e/tools/formula" {
            press(&mut rt, Key::Right);
        }
        press(&mut rt, Key::Enter);
        let [x, y, w, h] = rect(&rt, "e/formula-box/insert");
        assert!(
            x >= 0.0 && x + w <= 360.0 && y + h <= 720.0,
            "{x} {y} {w} {h}"
        );
        save(&mut rt, (360.0, 720.0), "formula-input", "markdown-phone");
    }
}

#[cfg(feature = "editors")]
mod in_blocks {
    use super::*;
    use rune_kit_extended::model::editor::BlockPlace;
    use rune_kit_extended::view::editor::{BlockEditor, BlockEditorState};

    struct Notes {
        kit: Kit,
        state: BlockEditorState,
    }

    const SIZE: (f32, f32) = (900.0, 640.0);

    fn view(app: &Notes, _: &mut Cx<Notes>) -> El {
        let mut layer = Vec::new();
        let editor = BlockEditor::new(|app: &Notes| &app.state, |app| &mut app.state)
            .on_event(|_, _, _| {})
            .build(app, &app.kit, &mut layer);
        let page = col().size(SIZE.0, SIZE.1).fill(app.kit.c.bg_base);
        page.child(editor).children(layer)
    }

    fn run(markdown: &str) -> Runtime<Notes> {
        let mut state = BlockEditorState::new("b");
        state.open_markdown(markdown).unwrap();
        let kit = Kit::neutral(false);
        let mut rt = Runtime::new(Notes { kit, state }, view, SIZE, Env::new(false, 1.0));
        rt.set_srgb_blend(true);
        attach_text(&mut rt.text.atlas);
        settle(&mut rt);
        rt
    }

    fn text(rt: &Runtime<Notes>) -> String {
        rt.state.state.document().to_markdown()
    }

    /// Puts the caret behind the first `steps` letters of a block.
    fn caret(rt: &mut Runtime<Notes>, block: usize, steps: usize) {
        let id = rt.state.state.document().blocks()[block].id;
        click(rt, &format!("b/text/{}", id.0));
        press_with(rt, Key::Home, COMMAND);
        for _ in 0..steps {
            press(rt, Key::Right);
        }
    }

    #[test]
    fn foi054_a_formula_in_a_sentence_and_one_of_its_own() {
        let mut rt = run("The area is  for a circle.\n");
        caret(&mut rt, 0, "The area is ".len());
        click(&mut rt, "b/tools/formula");
        type_text(&mut rt, r"\pi r^2");
        save(&mut rt, SIZE, "formula-input", "blocks");
        press(&mut rt, Key::Enter);
        assert_eq!(text(&rt), "The area is $\\pi r^2$ for a circle.\n");
        type_text(&mut rt, "!");
        assert!(text(&rt).contains("$!"), "the focus is back");
        press_with(&mut rt, Key::Command('z'), COMMAND);

        caret(&mut rt, 0, "The area is $\\p".len());
        click(&mut rt, "b/tools/formula");
        assert!(has(&mut rt, "Change formula"));
        rt.click_by_role("radio", "On its own line");
        settle(&mut rt);
        click(&mut rt, "b/formula-box/insert");
        let own = "The area is\n\n$$\n\\pi r^2\n$$\n\nfor a circle.\n";
        assert_eq!(text(&rt), own);
        press_with(&mut rt, Key::Command('z'), COMMAND);
        let line = "The area is $\\pi r^2$ for a circle.\n";
        assert_eq!(text(&rt), line, "one step of undo");
    }

    #[test]
    fn foi054_the_block_of_a_formula_opens_in_the_box() {
        let mut rt = run("$$\nx\n$$\n\nEnd\n");
        caret(&mut rt, 0, 1);
        click(&mut rt, "b/tools/formula");
        assert!(has(&mut rt, "Change formula"));
        type_text(&mut rt, "^2");
        press(&mut rt, Key::Enter);
        assert_eq!(text(&rt), "$$\nx^2\n$$\n\nEnd\n");
        click(&mut rt, "b/tools/formula");
        rt.click_by_role("radio", "In the line");
        settle(&mut rt);
        click(&mut rt, "b/formula-box/insert");
        assert_eq!(text(&rt), "$x^2$\n\nEnd\n");
    }

    #[test]
    fn foi054_a_cell_takes_a_formula_and_escape_changes_nothing() {
        let table = "| Part | Law |\n| --- | --- |\n| Disc | is |\n";
        let mut rt = run(table);
        let id = rt.state.state.document().blocks()[0].id;
        let before = text(&rt);
        click(&mut rt, &format!("b/cell/{}/1/1", id.0));
        press_with(&mut rt, Key::End, COMMAND);
        click(&mut rt, "b/tools/formula");
        type_text(&mut rt, "y");
        press(&mut rt, Key::Escape);
        assert!(rt.find("b/formula-box/insert").is_none());
        assert_eq!(text(&rt), before);
        click(&mut rt, "b/tools/formula");
        type_text(&mut rt, "y");
        press(&mut rt, Key::Enter);
        assert!(text(&rt).contains("| is $y$ |"), "{}", text(&rt));
        click(&mut rt, "b/tools/formula");
        rt.click_by_role("radio", "On its own line");
        settle(&mut rt);
        click(&mut rt, "b/formula-box/insert");
        assert!(text(&rt).ends_with("$$\ny\n$$\n"), "{}", text(&rt));
    }

    #[test]
    fn foi053_a_block_that_the_host_changed_is_not_replaced() {
        let mut rt = run("$$\nx\n$$\n\nEnd\n");
        caret(&mut rt, 0, 1);
        click(&mut rt, "b/tools/formula");
        type_text(&mut rt, "^2");
        rt.state.state.change(|document| {
            let id = document.blocks()[0].id;
            document.set_text(id, "y".into());
            Some(BlockPlace::new(id, 0))
        });
        settle(&mut rt);
        click(&mut rt, "b/formula-box/insert");
        assert_eq!(text(&rt), "$$\ny\n$$\n\n$$\nx^2\n$$\n\nEnd\n");
    }
}
