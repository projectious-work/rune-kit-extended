//! The statistical charts, from computed data that the user can change in a table beside each chart
//! (`statistical-charts@v2`, `edit-beside@v1`).

use rune::{El, Tx, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    Binning, BoxGroup, ColorScale, HeatAxis, HeatCell, HeatData, Heatmap, ParetoItem, StatSpec,
    WaterfallKind, WaterfallStep,
};
use rune_kit_extended::model::grid::{CellValue, Editor, EntryTable};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{StatisticalChart, StatisticalState};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

use super::values::{cell, column, different, number, refused, rows, table};
use super::{Gallery, export, layout};

const HEIGHT: f32 = 380.0;
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const REGIONS: [&str; 4] = ["North", "South", "West", "East"];
/// What a step of the waterfall can be.
const KINDS: &str = "The kind is Start, Change, Subtotal or End";

/// A chart and its table.
#[derive(Debug)]
pub struct Statistic {
    chart: StatisticalState,
    values: EntryState,
}

/// Histogram, box plot, heatmap, waterfall and Pareto chart, on the heap: together they are large for the
/// stack of a debug build.
pub type Statistics = Vec<Statistic>;

/// What makes a chart from its table, or says why it cannot.
type Drawn = fn(&EntryTable) -> Result<StatSpec, String>;

/// What makes the table of a chart.
type Values = fn() -> Result<EntryState, ModelError>;

const DRAWN: [Drawn; 5] = [histogram, boxes, heatmap, waterfall, pareto];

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

fn text(value: impl Into<String>) -> CellValue {
    CellValue::Text(value.into())
}

fn answer_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("request", "Request", 120.0, Editor::Integer),
        column("time", "Milliseconds", 130.0, Editor::Decimal),
    ];
    let row = |i: u32| {
        let time = (!i.is_multiple_of(151)).then(|| answer(i));
        vec![CellValue::Integer(i64::from(i) + 1), cell(time, number)]
    };
    table(
        "stat-histogram-values",
        columns,
        (0..600).map(row).collect(),
    )
}

fn histogram(values: &EntryTable) -> Result<StatSpec, String> {
    let answers: Vec<_> = rows(values).map(|row| row.number(1)).collect();
    let binning = Binning::Width {
        width: 20.0,
        origin: 0.0,
    };
    Ok(StatSpec::histogram("Answer times", answers, binning)
        .x_title("Milliseconds")
        .y_title("Requests"))
}

fn box_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("region", "Region", 130.0, Editor::Text),
        column("days", "Days", 100.0, Editor::Decimal),
    ];
    let of = |(at, name): (u32, &'static str)| {
        (0..60).map(move |i| {
            let i = at * 100 + i;
            let late = if i % 29 == 0 { 9.0 } else { 0.0 };
            let days = 2.0 + f64::from(at) + noise(i, 0.618_034) * 4.0 + late;
            vec![text(name), number((days * 10.0).round() / 10.0)]
        })
    };
    let rows = (0_u32..).zip(REGIONS).flat_map(of);
    table("stat-boxes-values", columns, rows.collect())
}

fn boxes(values: &EntryTable) -> Result<StatSpec, String> {
    // Each region is a box, in the order in which they come.
    let mut regions: Vec<(&str, Vec<Option<f64>>)> = Vec::new();
    for row in rows(values) {
        let name = row.needs(row.text(0), "The region")?;
        match regions.iter_mut().find(|(known, _)| *known == name) {
            Some((_, days)) => days.push(row.number(1)),
            None => regions.push((name, vec![row.number(1)])),
        }
    }
    let groups = regions.into_iter();
    let groups = groups.map(|(name, days)| BoxGroup::new(Id::new(name), name, days));
    Ok(StatSpec::box_plot("Delivery days by region", groups.collect()).y_title("Days"))
}

