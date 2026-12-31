//! The price chart with the table of its periods (`financial-charts@v1`, `edit-beside@v1`).

use rune::{El, Tx, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{Average, FinancialSpec, Overlay, Period};
use rune_kit_extended::model::grid::{CellValue, Editor, EntryTable};
use rune_kit_extended::model::plot::Candle;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{FinancialChart, FinancialState};
use rune_kit_extended::view::grid::{EntryEditor, EntryState};

use super::super::values::{DAY_MS, Row, cell, column, number, ordered, refused, rows, table};
use super::super::{Gallery, export, layout};
use super::{day, own, own_mut};

/// Two panes stand in it.
const PRICE_HEIGHT: f32 = 560.0;

/// The chart and its table.
#[derive(Debug)]
pub struct Prices {
    chart: FinancialState,
    values: EntryState,
}

/// Weekdays of a made-up share; one day's volume is missing.
fn price_values() -> Result<EntryState, ModelError> {
    let price = |id, title| column(id, title, 75.0, Editor::Decimal);
    let columns = vec![
        column("day", "Day", 110.0, Editor::Date),
        price("open", "Open"),
        price("high", "High"),
        price("low", "Low"),
        price("close", "Close"),
        price("volume", "Volume"),
    ];
    // 2025-01-01 is a Wednesday.
    let weekdays = (0..365_u32).filter(|day| !matches!(day % 7, 3 | 4));
    let mut close = 100.0;
    let cents = |value: f64| number((value * 100.0).round() / 100.0);
    let periods = weekdays.map(|at| {
        let noise = |factor: f64| (f64::from(at + 1) * factor).fract();
        let open = close;
        let step = (f64::from(at) / 40.0).sin() * 0.6 + (noise(0.618_034) - 0.48) * 4.0;
        close = ((open + step) * 100.0).round() / 100.0;
        let wick = |factor| (noise(factor) * 150.0).round() / 100.0;
        let volume = (at != 342).then(|| (400.0 + noise(0.414_214) * 900.0).round());
        vec![
            cell(day(at), CellValue::Date),
            cents(open),
            cents(open.max(close) + wick(0.754_878)),
            cents(open.min(close) - wick(0.569_84)),
            cents(close),
            cell(volume, number),
        ]
    });
    table("chart-prices-values", columns, periods.collect())
}

fn period(row: Row) -> Result<Period, String> {
    let day = row.needs(row.date(0), "The day")?;
    let price = |at, what| row.needs(row.number(at), what);
    let open = price(1, "The opening price")?;
    let high = price(2, "The highest price")?;
    let low = price(3, "The lowest price")?;
    let close = price(4, "The closing price")?;
    if high < open.max(close).max(low) {
        return Err(row.fault("The highest price is below another one"));
    }
    if low > open.min(close) {
        return Err(row.fault("The lowest price is above another one"));
    }
    Ok(Period {
        candle: Candle {
            t_ms: day.day_number() * DAY_MS as i64,
            open,
            high,
            low,
            close,
        },
        volume: row.number(5),
    })
}

fn prices(values: &EntryTable) -> Result<FinancialSpec, String> {
    let mut periods = Vec::new();
    for row in rows(values) {
        let period = period(row)?;
        periods.push((period.candle.t_ms as f64, row, period));
    }
    let periods = ordered(periods, "day")?
        .into_iter()
        .map(|(_, period)| period);
    let average = |id: &str, title: &str, average| Overlay::new(Id::new(id), title, average);
    Ok(
        FinancialSpec::new("Made-up share price", periods.collect::<Vec<_>>())
            .overlay(average("sma", "SMA 20", Average::Simple(20)))
            .overlay(average("ema", "EMA 50", Average::Exponential(50))),
    )
}

impl Prices {
    pub fn new() -> Option<Prices> {
        let values = price_values().ok()?;
        let mut chart = FinancialState::new("chart-prices", prices(values.table()).ok()?).ok()?;
        let last = chart.spec().periods().len().saturating_sub(1);
        chart.show_periods(last.saturating_sub(69), last);
        Some(Prices { chart, values })
    }

    /// Draws the values, or says why they make no chart. The chart keeps the days in view.
    fn draw(&mut self) {
        let drawn = prices(self.values.table())
            .and_then(|spec| self.chart.set_spec(spec).map_err(|e| refused(&e)));
        self.values.set_mistake(drawn.err());
    }
}

/// Nobody trades less than nothing.
fn check(_: &Gallery, _: &Id, column: &Id, value: &CellValue) -> Option<String> {
    let low = column.as_str() == "volume" && value.number().is_some_and(|v| v < 0.0);
    low.then(|| "The volume cannot be below 0".into())
}

fn editor() -> EntryEditor<Gallery> {
    EntryEditor::new(
        "Prices",
        |g: &Gallery| &own(g).prices.values,
        |g: &mut Gallery| &mut own_mut(g).prices.values,
        |g: &mut Gallery, _| own_mut(g).prices.draw(),
    )
    .check(check)
}

/// Hands a paste of the window to the table.
pub fn paste(g: &mut Gallery, text: &str, tx: &mut Tx) {
    if g.charts.is_some() {
        editor().take_paste(g, text, tx);
    }
}

/// The price chart with its table.
pub fn price_chart(state: &Gallery, k: &Kit) -> El {
    let get: fn(&Gallery) -> &FinancialState = |g| &own(g).prices.chart;
    let chart = FinancialChart::new(get, |g: &mut Gallery| &mut own_mut(g).prices.chart);
    let chart = export::on(state, k, "price", get, chart.build(state, k));
    let chart = col().h(PRICE_HEIGHT).self_stretch().child(chart);
    layout::with_values(k, chart, editor().build(state, k))
}
