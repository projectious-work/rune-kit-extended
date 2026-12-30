//! The stories of formulas and structures (`chemical-notation`).

use rune::El;
use rune_kit::Kit;

use super::Story;
use crate::view::chemistry::story_chemistry;
use crate::view::tokens::measures;

fn page(kit: &Kit, content: El) -> El {
    rune::col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "chemistry.view.default",
        component: "ChemistryView",
        variant: "default",
        states: &["a reaction as a formula", "a reaction with structures"],
        feature: "chemistry",
        fixture: "made aspirin",
        seed: 0,
        controls: &["Tab", "Return"],
        expected: &[
            ("image", "CH₄ + 2 O₂ → CO₂ + 2 H₂O"),
            ("button", "Copy as text"),
        ],
        build: |kit| page(kit, story_chemistry(kit)),
    }]
}
