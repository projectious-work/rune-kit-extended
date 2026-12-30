//! The page `trends`: a forecast, a plan against its result, a trend with its spread, error bars,
//! the overview of a long time with notes, charts with one zoom, and an index chart, from made-up
//! data (`band-charts@v1`, `chart-notes@v1`, `range-overview@v1`).

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, BandSample, ChartSpec, Mark, Series, Trend,
};
use rune_kit_extended::model::plot::{Sample, Window};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartGroup, ChartNote, ChartState, ChartView, IndexChart, IndexState, NoteMode,
};

use super::patterns::words;
use super::{Gallery, export, space};

const HEIGHT: f32 = 380.0;
/// With the strip of the overview below the plot.
const TALL: f32 = 460.0;
/// Of each of two charts, one above the other.
const HALF: f32 = 220.0;
/// 2026-01-01 UTC in milliseconds.
const START_MS: f64 = 1_767_225_600_000.0;
const DAY_MS: f64 = 86_400_000.0;

/// The charts of the page.
pub struct Trends {
    /// The forecast, the revenue, the requests, the measurements and the visits of a long time.
    charts: [ChartState; 5],
    group: ChartGroup,
    index: IndexState,
}

fn on_days(title: &str, y: &str) -> ChartSpec {
    ChartSpec::new(
        title,
        AxisSpec::new("Day", AxisKind::Time),
        AxisSpec::new(y, AxisKind::Linear),
    )
}

fn days(count: u32, f: impl Fn(u32) -> Option<f64>) -> Vec<Sample> {
    (0..count).map(|i| Sample { x: day(i), y: f(i) }).collect()
}

fn day(i: u32) -> f64 {
    START_MS + f64::from(i) * DAY_MS
}

fn line(title: &str, samples: Vec<Sample>) -> Series {
    Series::new(Id::new(title), title, Mark::Line, samples)
}

fn forecast() -> ChartSpec {
    let mean = |i: u32| 60.0 + f64::from(i) * 0.7 + 6.0 * (f64::from(i) / 5.0).sin();
    let likely: Vec<BandSample> = (30..50)
        .map(|i| {
            let wide = f64::from(i - 30) * 0.9;
            BandSample {
                x: day(i),
                range: Some(((mean(i) - wide).round(), (mean(i) + wide).round())),
            }
        })
        .collect();
    on_days("Orders with forecast", "Orders")
        .series(line("Orders", days(50, |i| Some(mean(i).round()))))
        .series(
            Series::band(Id::new("likely"), "Likely range", &likely)
                .colored_like(Id::new("Orders")),
        )
}

fn revenue() -> ChartSpec {
    let plan = |i: u32| 20.0 + f64::from(i);
    let actual = |i: u32| (plan(i) + 7.0 * (f64::from(i) / 6.0).sin()).round();
    on_days("Revenue against plan", "Thousand euros")
        .series(line("Plan", days(40, |i| Some(plan(i)))))
        .series(line("Actual", days(40, |i| Some(actual(i)))))
        .difference(Id::new("Actual"), Id::new("Plan"))
}

fn requests() -> Result<ChartSpec, ModelError> {
    let noise = |i: u32| (f64::from(i) * 0.618_034).fract() * 14.0;
    let values = days(90, |i| Some((40.0 + f64::from(i) * 0.5 + noise(i)).round()));
    let requests = line("Requests", values);
    let trend = Series::trend(Id::new("trend"), "Trend", &requests, Trend::Linear)?;
    let mean = Series::trend(
        Id::new("mean"),
        "Mean of 14 days",
        &requests,
        Trend::Average(14),
    )?;
    let spread = Series::deviation(Id::new("spread"), "Two deviations", &requests, 14, 2.0)?;
    Ok(on_days("Requests with mean and trend", "Requests")
        .series(requests)
        .series(mean)
        .series(trend)
        .series(spread))
}

fn measured() -> ChartSpec {
    let values = [12.0, 18.0, 15.0, 22.0];
    let names = ["1.0", "1.1", "1.2", "2.0"].map(str::to_owned);
    let samples: Vec<Sample> = (0..)
        .zip(values)
        .map(|(i, y)| Sample {
            x: f64::from(i),
            y: Some(y),
        })
        .collect();
    let mean = Series::new(Id::new("mean"), "Mean", Mark::Bars, samples)
        .errors(values.map(|v| Some((v - 2.0 - v / 10.0, v + 3.0))));
    ChartSpec::new(
        "Response time with its spread",
        AxisSpec::new("Version", AxisKind::Categories(names.into())),
        AxisSpec::new("Milliseconds", AxisKind::Linear),
    )
    .series(mean)
}

