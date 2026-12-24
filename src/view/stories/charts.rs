//! The stories of charts and sparklines (`core-charts`).

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
#[cfg(feature = "charts-statistical")]
use crate::view::charts::story_delivery;
#[cfg(feature = "charts-financial")]
use crate::view::charts::story_financial;
#[cfg(feature = "charts-statistical")]
use crate::view::charts::story_statistical;
use crate::view::charts::{story_chart, story_live, story_sparklines};

fn chart(kit: &Kit) -> El {
    page(kit, story_chart(kit))
}

fn live(kit: &Kit) -> El {
    page(kit, story_live(kit))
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
    #[cfg_attr(
        not(any(feature = "charts-financial", feature = "charts-statistical")),
        allow(unused_mut)
    )]
    let mut all = vec![
        Story {
            states: &["two series", "missing value"],
            controls: &["Tab", "Arrow keys"],
            expected: &[("application", "Sales per week"), ("button", "North")],
            ..story("charts.chart.line", "ChartView", chart)
        },
        Story {
            variant: "live",
            states: &["paused", "new samples"],
            controls: &["Tab", "F"],
            expected: &[
                ("application", "Sales per week"),
                ("button", "Paused, 3 new"),
            ],
            ..story("charts.chart.live", "ChartView", live)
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
    #[cfg(feature = "charts-statistical")]
    all.push(Story {
        variant: "waterfall",
        states: &["rise and fall", "missing change"],
        feature: "charts-statistical",
        controls: &["Tab", "Arrow keys"],
        expected: &[("application", "Cash in the quarter")],
        ..story("charts.statistical.waterfall", "StatisticalChart", |kit| {
            page(kit, story_statistical(kit))
        })
    });
    #[cfg(feature = "charts-statistical")]
    all.push(Story {
        variant: "flow",
        states: &["three bands"],
        feature: "charts-statistical",
        controls: &["Tab", "Arrow keys", "T"],
        expected: &[("application", "Cumulative flow"), ("button", "Show table")],
        ..story("charts.delivery.flow", "FlowChart", |kit| {
            page(kit, story_delivery(kit))
        })
    });
    all
}
