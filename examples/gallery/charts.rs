//! The page of the core charts, from data that is computed, not measured, and that the user can change
//! in a table beside each chart (`core-charts@v2`, `edit-beside@v1`).

mod prices;
mod sparklines;

use super::statistics::{self, Statistics};
use super::values::{self, DAY_MS, Order, cell, column, different, number, ordered, rows, table};
use super::{Gallery, export, layout};
use rune::{El, Tx, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Reference, Series};
use rune_kit_extended::model::grid::{CellValue, Editor, EntryTable};
use rune_kit_extended::model::plot::{Along, Sample};
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ChartView, ValueMove};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

pub use prices::{Prices, paste as paste_prices, price_chart};
pub use sparklines::{Sparklines, paste as paste_sparklines, sparkline_data, sparklines};

const DAYS: u32 = 730;
const CHART_HEIGHT: f32 = 380.0;
/// The most vehicles, because each has a color of its own.
const VEHICLES: usize = 8;

/// The charts of the page.
#[derive(Debug)]
pub struct Charts {
    /// Daily, by region, points and logarithmic. On the heap one by one, as all that is large for the stack
    /// of a debug build.
    states: Vec<ChartState>,
    /// The table beside each of them.
    values: Vec<EntryState>,
    pub(super) prices: Prices,
    pub(super) statistics: Statistics,
}

/// A value of a smooth, made-up curve with a weekly rhythm.
fn wave(i: u32, base: f64, swing: f64) -> f64 {
    let day = f64::from(i);
    let value = base + swing * (day / 58.0).sin() + swing / 4.0 * (day / 1.1).sin() + day / 16.0;
    (value * 10.0).round() / 10.0
}

/// A day, counted from the first of 2025.
fn day(i: u32) -> Option<Date> {
    Date::from_day_number(Date::new(2025, 1, 1)?.day_number() + i64::from(i))
}

fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

/// One of the values at each place, as a series.
fn series<const N: usize>(
    id: &str,
    title: &str,
    mark: Mark,
    places: &[(f64, [Option<f64>; N])],
    at: usize,
) -> Series {
    let samples = places.iter().map(|&(x, y)| Sample { x, y: y[at] });
    Series::new(Id::new(id), title, mark, samples.collect::<Vec<_>>())
}

fn daily_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("day", "Day", 104.0, Editor::Date),
        column("revenue", "Revenue", 86.0, Editor::Decimal),
        column("costs", "Costs", 86.0, Editor::Decimal),
    ];
    let row = |i| {
        let gap = (300..330).contains(&i);
        let revenue = (!gap).then(|| wave(i, 120.0, 40.0));
        vec![
            cell(day(i), CellValue::Date),
            cell(revenue, number),
            number(wave(i, 80.0, 18.0)),
        ]
    };
    table("chart-daily-values", columns, (0..DAYS).map(row).collect())
}

fn daily(values: &EntryTable) -> Result<ChartSpec, String> {
    let mut days = Vec::new();
    for row in rows(values) {
        let day = row.needs(row.date(0), "The day")?;
        let at = day.day_number() as f64 * DAY_MS;
        days.push((at, row, [row.number(1), row.number(2)]));
    }
    let days = ordered(days, "day")?;
    Ok(ChartSpec::new(
        "Revenue and costs per day",
        axis("Day", AxisKind::Time),
        axis("Thousand euros", AxisKind::Linear),
    )
    .series(series("revenue", "Revenue", Mark::Area, &days, 0))
    .series(series("costs", "Costs", Mark::Line, &days, 1))
    .reference(Reference {
        id: Id::new("target"),
        label: "Target".into(),
        along: Along::Y,
        from: 180.0,
        to: 180.0,
    }))
}

/// The years of the chart by region, which are the columns of its table.
const YEARS: [(&str, &str); 2] = [("y2025", "2025"), ("y2026", "2026")];

