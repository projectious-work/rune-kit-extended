//! The story of the layer for marks (`marks@v1`).

use super::{Story, page};
use crate::view::marks::story_bar;

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "marks.tools.circle",
        component: "MarkLayer",
        variant: "circle",
        states: &["tool in use", "marks shown"],
        feature: "marks",
        fixture: "no marks",
        seed: 0,
        controls: &["Tab", "Left", "Right", "Enter"],
        expected: &[("toolbar", "Marks")],
        build: |kit| page(kit, story_bar(kit)),
    }]
}
