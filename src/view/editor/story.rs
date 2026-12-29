//! What the stories of the editors show.

use rune::{El, col};
use rune_kit::Kit;

use super::{EditorLayout, MarkdownEditor, MarkdownEditorState};

/// A small document with its preview.
pub(in crate::view) fn story_markdown(kit: &Kit) -> El {
    let mut state = MarkdownEditorState::new("editor");
    let text = "# Delivery\n\nThe parts arrive on **12 May**.\n\n- Room booked\n- Papers signed\n\n> Ask Ben for the key.\n";
    let _ = state.open(text);
    state.set_layout(EditorLayout::Split);
    let mut layer = Vec::new();
    let editor = MarkdownEditor::new(|s: &MarkdownEditorState| s, |s| s)
        .still()
        .draw(&state, kit, &mut layer);
    col().w(WIDTH).h(HEIGHT).child(editor)
}

/// The size of the picture, in points.
const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 420.0;
