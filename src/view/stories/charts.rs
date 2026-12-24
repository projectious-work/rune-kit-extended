//! The stories of charts and sparklines (`core-charts`).

use crate::view::tokens::measures;
use rune::{El, col};
use rune_kit::Kit;

use super::Story;
use crate::view::charts::{story_chart, story_sparklines};

fn page(kit: &Kit, content: El) -> El {
    col()
        .padding(measures(kit).space.page)
        .fill(kit.c.bg_base)
        .child(content)
}

fn chart(kit: &Kit) -> El {
    page(kit, story_chart(kit))
}

fn sparkline(kit: &Kit) -> El {
    page(kit, story_sparklines(kit))
}

pub(super) fn stories() -> Vec<Story> {
    let story = |id, component, build: fn(&Kit) -> El| Story {
        id,
        component,
        variant: "line",
        states: &["data"],
        feature: "charts-core",
        fixture: "fixed values",
        seed: 0,
        controls: &[],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["two series", "missing value"],
            controls: &["Tab", "Arrow keys"],
            expected: &[("application", "Sales per week"), ("button", "North")],
            ..story("charts.chart.line", "Chart", chart)
        },
        Story {
            expected: &[("image", "Line"), ("image", "Bars")],
            ..story("charts.sparkline.line", "Sparkline", sparkline)
        },
    ]
}
