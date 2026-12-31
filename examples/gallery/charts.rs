//! The sparklines, the price chart and four core charts, from data that is computed,
//! not measured (`core-charts@v2`, `financial-charts@v1`).

use super::statistics::{self, Statistics};
use super::{Gallery, export, layout, space};
use rune::{El, Tx, col, row, text};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Average, AxisKind, AxisSpec, ChartSpec, FinancialSpec, Mark, Overlay, Period, Reference, Series,
};
use rune_kit_extended::model::export::{Sheet, SheetCell, SheetColumn};
use rune_kit_extended::model::grid::{CellValue, ColumnSpec, Editor, EntryTable};
use rune_kit_extended::model::plot::{Along, Candle, Sample};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, ChartView, FinancialChart, FinancialState, Sparkline, SparklineData,
};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

/// 2025-01-01 UTC in milliseconds.
const START_MS: f64 = 1_735_689_600_000.0;
const DAY_MS: f64 = 86_400_000.0;
const DAYS: u32 = 730;
const CHART_HEIGHT: f32 = 380.0;
/// Two panes stand in it.
const PRICE_HEIGHT: f32 = 560.0;

/// The charts of the page.
#[derive(Debug)]
pub struct Charts {
    /// Daily, by region, points and logarithmic.
    states: [ChartState; 4],
    /// The table beside the chart by region.
    values: EntryState,
    prices: FinancialState,
    pub(super) statistics: Statistics,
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

/// The years of the chart by region, which are the columns of its table.
const YEARS: [(&str, &str); 2] = [("y2025", "2025"), ("y2026", "2026")];

/// The values of the chart by region, which the user can change.
fn region_values() -> Result<EntryState, ModelError> {
    let column = |id: &str, title: &str, width, editor| ColumnSpec {
        id: Id::new(id),
        title: title.into(),
        width,
        editor: Some(editor),
        aggregate: None,
    };
    let mut columns = vec![column("region", "Region", 130.0, Editor::Text)];
    columns.extend(YEARS.map(|(id, title)| column(id, title, 80.0, Editor::Decimal)));
    let table = EntryTable::read(
        columns,
        &[
            &["North", "420", "470"],
            &["South", "310", "290"],
            &["West", "280", "350"],
            &["East", "190", "260"],
        ],
    )?;
    Ok(EntryState::new("chart-regions-values", table))
}

fn regions(values: &EntryTable) -> Result<ChartSpec, ModelError> {
    let name = |cells: &[CellValue]| match cells.first() {
        Some(CellValue::Text(name)) => name.clone(),
        _ => String::new(),
    };
    let names: Vec<String> = values.rows().map(name).collect();
    let mut spec = ChartSpec::new(
        "Orders by region",
        axis("Region", AxisKind::Categories(names.into())),
        axis("Orders", AxisKind::Linear),
    );
    for (id, title) in YEARS {
        let id = Id::new(id);
        let samples = (0..).zip(values.numbers(&id).unwrap_or_default());
        let samples = samples.map(|(i, y)| Sample { x: f64::from(i), y });
        let samples: Vec<_> = samples.collect();
        spec = spec.series(Series::new(id, title, Mark::Bars, samples));
    }
    Ok(spec)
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

/// Weekdays of a made-up share; one day's volume is missing.
fn prices() -> Result<FinancialState, ModelError> {
    // 2025-01-01 is a Wednesday.
    let weekdays = (0..365_u32).filter(|day| !matches!(day % 7, 3 | 4));
    let mut close = 100.0;
    let periods: Vec<Period> = weekdays
        .map(|day| {
            let noise = |factor: f64| (f64::from(day + 1) * factor).fract();
            let open = close;
            let step = (f64::from(day) / 40.0).sin() * 0.6 + (noise(0.618_034) - 0.48) * 4.0;
            close = ((open + step) * 100.0).round() / 100.0;
            let wick = |factor| (noise(factor) * 150.0).round() / 100.0;
            let candle = Candle {
                #[allow(clippy::cast_possible_truncation)] // Whole milliseconds.
                t_ms: (START_MS + f64::from(day) * DAY_MS) as i64,
                open,
                high: open.max(close) + wick(0.754_878),
                low: open.min(close) - wick(0.569_84),
                close,
            };
            let volume = (day != 342).then(|| (400.0 + noise(0.414_214) * 900.0).round());
            Period { candle, volume }
        })
        .collect();
    let average = |id: &str, title: &str, average| Overlay::new(Id::new(id), title, average);
    let spec = FinancialSpec::new("Made-up share price", periods)
        .overlay(average("sma", "SMA 20", Average::Simple(20)))
        .overlay(average("ema", "EMA 50", Average::Exponential(50)));
    let mut state = FinancialState::new("chart-prices", spec)?;
    let last = state.spec().periods().len().saturating_sub(1);
    state.show_periods(last.saturating_sub(69), last);
    Ok(state)
}

impl Charts {
    /// The charts as the page first shows them. Their data are fixed; an error would be one of
    /// this file, which the tests of the page would show.
    pub fn new() -> Option<Charts> {
        let values = region_values().ok()?;
        let bars = ChartState::new("chart-regions", regions(values.table()).ok()?);
        let states = [daily(), bars, points(), growth()];
        let states: Vec<ChartState> = states.into_iter().collect::<Result<_, _>>().ok()?;
        let states = states.try_into().ok()?;
        let prices = prices().ok()?;
        let statistics = statistics::statistics().ok()?;
        Some(Charts {
            states,
            values,
            prices,
            statistics,
        })
    }
}

/// The state of the chart at `N`. The page asks only while the charts are there.
fn get<const N: usize>(g: &Gallery) -> &ChartState {
    &g.charts.as_ref().unwrap_or_else(|| unreachable!()).states[N]
}

fn get_mut<const N: usize>(g: &mut Gallery) -> &mut ChartState {
    &mut g.charts.as_mut().unwrap_or_else(|| unreachable!()).states[N]
}

/// The chart at `N` of the page.
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = ChartView::new(get::<N>, get_mut::<N>).build(state, k);
    let chart = export::on(state, k, &format!("charts/{N}"), get::<N>, chart);
    col().h(CHART_HEIGHT).self_stretch().child(chart)
}

/// Draws the values that the user changed, or says why they make no chart.
fn typed(g: &mut Gallery) {
    let Some(charts) = &mut g.charts else { return };
    let chart = &mut charts.states[1];
    let whole = chart.shows_all();
    let drawn = regions(charts.values.table()).and_then(|spec| chart.set_spec(spec));
    if drawn.is_ok() && whole {
        // The axis follows the values unless the user looks at a part of them.
        chart.reset_viewport();
    }
    let mistake = drawn.err().map(|_| "Each region needs a name of its own.");
    charts.values.set_mistake(mistake.map(Into::into));
}

/// The table beside the chart by region.
fn values() -> EntryEditor<Gallery> {
    let get: fn(&Gallery) -> &EntryState =
        |g| &g.charts.as_ref().unwrap_or_else(|| unreachable!()).values;
    EntryEditor::new(
        "Values",
        get,
        |g: &mut Gallery| &mut g.charts.as_mut().unwrap_or_else(|| unreachable!()).values,
        |g: &mut Gallery, _| typed(g),
    )
}

/// Hands a paste of the window to the table beside the chart.
pub fn paste(state: &mut Gallery, text: &str, tx: &mut Tx) {
    if state.charts.is_some() {
        values().take_paste(state, text, tx);
    }
}

/// The chart by region with the table that it is drawn from.
pub fn region_chart(state: &Gallery, k: &Kit) -> El {
    layout::with_values(k, chart::<1>(state, k), values().build(state, k))
}

/// The price chart.
pub fn price_chart(state: &Gallery, k: &Kit) -> El {
    let prices: fn(&Gallery) -> &FinancialState =
        |g| &g.charts.as_ref().unwrap_or_else(|| unreachable!()).prices;
    let chart = FinancialChart::new(prices, |g: &mut Gallery| {
        &mut g.charts.as_mut().unwrap_or_else(|| unreachable!()).prices
    });
    let chart = export::on(state, k, "price", prices, chart.build(state, k));
    col().h(PRICE_HEIGHT).self_stretch().child(chart)
}

/// The sparklines: name, mark and the middle of their values.
const SPARKLINES: [(&str, Mark, f64); 4] = [
    ("Visits", Mark::Line, 60.0),
    ("Sign-ups", Mark::Area, 30.0),
    ("Tickets", Mark::Bars, 12.0),
    ("Response time", Mark::Step, 8.0),
];

/// The samples of the sparklines. The gallery keeps them in its state, as a host does: what a
/// sparkline reads from a [`SparklineData`] stays with it, so its samples are read once and not
/// on every build.
pub fn sparkline_data() -> Sparklines {
    Sparklines(SPARKLINES.map(|(_, _, base)| SparklineData::new(sparkline_samples(base))))
}

fn sparkline_samples(base: f64) -> Vec<Sample> {
    let sample = |i: u32| Sample {
        x: f64::from(i),
        y: (i != 11).then(|| wave(i * 9, base, base / 2.0)),
    };
    (0..30).map(sample).collect()
}

/// The sparklines have no state of their own, so the page says what their files hold.
pub struct Sparklines([SparklineData; 4]);

impl Exportable for Sparklines {
    fn export_name(&self, _: &Kit) -> String {
        "The last 30 days".into()
    }