fn heat_values() -> Result<EntryState, ModelError> {
    let mut columns = vec![column("region", "Region", 84.0, Editor::Text)];
    columns.extend(DAYS.map(|day| column(day, day, 56.0, Editor::Decimal)));
    let row = |(row, name): (usize, &'static str)| {
        let days = (0..DAYS.len()).map(move |column| {
            let at = u32::try_from(row * 7 + column).unwrap_or_default();
            // The west is closed on Sundays.
            let open = (row, column) != (2, 6);
            let value = open.then(|| (noise(at, 0.618_034) * 40.0 - 18.0).round());
            cell(value, number)
        });
        std::iter::once(text(name)).chain(days).collect()
    };
    let rows = REGIONS.into_iter().enumerate().map(row);
    table("stat-heatmap-values", columns, rows.collect())
}

fn heatmap(values: &EntryTable) -> Result<StatSpec, String> {
    different(rows(values))?;
    let (mut regions, mut cells) = (Vec::new(), Vec::new());
    for (at, row) in rows(values).enumerate() {
        regions.push(row.needs(row.text(0), "The region")?.to_owned());
        cells.extend((0..DAYS.len()).map(|column| HeatCell {
            column,
            row: at,
            value: row.number(column + 1),
        }));
    }
    let map = Heatmap {
        columns: HeatAxis::Categories(DAYS.map(Into::into).into()),
        rows: HeatAxis::Categories(regions.into()),
        data: HeatData::Values(cells.into()),
        scale: ColorScale::Diverging { middle: 0.0 },
    };
    Ok(StatSpec::heatmap("Orders against plan, in percent", map)
        .x_title("Day")
        .y_title("Region"))
}

fn step_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("step", "Step", 120.0, Editor::Text),
        column("kind", "Kind", 100.0, Editor::Text),
        column("amount", "Amount", 90.0, Editor::Decimal),
    ];
    let table = EntryTable::read(
        columns,
        &[
            &["Start", "Start", "120"],
            &["Sales", "Change", "80"],
            &["Service", "Change", "15"],
            &["Income", "Subtotal"],
            &["Wages", "Change", "-45"],
            &["Rent", "Change", "-20"],
            &["Insurance", "Change"],
            &["Tax", "Change", "-10"],
            &["End", "End"],
        ],
    )?;
    Ok(EntryState::new("stat-waterfall-values", table))
}

/// The kind of a step, however its first letter is written.
fn kind(word: &str, amount: Option<f64>) -> Option<WaterfallKind> {
    Some(match word.trim().to_lowercase().as_str() {
        "start" => WaterfallKind::Start(amount.unwrap_or(0.0)),
        "change" => WaterfallKind::Change(amount),
        "subtotal" => WaterfallKind::Subtotal,
        "end" => WaterfallKind::End,
        _ => return None,
    })
}

fn waterfall(values: &EntryTable) -> Result<StatSpec, String> {
    let mut steps = Vec::new();
    for row in rows(values) {
        let title = row.needs(row.text(0), "The step")?;
        // A step without a kind is the most frequent one.
        let word = row.text(1).unwrap_or("Change");
        let kind = kind(word, row.number(2)).ok_or_else(|| row.fault(KINDS))?;
        let start = matches!(kind, WaterfallKind::Start(_));
        if steps.is_empty() && !start {
            return Err(row.fault("The first step is a Start"));
        }
        if start && !steps.is_empty() {
            return Err(row.fault("Only the first step is a Start"));
        }
        if steps
            .last()
            .is_some_and(|s: &WaterfallStep| s.kind == WaterfallKind::End)
        {
            return Err(row.fault("No step comes after the End"));
        }
        steps.push(WaterfallStep::new(title, kind));
    }
    Ok(StatSpec::waterfall("Cash in the quarter", steps).y_title("Thousand euros"))
}

fn cause_values() -> Result<EntryState, ModelError> {
    let columns = vec![
        column("cause", "Cause", 150.0, Editor::Text),
        column("count", "Complaints", 120.0, Editor::Integer),
    ];
    let table = EntryTable::read(
        columns,
        &[
            &["Late", "48"],
            &["Damaged", "22"],
            &["Not stated"],
            &["Wrong item", "65"],
            &["Price", "9"],
            &["Other", "6"],
        ],
    )?;
    Ok(EntryState::new("stat-pareto-values", table))
}