fn visits() -> Result<ChartState, ModelError> {
    let value = |i: u32| {
        let t = f64::from(i);
        Some((60.0 + 18.0 * (t / 57.0).sin() + 6.0 * (t / 2.3).sin()).round())
    };
    let spec = on_days("Visits per day", "Thousand").series(line("Visits", days(730, value)));
    let mut state = ChartState::new("trends-visits", spec)?;
    state.set_overview(true);
    state
        .plot_mut()
        .set_x_window(Window::new(day(300), day(420))?);
    let note = |id: &str, at, text: &str| ChartNote {
        id: Id::new(id),
        series: Id::new("Visits"),
        x: day(at),
        text: text.to_owned(),
    };
    state.set_notes(vec![
        note("campaign", 330, "The newsletter went to all customers."),
        note("outage", 391, "Two hours without a connection."),
    ])?;
    Ok(state)
}

fn linked() -> Result<ChartGroup, ModelError> {
    let one = |key: &str, title: &str, unit: &str, height: f64, pace: f64| {
        let value = |i: u32| Some((height * (1.5 + (f64::from(i) / pace).sin())).round());
        let samples = days(90, value);
        let area = Series::new(Id::new(title), title, Mark::Area, samples);
        ChartState::new(key, on_days(title, unit).series(area))
    };
    ChartGroup::new(vec![
        one("trends-load", "Processor load", "Percent", 38.0, 9.0)?,
        one("trends-memory", "Memory", "Gigabytes", 12.0, 14.0)?,
    ])
}

fn courses() -> ChartSpec {
    let course = |title: &str, base: f64, slope: f64| {
        let value = move |i: u32| {
            let t = f64::from(i);
            Some(base * (1.0 + slope * t / 100.0 + 0.04 * (t / 7.0 + base).sin()))
        };
        line(title, days(120, value))
    };
    on_days("Growth since the start", "Change")
        .series(course("North", 40.0, 0.3))
        .series(course("South", 900.0, 0.1))
        .series(course("West", 7.0, -0.12))
}

impl Trends {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Trends> {
        let all = || -> Result<[ChartState; 5], ModelError> {
            Ok([
                ChartState::new("trends-forecast", forecast())?,
                ChartState::new("trends-revenue", revenue())?,
                ChartState::new("trends-requests", requests()?)?,
                ChartState::new("trends-measured", measured())?,
                visits()?,
            ])
        };
        Some(Trends {
            charts: all().ok()?,
            group: linked().ok()?,
            index: IndexState::new("trends-index", courses(), day(30), "Start").ok()?,
        })
    }
}

/// The state of the page. The page asks only while the charts are there.
fn own(g: &Gallery) -> &Trends {
    g.trends.as_deref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Trends {
    g.trends.as_deref_mut().unwrap_or_else(|| unreachable!())
}

fn framed(k: &Kit, lead: &str, height: f32, chart: El) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(height).self_stretch().child(chart))
}

/// The forecast (0), the revenue (1), the requests (2), the measurements (3) or the visits (4).
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.trends.is_none() {
        return col();
    }
    let lead = [
        "The further ahead, the wider the range in which the orders are likely to be.",
        "Green is above the plan, red below it.",
        "The mean follows the requests, the trend is one straight line through all of them.",
        "The lines on the bars reach from the fastest to the slowest answers.",
        "Drag the window in the strip below. A press on the sign with the plus adds a note.",
    ][N];
    let mut chart = ChartView::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N]);
    let height = if N == 4 {
        chart = chart.notes(NoteMode::Edit);
        TALL
    } else {
        HEIGHT
    };
    let chart = chart.build(state, k);
    let key = format!("trends/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    framed(k, lead, height, chart)
}

/// Two charts with one zoom.
pub fn linked_charts(state: &Gallery, k: &Kit) -> El {
    if state.trends.is_none() {
        return col();
    }
    let one = |at: usize| {
        let chart = ChartGroup::view(|g| &own(g).group, |g| &mut own_mut(g).group, at);
        let chart = chart.legend(false).build(state, k);
        let key = format!("trends/linked/{at}");
        let chart = export::on(state, k, &key, move |g| &own(g).group.charts()[at], chart);
        row().h(HALF).self_stretch().child(chart)
    };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(
            k,
            "Zoom, move or point in one of them, and the other follows.",
        ))
        .child(one(0))
        .child(one(1))
}

/// The growth since a day that the user moves.
pub fn index(state: &Gallery, k: &Kit) -> El {
    if state.trends.is_none() {
        return col();
    }
    let chart = IndexChart::new(|g| &own(g).index, |g| &mut own_mut(g).index).build(state, k);
    let lead = "Press on a day, and every line is compared with its own value on that day.";
    let chart = export::on(state, k, "trends/index", |g| &own(g).index, chart);
    framed(k, lead, HEIGHT, chart)
}
