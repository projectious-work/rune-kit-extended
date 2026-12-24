//! The statistical charts of the page `charts`, from computed data (`statistical-charts@v1`).

use rune::{El, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Binning, BoxGroup, ColorScale, HeatAxis, HeatCell, HeatData, Heatmap, ParetoItem, StatSpec,
    WaterfallKind, WaterfallStep,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{StatisticalChart, StatisticalState};

use super::Gallery;

const HEIGHT: f32 = 380.0;
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const REGIONS: [&str; 4] = ["North", "South", "West", "East"];

/// Histogram, box plot, heatmap, waterfall and Pareto chart.
pub type Statistics = [StatisticalState; 5];

/// A part of 1 that looks random and is the same on every run.
fn noise(i: u32, factor: f64) -> f64 {
    (f64::from(i + 1) * factor).fract()
}

/// The answer time of one request: a hump with a long tail to the right.
fn answer(i: u32) -> f64 {
    let sum = noise(i, 0.618_034) + noise(i, 0.754_878) + noise(i, 0.569_84);
    let tail = noise(i, 0.414_214).powi(8) * 160.0;
    (40.0 + sum * 60.0 + tail).round()
}

fn histogram() -> StatSpec {
    let answers = (0..600).map(|i| (i % 151 != 0).then(|| answer(i)));
    let binning = Binning::Width {
        width: 20.0,
        origin: 0.0,
    };
    StatSpec::histogram("Answer times", answers.collect::<Vec<_>>(), binning)
        .x_title("Milliseconds")
        .y_title("Requests")
}

fn boxes() -> StatSpec {
    let groups = (0_u32..).zip(REGIONS).map(|(at, name)| {
        let days = (0..60).map(|i| {
            let i = at * 100 + i;
            let late = if i % 29 == 0 { 9.0 } else { 0.0 };
            let days = 2.0 + f64::from(at) + noise(i, 0.618_034) * 4.0 + late;
            Some((days * 10.0).round() / 10.0)
        });
        BoxGroup::new(Id::new(name), name, days.collect::<Vec<_>>())
    });
    StatSpec::box_plot("Delivery days by region", groups.collect()).y_title("Days")
}

fn heatmap() -> StatSpec {
    let cells = (0..REGIONS.len()).flat_map(|row| {
        (0..DAYS.len()).map(move |column| {
            let at = u32::try_from(row * 7 + column).unwrap_or_default();
            // The west is closed on Sundays.
            let open = (row, column) != (2, 6);
            HeatCell {
                column,
                row,
                value: open.then(|| (noise(at, 0.618_034) * 40.0 - 18.0).round()),
            }
        })
    });
    let names = |names: &[&str]| HeatAxis::Categories(names.iter().map(|&n| n.into()).collect());
    let map = Heatmap {
        columns: names(&DAYS),
        rows: names(&REGIONS),
        data: HeatData::Values(cells.collect()),
        scale: ColorScale::Diverging { middle: 0.0 },
    };
    StatSpec::heatmap("Orders against plan, in percent", map)
        .x_title("Day")
        .y_title("Region")
}

fn waterfall() -> StatSpec {
    let change = |value| WaterfallKind::Change(Some(value));
    let steps = [
        ("Start", WaterfallKind::Start(120.0)),
        ("Sales", change(80.0)),
        ("Service", change(15.0)),
        ("Income", WaterfallKind::Subtotal),
        ("Wages", change(-45.0)),
        ("Rent", change(-20.0)),
        ("Insurance", WaterfallKind::Change(None)),
        ("Tax", change(-10.0)),
        ("End", WaterfallKind::End),
    ];
    let steps = steps.map(|(title, kind)| WaterfallStep::new(title, kind));
    StatSpec::waterfall("Cash in the quarter", steps.into()).y_title("Thousand euros")
}

fn pareto() -> StatSpec {
    let causes = [
        ("Late", Some(48.0)),
        ("Damaged", Some(22.0)),
        ("Not stated", None),
        ("Wrong item", Some(65.0)),
        ("Price", Some(9.0)),
        ("Other", Some(6.0)),
    ];
    let items = causes.map(|(title, count)| ParetoItem::new(title, count));
    StatSpec::pareto("Complaints by cause", items.into()).y_title("Complaints")
}

/// The charts as the page first shows them.
pub fn statistics() -> Result<Statistics, ModelError> {
    Ok([
        StatisticalState::new("stat-histogram", histogram())?,
        StatisticalState::new("stat-boxes", boxes())?,
        StatisticalState::new("stat-heatmap", heatmap())?,
        StatisticalState::new("stat-waterfall", waterfall())?,
        StatisticalState::new("stat-pareto", pareto())?,
    ])
}

/// The chart at `N`. The page asks only while the charts are there.
fn get<const N: usize>(g: &Gallery) -> &StatisticalState {
    let charts = g.charts.as_ref().unwrap_or_else(|| unreachable!());
    &charts.statistics[N]
}

fn get_mut<const N: usize>(g: &mut Gallery) -> &mut StatisticalState {
    let charts = g.charts.as_mut().unwrap_or_else(|| unreachable!());
    &mut charts.statistics[N]
}

fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = StatisticalChart::new(get::<N>, get_mut::<N>);
    col().h(HEIGHT).self_stretch().child(chart.build(state, k))
}

/// Every chart, one below the other.
pub fn view(state: &Gallery, k: &Kit) -> [El; 5] {
    [
        chart::<0>(state, k),
        chart::<1>(state, k),
        chart::<2>(state, k),
        chart::<3>(state, k),
        chart::<4>(state, k),
    ]
}
