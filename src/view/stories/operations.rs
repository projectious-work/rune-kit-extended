//! The stories of the log view and the resource catalog (`log-view@v1`, `resource-catalog@v1`).

use rune::El;
use rune_kit::Kit;

use super::Story;
use crate::view::operations::{story_catalog, story_log};
use crate::view::tokens::measures;

fn page(kit: &Kit, content: El) -> El {
    rune::col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

fn log(kit: &Kit) -> El {
    page(kit, story_log(kit))
}

fn catalog(kit: &Kit) -> El {
    page(kit, story_catalog(kit))
}

const fn story(
    id: &'static str,
    component: &'static str,
    variant: &'static str,
    build: fn(&Kit) -> El,
) -> Story {
    Story {
        id,
        component,
        variant,
        states: &[],
        feature: "operations",
        fixture: "fixed texts",
        seed: 0,
        controls: &["Arrows", "Home", "End", "Enter", "Escape"],
        expected: &[],
        build,
    }
}

pub(super) fn stories() -> Vec<Story> {
    vec![
        Story {
            states: &["line selected", "warning", "error"],
            expected: &[("list-box", "Log"), ("button", "Copy")],
            ..story("operations.log.selected", "LogView", "selected", log)
        },
        Story {
            states: &["healthy", "degraded", "use critical"],
            expected: &[("list-box", "Resources"), ("group", "Resources by state")],
            ..story(
                "operations.catalog.mixed",
                "ResourceCatalog",
                "mixed",
                catalog,
            )
        },
    ]
}
