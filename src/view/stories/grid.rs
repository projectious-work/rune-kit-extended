//! The stories of the data grid: the blocks that could not be loaded (`grid-data-providers`).

use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::model::grid::{BlockError, FailureReason, LoadFailure};
use crate::view::grid::LoadFailures;
use crate::view::tokens::measures;

fn failures(kit: &Kit) -> El {
    let failed = |first, reason| LoadFailure {
        first,
        count: 100,
        reason,
    };
    let all = vec![
        failed(100, FailureReason::Host("the server did not answer".into())),
        failed(200, FailureReason::Refused(BlockError::TooManyRows)),
    ];
    col()
        .w(400.0)
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .children(LoadFailures::new("orders", all).build(kit))
}

pub(super) fn stories() -> Vec<Story> {
    vec![Story {
        id: "grid.failures.two",
        component: "LoadFailures",
        variant: "two",
        states: &["no answer", "answer refused"],
        feature: "data-grid",
        fixture: "fixed texts",
        seed: 0,
        controls: &["Tab", "Enter", "Space"],
        expected: &[(
            "button",
            "Try again: Rows 101 to 200 could not be loaded: the server did not answer",
        )],
        build: failures,
    }]
}
