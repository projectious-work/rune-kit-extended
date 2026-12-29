//! The stories of the data grid: the blocks that could not be loaded (`grid-data-providers`).

use super::Story;
use crate::view::grid::{story_failures, story_pivot};

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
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
            build: story_failures,
        },
        Story {
            id: "grid.pivot.default",
            component: "PivotView",
            variant: "default",
            states: &["subtotals", "empty combinations"],
            feature: "data-grid",
            fixture: "three fixed rows",
            seed: 0,
            controls: &["arrow keys", "Enter", "Space", "Ctrl+C"],
            expected: &[("grid", "Pivot"), ("row-header", "North")],
            build: story_pivot,
        },
    ]
}
