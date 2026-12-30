//! `block-editor`: how the block editor shows formulas, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "editors", feature = "math"))]

use rune_kit_extended::model::editor::BlockKind;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::editor::{BlockEditor, BlockEditorState};

#[path = "support/editor_window.rs"]
mod window;

use window::{click, focused, press, save, says, settle, write};

struct App {
    kit: Kit,
    state: BlockEditorState,
    size: (f32, f32),
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let editor = BlockEditor::new(|app: &App| &app.state, |app: &mut App| &mut app.state)
        .on_event(|_, _, _| {})
        .build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(editor)
        .children(layer)
}

fn run(text: &str, size: (f32, f32), dark: bool) -> Runtime<App> {
    let mut state = BlockEditorState::new("e");
    state.open_markdown(text).unwrap();
    let app = App {
        kit: Kit::neutral(dark),
        state,
        size,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 1.0));
    settle(&mut rt);
    rt
}

fn key(rt: &Runtime<App>, at: usize) -> String {
    format!("e/text/{}", rt.state.state.document().blocks()[at].id.0)
}

fn markdown(rt: &Runtime<App>) -> String {
    rt.state.state.document().to_markdown()
}

const SIZE: (f32, f32) = (800.0, 700.0);

const TEXT: &str = r"# Energy $E = mc^2$

The **root** $x_1$ and *the sum* $\sum_{i=1}^n i$ stand in [a line](https://a.example), ~~not~~ `code`.

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$

- an item with $\frac{a}{b}$

| Sign | Value |
| --- | --- |
| $\alpha$ | 1 |

> The end costs $5 or $10.
";

#[test]
fn ble032_formulas_are_set_where_nobody_writes() {
    let mut rt = run(TEXT, SIZE, false);
    save(&mut rt, "formulas", "editor-light.png", SIZE);
    assert_eq!(markdown(&rt), TEXT);
    let line = key(&rt, 1);
    click(&mut rt, &line);
    assert_eq!(focused(&mut rt), "Text");
    save(&mut rt, "formulas", "editor-line.png", SIZE);
    let formula = key(&rt, 2);
    click(&mut rt, &formula);
    assert_eq!(focused(&mut rt), "Formula");
    save(&mut rt, "formulas", "editor-formula.png", SIZE);
    press(&mut rt, Key::End);
    write(&mut rt, " + 1");
    assert!(markdown(&rt).contains(r"\frac{1}{3} + 1"));
    let mut rt = run(TEXT, SIZE, true);
    save(&mut rt, "formulas", "editor-dark.png", SIZE);
    let narrow = (360.0, 800.0);
    let mut rt = run(TEXT, narrow, false);
    save(&mut rt, "formulas", "editor-360.png", narrow);
}

#[test]
fn ble032_the_keys_go_through_a_formula() {
    let mut rt = run("one\n\n$$\nx^2\n$$\n\ntwo $y$", SIZE, false);
    let first = key(&rt, 0);
    click(&mut rt, &first);
    press(&mut rt, Key::Down);
    assert_eq!(focused(&mut rt), "Formula");
    press(&mut rt, Key::Down);
    assert_eq!(focused(&mut rt), "Text");
    press(&mut rt, Key::End);
    write(&mut rt, "!");
    assert_eq!(markdown(&rt), "one\n\n$$\nx^2\n$$\n\ntwo $y$!\n");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::End);
    write(&mut rt, "?");
    assert!(markdown(&rt).starts_with("one?\n"));
}

#[test]
fn ble033_two_dollar_signs_and_enter_begin_a_formula() {
    let mut rt = run("", SIZE, false);
    let first = key(&rt, 0);
    click(&mut rt, &first);
    write(&mut rt, "$$");
    press(&mut rt, Key::Enter);
    write(&mut rt, r"\frac{1");
    assert_eq!(
        rt.state.state.document().blocks()[0].kind,
        BlockKind::Formula
    );
    save(&mut rt, "formulas", "editor-unfinished.png", SIZE);
    assert!(says(&mut rt, "}"), "the reason why it is none yet");
    write(&mut rt, "}{2}");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    write(&mut rt, "after");
    assert_eq!(markdown(&rt), "$$\n\\frac{1}{2}\n$$\n\nafter\n");
}
