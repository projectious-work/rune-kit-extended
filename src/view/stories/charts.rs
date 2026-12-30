//! The stories of charts and sparklines (`core-charts`).

use rune::El;
use rune_kit::Kit;

use super::{Story, page};
#[cfg(feature = "charts-statistical")]
use crate::view::charts::story_days;
#[cfg(feature = "charts-statistical")]
use crate::view::charts::story_delivery;
#[cfg(feature = "charts-financial")]
use crate::view::charts::story_financial;
#[cfg(feature = "charts-special")]
use crate::view::charts::story_special;
#[cfg(feature = "charts-statistical")]
use crate::view::charts::story_statistical;
use crate::view::charts::{story_chart, story_donut, story_live, story_slope, story_sparklines};
#[cfg(feature = "charts-network")]
use crate::view::charts::{story_hierarchy, story_sankey};
#[cfg(feature = "maps")]
use crate::view::map::story_map;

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
    all.extend(whole(story));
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
    #[cfg(feature = "charts-statistical")]
    all.push(Story {
        variant: "days",
        states: &["days without a value"],
        feature: "charts-statistical",
        controls: &["Tab", "Arrow keys", "T"],
        expected: &[("application", "Orders per day"), ("button", "Show table")],
        ..story("charts.calendar.days", "CalendarHeatmap", |kit| {
            page(kit, story_days(kit))
        })
    });
    #[cfg(feature = "charts-network")]
    all.extend(network(story));
    #[cfg(feature = "charts-special")]
    all.extend(special(story));
    #[cfg(feature = "maps")]
    all.push(Story {
        variant: "europe",
        states: &["values", "places", "a connection"],
        feature: "maps",
        controls: &["Tab", "Arrow keys", "N", "P", "T"],
        expected: &[
            ("application", "Sales by country"),
            ("button", "Show table"),
        ],
        ..story("maps.map.europe", "MapView", |kit| {
            page(kit, story_map(kit))
        })
    });
    all
}

/// One story of each group of special charts, made with the `story` of the other charts.
#[cfg(feature = "charts-special")]
fn special(story: impl Fn(&'static str, &'static str, fn(&Kit) -> El) -> Story) -> [Story; 9] {
    [
        Story {
            variant: "gauge",
            states: &["three bands", "target"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Use of the hall"), ("button", "Show table")],
            ..story("charts.special.gauge", "SpecialChart", |kit| {
                page(kit, story_special("gauge", kit))
            })
        },
        Story {
            variant: "violin",
            states: &["two groups"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "V", "T"],
            expected: &[("application", "Cycle time"), ("button", "Show table")],
            ..story("charts.special.violin", "SpecialChart", |kit| {
                page(kit, story_special("violin", kit))
            })
        },
        Story {
            variant: "matrix",
            states: &["two groups"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "V", "T"],
            expected: &[("application", "Tool trials"), ("button", "Steel")],
            ..story("charts.special.matrix", "SpecialChart", |kit| {
                page(kit, story_special("matrix", kit))
            })
        },
        Story {
            variant: "polar",
            states: &["sectors"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Hours of wind"), ("button", "Show table")],
            ..story("charts.special.polar", "SpecialChart", |kit| {
                page(kit, story_special("polar", kit))
            })
        },
        Story {
            variant: "ranges",
            states: &["two points", "one value missing"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Slow requests"), ("button", "Show table")],
            ..story("charts.special.ranges", "SpecialChart", |kit| {
                page(kit, story_special("ranges", kit))
            })
        },
        Story {
            variant: "functions",
            states: &["pole", "axes through zero"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "+", "-", "0", "T"],
            expected: &[("application", "Hyperbola"), ("button", "Show table")],
            ..story("charts.special.functions", "SpecialChart", |kit| {
                page(kit, story_special("functions", kit))
            })
        },
        Story {
            variant: "tally",
            states: &["one group without anything"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[
                ("application", "Vote of the board"),
                ("button", "Show table"),
            ],
            ..story("charts.special.tally", "SpecialChart", |kit| {
                page(kit, story_special("tally", kit))
            })
        },
        Story {
            variant: "lens",
            states: &["part shown larger", "color by value"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "L", "+", "-", "0", "T"],
            expected: &[("application", "Fading wave"), ("button", "Magnifier")],
            ..story("charts.special.lens", "SpecialChart", |kit| {
                page(kit, story_special("lens", kit))
            })
        },
        Story {
            variant: "pie",
            states: &["small parts beside"],
            feature: "charts-special",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Budget"), ("button", "Show table")],
            ..story("charts.special.pie", "SpecialChart", |kit| {
                page(kit, story_special("pie", kit))
            })
        },
    ]
}

/// The stories of charts that are always shown whole, made with the `story` of the other charts.
fn whole(story: impl Fn(&'static str, &'static str, fn(&Kit) -> El) -> Story) -> [Story; 2] {
    [
        Story {
            variant: "parts",
            states: &["small parts together"],
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Costs"), ("button", "Show table")],
            ..story("charts.donut.parts", "DonutChart", |kit| {
                page(kit, story_donut(kit))
            })
        },
        Story {
            variant: "lines",
            states: &["one line stands out"],
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Satisfaction"), ("button", "Show table")],
            ..story("charts.slope.lines", "SlopeChart", |kit| {
                page(kit, story_slope(kit))
            })
        },
    ]
}

/// The stories of hierarchies and flows, made with the `story` of the other charts.
#[cfg(feature = "charts-network")]
fn network(story: impl Fn(&'static str, &'static str, fn(&Kit) -> El) -> Story) -> [Story; 2] {
    [
        Story {
            variant: "treemap",
            states: &["two groups"],
            feature: "charts-network",
            controls: &["Tab", "Arrow keys", "V", "T"],
            expected: &[
                ("application", "Spending / Treemap"),
                ("button", "Sunburst"),
            ],
            ..story("charts.hierarchy.treemap", "HierarchyChart", |kit| {
                page(kit, story_hierarchy(kit))
            })
        },
        Story {
            variant: "flow",
            states: &["a node that passes on less than it gets"],
            feature: "charts-network",
            controls: &["Tab", "Arrow keys", "T"],
            expected: &[("application", "Budget flow"), ("button", "Show table")],
            ..story("charts.sankey.flow", "SankeyChart", |kit| {
                page(kit, story_sankey(kit))
            })
        },
    ]
}
