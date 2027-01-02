//! `edit-beside@v2`, the numbers in the source of `MarkdownEditor` (`EDB-074`), journey EJ5.4.

use rune_kit_extended::rune::{Cx, El, Key, Runtime, clipboard, col};
use rune_kit_extended::view::editor::{EditorLayout, MarkdownEditor, MarkdownEditorState};

use crate::common::{command, light, page, tab_into, window};
use crate::edit_beside_lines::aligned;
use crate::edit_beside_text::input;
use crate::support::{nodes, press, settle};

struct App {
    editor: MarkdownEditorState,
    width: f32,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let body = MarkdownEditor::new(|app: &App| &app.editor, |app: &mut App| &mut app.editor).build(
        app,
        &light(),
        &mut layer,
    );
    page(col().w(app.width).h(500.0).child(body), layer)
}

fn show(text: &str, width: f32) -> Runtime<App> {
    let mut editor = MarkdownEditorState::new("m");
    editor.open(text).unwrap();
    editor.set_layout(EditorLayout::Write);
    window(App { editor, width }, view, (900.0, 600.0))
}

fn numbers(rt: &Runtime<App>) -> Vec<usize> {
    let all = aligned(rt, "m/source", rt.state.editor.text());
    all.into_iter().map(|(number, _)| number).collect()
}

/// `EDB-070` and `EDB-071` for a document: long and empty lines, a change and another width.
#[test]
fn edb074_the_source_of_a_document_has_numbers() {
    let long = "several words ".repeat(14);
    let text = format!("# Title\n\n{long}\n\n- one\n");
    let mut rt = show(&text, 700.0);
    assert_eq!(numbers(&rt), [1, 2, 3, 4, 5, 6]);
    rt.state.width = 380.0;
    settle(&mut rt);
    assert_eq!(numbers(&rt), [1, 2, 3, 4, 5, 6]);
    tab_into(&mut rt, "m/source");
    rt.state.editor.select(0..0);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(rt.state.editor.text().starts_with("\n# Title"));
    assert_eq!(numbers(&rt), [1, 2, 3, 4, 5, 6, 7]);
}

/// `EDB-071` for a document: an empty one, and one that scrolls.
#[test]
fn edb074_numbers_of_a_document_scroll() {
    assert_eq!(numbers(&show("", 700.0)), [1]);
    let mut rt = show(&"line\n\n".repeat(60), 700.0);
    let field = input(&rt, "m/source");
    let all = rt.elements();
    let [left, top, width, height] = all.iter().find(|e| e.path == field).unwrap().visible;
    let first = numbers(&rt)[0];
    assert_eq!(first, 1);
    let mut furthest = 1;
    for way in [150.0, 133.0, -40.0, -390.0, -133.0] {
        rt.wheel(left + width / 2.0, top + height / 2.0, way);
        settle(&mut rt);
        furthest = furthest.max(numbers(&rt)[0]);
    }
    assert!(furthest > 1, "the source scrolls");
}

/// `EDB-073` for a document: what is copied and what a screen reader gets has no numbers.
#[test]
fn edb074_numbers_of_a_document_are_no_text() {
    let text = "one\n\ntwo";
    let mut rt = show(text, 700.0);
    let board = clipboard::memory();
    rt.use_clipboard(&board);
    tab_into(&mut rt, "m/source");
    command(&mut rt, 'a');
    command(&mut rt, 'c');
    let copied = board.content().map(|c| c.text().to_owned());
    assert_eq!(copied.as_deref(), Some(text));
    for node in nodes(&mut rt) {
        let name = node["name"].as_str().unwrap_or("").trim().to_owned();
        let lines: Vec<_> = name.split_whitespace().collect();
        assert_ne!(lines, ["1", "2", "3"], "{node:#?}");
    }
}
