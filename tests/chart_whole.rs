//! The donut, the slope chart and the calendar without a window (`point-charts@v1`,
//! `calendar-heatmap@v1`). It also writes pictures to `target/gallery/chart-whole/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

mod chart_support;

use chart_support::{App, Stage, axis, cat, id, points, series};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{AxisKind, ChartSpec, Mark, SharePart};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{
    Change, ChartState, ChartView, DonutChart, DonutEvent, DonutState, SlopeChart, SlopeEvent,
    SlopeState,
};

type Donut = Stage<DonutState, DonutEvent>;
type Slope = Stage<SlopeState, SlopeEvent>;

fn parts() -> Vec<SharePart> {
    [
        ("Staff", 412.0),
        ("Rent and energy", 138.0),
        ("Software", 74.0),
        ("Travel", 41.0),
        ("Marketing and events", 96.0),
        ("Training", 18.0),
        ("Insurance", 12.0),
        ("Postage", 3.0),
    ]
    .iter()
    .map(|&(name, value)| SharePart::new(id(name), name, value))
    .collect()
}

fn donut(parts: Vec<SharePart>) -> Donut {
    let state = DonutState::new("donut", "Costs in 2026, thousand euros", parts).unwrap();
    Stage::new(state, |s, kit| {
        DonutChart::new(|s: &App<DonutState, DonutEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn changes() -> Vec<Change> {
    let all = [
        ("Hamburg", 62.0, 81.0, true),
        ("Berlin", 71.0, 74.0, false),
        ("München", 78.0, 77.0, false),
        ("Köln", 55.0, 58.0, false),
        ("Frankfurt am Main", 69.0, 51.0, true),
        ("Leipzig", 48.0, 60.0, false),
        ("Bremen", 57.0, 57.0, false),
    ];
    all.iter()
        .map(|&(name, before, after, marked)| {
            let change = Change::new(id(name), name, before, after);
            if marked { change.marked() } else { change }
        })
        .collect()
}

fn slope() -> Slope {
    let times = ["2024".to_owned(), "2026".to_owned()];
    let state = SlopeState::new("slope", "Satisfaction by city", times, changes()).unwrap();
    Stage::new(state, |s, kit| {
        SlopeChart::new(|s: &App<SlopeState, SlopeEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn dots() -> Stage<ChartState, ()> {
    let names = ["Support", "Sales", "Product", "Finance"];
    let spec = ChartSpec::new(
        "Working hours before and after",
        axis("Team", cat(&names)),
        axis("Hours per week", AxisKind::Linear),
    )
    .series(series("before", Mark::Points, points(&[41.0, 44.0, 39.0, 38.0])))
    .series(series("after", Mark::Points, points(&[37.0, 39.0, 38.5, 40.0])))
    .horizontal()
    .connected();
    Stage::new(ChartState::new("dots", spec).unwrap(), |s, kit| {
        ChartView::new(|s: &App<ChartState, ()>| &s.chart, |s| &mut s.chart).build(s, kit)
    })
}

#[test]
fn pictures() {
    donut(parts()).save("chart-whole", "donut");
    donut(parts()[..3].to_vec()).save("chart-whole", "donut-few");
    donut(Vec::new()).save("chart-whole", "donut-empty");
    slope().save("chart-whole", "slope");
    dots().save("chart-whole", "dots");
}
