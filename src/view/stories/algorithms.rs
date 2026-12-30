//! The story of an algorithm in pseudocode (`algorithms@v1`).

use rune::El;
use rune_kit::Kit;

use super::Story;
use crate::view::algorithm::story_algorithm;
use crate::view::tokens::measures;

fn page(kit: &Kit) -> El {
    rune::col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(story_algorithm(kit))
}

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "algorithms.pseudocode.current",
        component: "AlgorithmView",
        variant: "current",
        states: &["line marked", "remark"],
        feature: "algorithms",
        fixture: "Euclid's algorithm",
        seed: 0,
        controls: &[],
        expected: &[
            ("list", "Greatest common divisor"),
            ("list-item", "Line 4, return a"),
        ],
        build: page,
    }]
}
