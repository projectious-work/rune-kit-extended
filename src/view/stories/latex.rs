//! The story of the editor for LaTeX (`latex-workbench@v1`).

use super::{Story, page};
use crate::view::latex::story_editor;

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "latex.editor.problems",
        component: "LatexEditor",
        variant: "problems",
        states: &[
            "error at a line",
            "formula at the caret",
            "list of problems",
        ],
        feature: "latex",
        fixture: "a fixed source",
        seed: 0,
        controls: &["Cmd+Enter", "Ctrl+Space", "Tab"],
        expected: &[("button", "Error: Undefined control sequence. Line 3")],
        build: |kit| page(kit, story_editor(kit)),
    }]
}
