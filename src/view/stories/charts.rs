//! The stories of charts and sparklines (`core-charts`).

use crate::view::tokens::measures;
use rune::{El, col};
use rune_kit::Kit;

use super::Story;
#[cfg(feature = "charts-financial")]
use crate::view::charts::story_financial;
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
    #[cfg_attr(not(feature = "charts-financial"), allow(unused_mut))]
    let mut all = vec![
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
    ];
    #[cfg(feature = "charts-financial")]
    all.push(Story {
        variant: "candles",
        states: &["two panes", "missing volume"],
        feature: "charts-financial",
        controls: &["Tab", "Arrow keys"],
        expected: &[("application", "Share price"), ("button", "Average of 3")],
        ..story("charts.financial.candles", "FinancialChart", |kit| {
            page(kit, story_financial(kit))
        })
    });
    all
}