fn pareto(values: &EntryTable) -> Result<StatSpec, String> {
    let mut items = Vec::new();
    for row in rows(values) {
        let cause = row.needs(row.text(0), "The cause")?;
        items.push(ParetoItem::new(cause, row.number(1)));
    }
    Ok(StatSpec::pareto("Complaints by cause", items).y_title("Complaints"))
}

/// The charts as the page first shows them; `None` only for an error in this file.
pub fn statistics() -> Option<Statistics> {
    const TABLES: [(&str, Values); DRAWN.len()] = [
        ("stat-histogram", answer_values),
        ("stat-boxes", box_values),
        ("stat-heatmap", heat_values),
        ("stat-waterfall", step_values),
        ("stat-pareto", cause_values),
    ];
    let mut all = Vec::with_capacity(TABLES.len());
    for ((key, values), drawn) in TABLES.into_iter().zip(DRAWN) {
        let values = values().ok()?;
        let chart = StatisticalState::new(key, drawn(values.table()).ok()?).ok()?;
        all.push(Statistic { chart, values });
    }
    Some(all)
}

/// The chart at `N` with its table. The page asks only while the charts are there.
fn own<const N: usize>(g: &Gallery) -> &Statistic {
    let charts = g.charts.as_ref().unwrap_or_else(|| unreachable!());
    &charts.statistics[N]
}

fn own_mut<const N: usize>(g: &mut Gallery) -> &mut Statistic {
    let charts = g.charts.as_mut().unwrap_or_else(|| unreachable!());
    &mut charts.statistics[N]
}

/// Why a cell takes no such value.
fn check(_: &Gallery, _: &Id, column: &Id, value: &CellValue) -> Option<String> {
    let words = match (column.as_str(), value) {
        ("count", value) if value.number().is_some_and(|v| v < 0.0) => {
            "A number of complaints cannot be below 0"
        }
        ("kind", CellValue::Text(word)) if kind(word, None).is_none() => KINDS,
        _ => return None,
    };
    Some(words.into())
}

/// Why the chart at `N` refuses its values. Those of the histogram are never too many, but one far away
/// from the others needs too many bins between them.
fn far<const N: usize>(error: &ModelError) -> String {
    match error {
        ModelError::LimitExceeded { .. } if N == 0 => "One value is too far from the others".into(),
        other => refused(other),
    }
}

/// The table beside the chart at `N`.
fn editor<const N: usize>() -> EntryEditor<Gallery> {
    EntryEditor::new(
        "Values",
        |g: &Gallery| &own::<N>(g).values,
        |g: &mut Gallery| &mut own_mut::<N>(g).values,
        |g: &mut Gallery, _| {
            let Statistic { chart, values } = own_mut::<N>(g);
            let drawn = DRAWN[N](values.table());
            let drawn = drawn.and_then(|spec| chart.set_spec(spec).map_err(|e| far::<N>(&e)));
            values.set_mistake(drawn.err());
        },
    )
    .check(check)
}

/// Hands a paste of the window to the table that has the focus.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    if g.charts.is_some() {
        let _ = editor::<0>().take_paste(g, text, tx)
            || editor::<1>().take_paste(g, text, tx)
            || editor::<2>().take_paste(g, text, tx)
            || editor::<3>().take_paste(g, text, tx)
            || editor::<4>().take_paste(g, text, tx);
    }
}

/// The chart at `N` of the page with the table that it is drawn from.
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let get: fn(&Gallery) -> &StatisticalState = |g| &own::<N>(g).chart;
    let chart = StatisticalChart::new(get, |g: &mut Gallery| &mut own_mut::<N>(g).chart);
    let key = format!("statistics/{N}");
    let chart = export::on(state, k, &key, get, chart.build(state, k));
    let chart = col().h(HEIGHT).self_stretch().child(chart);
    layout::with_values(k, chart, editor::<N>().build(state, k))
}
