//! The page `charts`: four charts and a row of sparklines from data that is computed, not
//! measured (`core-charts@v1`).

use super::{Gallery, space};
use rune::{El, col, row, text};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Reference, Series};
use rune_kit_extended::model::plot::{Along, Sample};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{Chart, ChartState, Sparkline};

/// 2025-01-01 UTC in milliseconds.
const START_MS: f64 = 1_735_689_600_000.0;
const DAY_MS: f64 = 86_400_000.0;
const DAYS: u32 = 730;
const CHART_HEIGHT: f32 = 380.0;

/// The charts of the page.
#[derive(Debug)]
pub struct Charts {
    /// Daily, by region, points and logarithmic.
    states: [ChartState; 4],
}

/// A value of a smooth, made-up curve with a weekly rhythm.
fn wave(i: u32, base: f64, swing: f64) -> f64 {
    let day = f64::from(i);
    let value = base + swing * (day / 58.0).sin() + swing / 4.0 * (day / 1.1).sin() + day / 16.0;
    (value * 10.0).round() / 10.0
}

fn days(f: impl Fn(u32) -> Option<f64>) -> Vec<Sample> {
    (0..DAYS)
        .map(|i| Sample {
            x: START_MS + f64::from(i) * DAY_MS,
            y: f(i),
        })
        .collect()
}

fn at(values: &[f64]) -> Vec<Sample> {
    (0..)
        .zip(values)
        .map(|(i, &y)| Sample {
            x: f64::from(i),
            y: Some(y),
        })
        .collect()
}

fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

fn daily() -> Result<ChartState, ModelError> {
    let gap = |i| (300..330).contains(&i);
    let revenue = days(|i| (!gap(i)).then(|| wave(i, 120.0, 40.0)));
    let costs = days(|i| Some(wave(i, 80.0, 18.0)));
    let spec = ChartSpec::new(
        "Revenue and costs per day",
        axis("Day", AxisKind::Time),
        axis("Thousand euros", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("revenue"),
        "Revenue",
        Mark::Area,
        revenue,
    ))
    .series(Series::new(Id::new("costs"), "Costs", Mark::Line, costs))
    .reference(Reference {
        id: Id::new("target"),
        label: "Target".into(),
        along: Along::Y,
        from: 180.0,
        to: 180.0,
    });
    ChartState::new("chart-daily", spec)
}

fn regions() -> Result<ChartState, ModelError> {
    let names: Vec<String> = ["North", "South", "West", "East"].map(Into::into).into();
    let spec = ChartSpec::new(
        "Orders by region",
        axis("Region", AxisKind::Categories(names.into())),
        axis("Orders", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("y2025"),
        "2025",
        Mark::Bars,
        at(&[420.0, 310.0, 280.0, 190.0]),
    ))
    .series(Series::new(
        Id::new("y2026"),
        "2026",
        Mark::Bars,
        at(&[470.0, 290.0, 350.0, 260.0]),
    ));
    ChartState::new("chart-regions", spec)
}

/// Points in a fixed scatter: the parts of a multiple of the golden ratio look random.
fn scatter(count: u32, shift: f64) -> Vec<Sample> {
    (1..=count)
        .map(|i| {
            let x = (f64::from(i) * 0.618_034 + shift).fract() * 90.0 + 5.0;
            let noise = (f64::from(i) * 0.754_878 + shift).fract() * 30.0;
            Sample {
                x: (x * 10.0).round() / 10.0,
                y: Some(((x * 0.8 + noise + shift * 40.0) * 10.0).round() / 10.0),
            }
        })
        .collect()
}

fn points() -> Result<ChartState, ModelError> {
    let spec = ChartSpec::new(
        "Delivery time by distance",
        axis("Distance in km", AxisKind::Linear),
        axis("Minutes", AxisKind::Linear),
    )
    .series(Series::new(
        Id::new("bike"),
        "Bike",
        Mark::Points,
        scatter(40, 0.3),
    ))
    .series(Series::new(
        Id::new("van"),
        "Van",
        Mark::Points,
        scatter(40, 0.0),
    ));
    ChartState::new("chart-points", spec)
}

fn growth() -> Result<ChartState, ModelError> {
    let curve = |base: f64, rate: f64| {
        (0..48)
            .map(|i| {
                let month = f64::from(i);
                let y = base * (month * rate).exp() * (1.0 + 0.2 * (month / 2.0).sin());
                Sample {
                    x: month,
                    y: Some(y.round().max(1.0)),
                }
            })
            .collect::<Vec<_>>()
    };
    let spec = ChartSpec::new(
        "Requests and errors (logarithmic)",
        axis("Month", AxisKind::Linear),
        axis("Count", AxisKind::Log),
    )
    .series(Series::new(
        Id::new("requests"),
        "Requests",
        Mark::Line,
        curve(900.0, 0.14),
    ))
    .series(Series::new(
        Id::new("errors"),
        "Errors",
        Mark::Step,
        curve(4.0, 0.07),
    ));
    ChartState::new("chart-growth", spec)
}

impl Charts {
    /// The charts as the page first shows them. Their data are fixed; an error would be one of
    /// this file, which the tests of the page would show.
    pub fn new() -> Option<Charts> {
        let states = [daily(), regions(), points(), growth()];
        let states: Vec<ChartState> = states.into_iter().collect::<Result<_, _>>().ok()?;
        states.try_into().ok().map(|states| Charts { states })
    }
}

/// The chart at `N` of the page. The page asks only while the charts are there.
fn get<const N: usize>(g: &Gallery) -> &ChartState {
    &g.charts.as_ref().unwrap_or_else(|| unreachable!()).states[N]
}

fn get_mut<const N: usize>(g: &mut Gallery) -> &mut ChartState {
    &mut g.charts.as_mut().unwrap_or_else(|| unreachable!()).states[N]
}

fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    col()
        .h(CHART_HEIGHT)
        .self_stretch()
        .child(Chart::new(get::<N>, get_mut::<N>).build(state, k))
}

fn sparklines(k: &Kit) -> El {
    let entries = [
        ("Visits", Mark::Line, 60.0),
        ("Sign-ups", Mark::Area, 30.0),
        ("Tickets", Mark::Bars, 12.0),
        ("Response time", Mark::Step, 8.0),
    ];
    let entries = entries.into_iter().map(|(name, mark, base)| {
        let samples: Vec<Sample> = (0..30)
            .map(|i| Sample {
                x: f64::from(i),
                y: (i != 11).then(|| wave(i * 9, base, base / 2.0)),
            })
            .collect();
        let line = Sparkline::new(name, samples)
            .mark(mark)
            .mark_last(true)
            .build(k);
        col()
            .w(180.0)
            .gap(space::XS)
            .child(text(name).font(k.ty.small).color(k.c.text_muted))
            .child(col().h(40.0).self_stretch().child(line))
    });
    row()
        .flex_wrap()
        .gap(space::L)
        .children(entries.collect::<Vec<_>>())
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let mut page = col().gap(space::L).self_stretch().child(sparklines(k));
    if state.charts.is_some() {
        page = page.children([
            chart::<0>(state, k),
            chart::<1>(state, k),
            chart::<2>(state, k),
            chart::<3>(state, k),
        ]);
    }
    page
}