fn region_values() -> Result<EntryState, ModelError> {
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

fn regions(values: &EntryTable) -> Result<ChartSpec, String> {
    different(rows(values))?;
    let (mut names, mut orders) = (Vec::new(), Vec::new());
    for (at, row) in rows(values).enumerate() {
        names.push(row.needs(row.text(0), "The region")?.to_owned());
        orders.push((at as f64, [row.number(1), row.number(2)]));
    }
    let spec = ChartSpec::new(
        "Orders by region",
        axis("Region", AxisKind::Categories(names.into())),
        axis("Orders", AxisKind::Linear),
    );
    let years = YEARS.iter().enumerate();
    Ok(years.fold(spec, |spec, (at, (id, title))| {
        spec.series(series(id, title, Mark::Bars, &orders, at))
    }))
}

/// Points in a fixed scatter: the parts of a multiple of the golden ratio look random.
fn scatter(vehicle: &str, count: u32, shift: f64) -> impl Iterator<Item = Vec<CellValue>> {
    (1..=count).map(move |i| {
        let x = (f64::from(i) * 0.618_034 + shift).fract() * 90.0 + 5.0;
        let noise = (f64::from(i) * 0.754_878 + shift).fract() * 30.0;
        let x = (x * 10.0).round() / 10.0;
        let y = ((x * 0.8 + noise + shift * 40.0) * 10.0).round() / 10.0;
        vec![CellValue::Text(vehicle.into()), number(x), number(y)]
    })
}

fn point_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("vehicle", "Vehicle", 100.0, Editor::Text),
        column("distance", "Distance", 100.0, Editor::Decimal),
        column("minutes", "Minutes", 100.0, Editor::Decimal),
    ];
    let points = scatter("Bike", 40, 0.3).chain(scatter("Van", 40, 0.0));
    table("chart-points-values", columns, points.collect())
}

fn points(values: &EntryTable) -> Result<ChartSpec, String> {
    // Each vehicle is a series, in the order in which they come.
    let mut vehicles: Vec<(&str, Vec<Sample>)> = Vec::new();
    for row in rows(values) {
        let name = row.needs(row.text(0), "The vehicle")?.trim();
        let x = row.needs(row.number(1), "The distance")?;
        let sample = Sample {
            x,
            y: row.number(2),
        };
        let full = vehicles.len() == VEHICLES;
        match vehicles.iter_mut().find(|(known, _)| *known == name) {
            Some((_, samples)) => samples.push(sample),
            None if full => {
                return Err(row.fault("The chart shows at most eight vehicles"));
            }
            None => vehicles.push((name, vec![sample])),
        }
    }
    let spec = ChartSpec::new(
        "Delivery time by distance",
        axis("Distance in km", AxisKind::Linear),
        axis("Minutes", AxisKind::Linear),
    );
    Ok(vehicles.into_iter().fold(spec, |spec, (name, samples)| {
        spec.series(Series::new(Id::new(name), name, Mark::Points, samples))
    }))
}

fn growth_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("month", "Month", 90.0, Editor::Decimal),
        column("requests", "Requests", 110.0, Editor::Decimal),
        column("errors", "Errors", 100.0, Editor::Decimal),
    ];
    let value = |month: f64, base: f64, rate: f64| {
        let y = base * (month * rate).exp() * (1.0 + 0.2 * (month / 2.0).sin());
        number(y.round().max(1.0))
    };
    let row = |i| {
        let month = f64::from(i);
        vec![
            number(month),
            value(month, 900.0, 0.14),
            value(month, 4.0, 0.07),
        ]
    };
    table("chart-growth-values", columns, (0..48).map(row).collect())
}

fn growth(values: &EntryTable) -> Result<ChartSpec, String> {
    let mut months = Vec::new();
    for row in rows(values) {
        let month = row.needs(row.number(0), "The month")?;
        months.push((month, row, [row.number(1), row.number(2)]));
    }
    let months = ordered(months, "month")?;
    Ok(ChartSpec::new(
        "Requests and errors (logarithmic)",
        axis("Month", AxisKind::Linear),
        axis("Count", AxisKind::Log),
    )
    .series(series("requests", "Requests", Mark::Line, &months, 0))
    .series(series("errors", "Errors", Mark::Step, &months, 1)))
}