    fn export_sheet(&self, _: &Zone, _: &Kit) -> Option<Sheet> {
        let column = |title: &str| SheetColumn {
            title: title.into(),
            width: 16.0,
        };
        let names = SPARKLINES.iter().map(|(name, ..)| column(name));
        let lines = SPARKLINES.map(|(_, _, base)| sparkline_samples(base));
        let value = |y: Option<f64>| y.map_or(SheetCell::Empty, SheetCell::Float);
        let row = |at: usize| {
            let values = lines.iter().map(move |line| value(line[at].y));
            std::iter::once(SheetCell::Integer(at as i64 + 1)).chain(values)
        };
        Some(Sheet {
            name: "Sparklines".into(),
            columns: std::iter::once(column("Day")).chain(names).collect(),
            rows: (0..30).map(|at| row(at).collect()).collect(),
        })
    }
}

/// The sparklines in a row.
pub fn sparklines(state: &Gallery, k: &Kit) -> El {
    let entries = SPARKLINES.iter().zip(&state.sparklines.0);
    let entries = entries.map(|(&(name, mark, _), data)| {
        // A clone shares the samples and what was read from them.
        let line = Sparkline::new(name, data.clone())
            .mark(mark)
            .mark_last(true)
            .build(k);
        col()
            .w(180.0)
            .gap(space::of(k).control)
            .child(text(name).font(k.ty.small).color(k.c.text_muted))
            .child(col().h(40.0).self_stretch().child(line))
    });
    let lines = row()
        .flex_wrap()
        .self_stretch()
        .gap(space::of(k).group)
        .children(entries.collect::<Vec<_>>());
    let lines = col().self_stretch().child(lines);
    export::on(state, k, "sparklines", |g| &*g.sparklines, lines)
}
