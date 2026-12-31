//! The story of the free canvas (`canvas`). It is a picture and takes no input.

use rune_kit::Kit;

use super::{Story, page};
use crate::view::canvas::story_canvas;

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "canvas.canvas-view.chosen",
        component: "CanvasView",
        variant: "chosen",
        states: &["shape", "arrow", "text", "chosen", "grid"],
        feature: "canvas",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[("application", "Two steps")],
        build: |kit: &Kit| page(kit, story_canvas(kit)),
    }]
}