/// Why a logarithmic axis cannot show a value.
fn above_zero(_: &Gallery, _: &Id, column: &Id, value: &CellValue) -> Option<String> {
    let low = column.as_str() != "month" && value.number().is_some_and(|v| v <= 0.0);
    low.then(|| "A logarithmic axis shows only numbers above 0".into())
}

/// What makes a chart from its table, or says why it cannot.
type Drawn = fn(&EntryTable) -> Result<ChartSpec, String>;

/// Those of the page, in its order.
const DRAWN: [Drawn; 4] = [daily, regions, points, growth];
const KEYS: [&str; 4] = [
    "chart-daily",
    "chart-regions",
    "chart-points",
    "chart-growth",
];

impl Charts {
    /// The charts as the page first shows them. Their data are fixed; an error would be one of
    /// this file, which the tests of the page would show.
    pub fn new() -> Option<Charts> {
        let mut states = Vec::with_capacity(KEYS.len());
        let mut values = Vec::with_capacity(KEYS.len());
        let tables = [daily_values, region_values, point_values, growth_values];
        for ((key, table), drawn) in KEYS.into_iter().zip(tables).zip(DRAWN) {
            values.push(table().ok()?);
            let spec = drawn(values.last()?.table()).ok()?;
            states.push(ChartState::new(key, spec).ok()?);
        }
        Some(Charts {
            states,
            values,
            prices: Prices::new()?,
            statistics: statistics::statistics()?,
        })
    }
}

/// The charts. The page asks only while they are there.
fn own(g: &Gallery) -> &Charts {
    g.charts.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Charts {
    g.charts.as_mut().unwrap_or_else(|| unreachable!())
}

fn get<const N: usize>(g: &Gallery) -> &ChartState {
    &own(g).states[N]
}

fn get_mut<const N: usize>(g: &mut Gallery) -> &mut ChartState {
    &mut own_mut(g).states[N]
}

/// Draws the values of the table as they are, or says why they make no chart.
fn redraw<const N: usize>(g: &mut Gallery) {
    let charts = own_mut(g);
    let spec = DRAWN[N](charts.values[N].table());
    let mistake = values::draw(&mut charts.states[N], spec);
    charts.values[N].set_mistake(mistake);
}

/// Writes a value that the user moved into the table.
fn moved<const N: usize>(g: &mut Gallery, moved: ValueMove, _: &mut Tx) {
    let order = match KEYS[N] {
        "chart-regions" => Order::Listed,
        "chart-points" => Order::Grouped,
        _ => Order::Sorted,
    };
    let values = &mut own_mut(g).values[N];
    let cells = values::cells_of(values.table(), order, moved.series.as_str(), &moved);
    if cells.is_some_and(|cells| values::write(values, &cells)) {
        redraw::<N>(g);
    }
}

/// The table beside the chart at `N`.
fn editor<const N: usize>() -> EntryEditor<Gallery> {
    let editor = EntryEditor::new(
        "Values",
        |g: &Gallery| &own(g).values[N],
        |g: &mut Gallery| &mut own_mut(g).values[N],
        |g: &mut Gallery, _| redraw::<N>(g),
    );
    if KEYS[N] == "chart-growth" {
        return editor.check(above_zero);
    }
    editor
}

/// Hands a paste of the window to the table that has the focus.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    if g.charts.is_some() {
        let _ = editor::<0>().take_paste(g, text, tx)
            || editor::<1>().take_paste(g, text, tx)
            || editor::<2>().take_paste(g, text, tx)
            || editor::<3>().take_paste(g, text, tx);
    }
}

/// The chart at `N` of the page.
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = ChartView::new(get::<N>, get_mut::<N>)
        .on_move(moved::<N>)
        .build(state, k);
    let chart = export::on(state, k, &format!("charts/{N}"), get::<N>, chart);
    col().h(CHART_HEIGHT).self_stretch().child(chart)
}

/// The same with the table that it is drawn from.
pub fn with_values<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let chart = values::movable(k, chart::<N>(state, k), values::MOVES, |g, back| {
        if values::step(&mut own_mut(g).values[N], back) {
            redraw::<N>(g);
        }
    });
    layout::with_values(k, chart, editor::<N>().build(state, k))
}
