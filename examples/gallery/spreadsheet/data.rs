//! Made-up data for the pages of the charts that spreadsheets have (`spreadsheet-charts@v1`).

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, ChartSpec, Field, FinancialSpec, Mark, Period, Pie, PieRest, PieSlice,
    Radar, RadarAxis, Series, SpecialSeries, SpecialSpec, Stacking, Trend, Xy, XyMark, XySeries,
};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::DAY_MS;

type Made<T> = Result<T, ModelError>;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

/// Which way bars grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toward {
    Up,
    Right,
    Left,
}

fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

fn names(names: &[&str]) -> AxisKind {
    AxisKind::Categories(names.iter().map(|n| (*n).to_owned()).collect())
}

fn series(title: &str, mark: Mark, values: &[f64]) -> Series {
    let samples = (0..).zip(values).map(|(i, &y)| Sample {
        x: f64::from(i),
        y: Some(y),
    });
    Series::new(Id::new(title), title, mark, samples.collect::<Vec<_>>())
}

/// The visitors of a museum: bars that grow up, to the right or to the left.
pub fn visitors(toward: Toward, stacking: Stacking) -> ChartSpec {
    let halls = ["Paintings", "Machines and tools", "Minerals", "Photography"];
    let spec = ChartSpec::new(
        "Visitors by hall",
        axis("Hall", names(&halls)),
        axis("Thousand visitors", AxisKind::Linear),
    )
    .series(series("Adults", Mark::Bars, &[48.0, 39.0, 22.0, 27.0]))
    .series(series("Children", Mark::Bars, &[21.0, 44.0, 25.0, 9.0]))
    .stacked(stacking);
    match toward {
        Toward::Up => spec,
        Toward::Right => spec.horizontal(),
        Toward::Left => spec.leftward(),
    }
}

/// Rain as columns, and the temperature as a line at an axis of its own.
pub fn climate() -> ChartSpec {
    let rain = [58.0, 46.0, 51.0, 39.0, 62.0, 71.0, 83.0, 67.0];
    let warm = [2.1, 3.0, 6.4, 10.2, 14.8, 18.1, 20.3, 19.7];
    ChartSpec::new(
        "Rain and temperature",
        axis("Month", names(&MONTHS)),
        axis("Rain in mm", AxisKind::Linear),
    )
    .second_y(axis("Temperature in °C", AxisKind::Linear))
    .series(series("Rain", Mark::Bars, &rain))
    .series(
        series("Temperature", Mark::Line, &warm)
            .marked()
            .on_second_axis(),
    )
}

/// The stock of a warehouse as stacked areas with the deliveries as columns before them.
pub fn stock() -> ChartSpec {
    let own = [31.0, 34.0, 30.0, 36.0, 41.0, 39.0, 44.0, 46.0];
    let rented = [12.0, 10.0, 17.0, 15.0, 11.0, 18.0, 14.0, 16.0];
    let sent = [18.0, 21.0, 16.0, 24.0, 27.0, 22.0, 30.0, 28.0];
    ChartSpec::new(
        "Stock and deliveries",
        axis("Month", names(&MONTHS)),
        axis("Pallets", AxisKind::Linear),
    )
    .series(series("Own hall", Mark::Area, &own))
    .series(series("Rented hall", Mark::Area, &rented))
    .series(series("Deliveries", Mark::Bars, &sent))
    .stacked_marks(&[Mark::Area])
    .stacked(Stacking::Values)
}

/// Energy by source: lines on each other, whose last one is the sum.
pub fn energy(stacking: Stacking) -> ChartSpec {
    ChartSpec::new(
        "Energy by source",
        axis("Month", names(&MONTHS)),
        axis("GWh", AxisKind::Linear),
    )
    .series(
        series(
            "Wind",
            Mark::Line,
            &[41.0, 38.0, 36.0, 29.0, 24.0, 21.0, 19.0, 22.0],
        )
        .marked(),
    )
    .series(
        series(
            "Sun",
            Mark::Line,
            &[6.0, 9.0, 17.0, 26.0, 33.0, 37.0, 38.0, 32.0],
        )
        .marked(),
    )
    .series(
        series(
            "Water",
            Mark::Line,
            &[12.0, 13.0, 15.0, 17.0, 16.0, 13.0, 11.0, 10.0],
        )
        .marked(),
    )
    .stacked_marks(&[Mark::Line])
    .stacked(stacking)
}

/// The level of a river, as a line with corners and as one without.
pub fn river() -> ChartSpec {
    let level = [2.1, 2.4, 3.8, 3.1, 2.7, 2.2, 1.8, 1.9];
    let before = [1.7, 1.9, 2.6, 2.9, 2.3, 2.0, 1.6, 1.4];
    ChartSpec::new(
        "Level of the river",
        axis("Month", names(&MONTHS)),
        axis("Meters", AxisKind::Linear),
    )
    .series(series("This year", Mark::Line, &level).marked().smoothed())
    .series(series("Last year", Mark::Line, &before).marked())
}

/// The kinds of curves that a trend can have, each with values that follow it.
pub const TRENDS: [(&str, Trend); 5] = [
    ("Linear", Trend::Linear),
    ("Logarithmic", Trend::Logarithmic),
    ("Polynomial", Trend::Polynomial(3)),
    ("Power", Trend::Power),
    ("Exponential", Trend::Exponential),
];

/// Values with one of the [`TRENDS`].
pub fn trend(which: usize) -> Made<ChartSpec> {
    let (name, trend) = TRENDS[which.min(TRENDS.len() - 1)];
    let rule = |x: f64| match trend {
        Trend::Logarithmic => 14.0 + 11.0 * x.ln(),
        Trend::Polynomial(_) => 30.0 + 0.09 * (x - 3.0) * (x - 10.0) * (x - 17.0),
        Trend::Power => 0.9 * x.powf(1.45),
        Trend::Exponential => 3.0 * (0.15 * x).exp(),
        _ => 8.0 + 2.1 * x,
    };
    let values = (1..=20).map(|i| {
        let x = f64::from(i);
        // Off the rule by up to a tenth.
        let off = 1.0 + 0.1 * (x * 2.4).sin();
        Sample {
            x,
            y: Some((rule(x) * off * 10.0).round() / 10.0),
        }
    });
    let measured = Series::new(
        Id::new("measured"),
        "Measured",
        Mark::Points,
        values.collect::<Vec<_>>(),
    );
    let line = Series::trend(Id::new("trend"), name, &measured, trend)?;
    Ok(ChartSpec::new(
        "Growth of a plant",
        axis("Day", AxisKind::Linear),
        axis("Centimeters", AxisKind::Linear),
    )
    .series(measured)
    .series(line))
}

/// The prices of a share without their opening, with or without volumes.
pub fn prices(volumes: bool) -> FinancialSpec {
    let start = 20_454 * DAY_MS;
    let mut close = 84.0;
    let mut day = 0_i64;
    let periods: Vec<Period> = (0..60)
        .map(|i| {
            let n = f64::from(i);
            close += 1.4 * (n * 0.9).sin() + 0.9 * (n * 0.31).cos();
            // Five days of a week have trading.
            day += if i % 5 == 0 && i > 0 { 3 } else { 1 };
            let up = 1.1 + 0.8 * (n * 1.9).sin().abs();
            let down = 0.9 + 0.9 * (n * 2.3).cos().abs();
            let round = |v: f64| (v * 100.0).round() / 100.0;
            let volume = (900.0 + 420.0 * (n * 0.7).sin()).round();
            let prices = [close + up, close - down, close].map(round);
            Period::closing(start + day * DAY_MS, prices, Some(volume))
        })
        .collect();
    let spec = FinancialSpec::new("Price of a share", periods).high_low_close();
    if volumes { spec } else { spec.prices_only() }
}

fn slices(titles: &[&str]) -> Vec<PieSlice> {
    titles.iter().map(|t| PieSlice::new(*t, *t)).collect()
}

fn values(all: &[f64]) -> Vec<Option<f64>> {
    all.iter().map(|&v| Some(v)).collect()
}

/// A full circle.
pub fn garden() -> Made<SpecialSpec> {
    let titles = ["Vegetables", "Lawn", "Fruit trees", "Flowers", "Paths"];
    let made = Pie::new(slices(&titles), values(&[210.0, 160.0, 95.0, 60.0, 35.0]))?;
    Ok(SpecialSpec::new("Use of the garden", made).unit("m²"))
}

/// A circle with a slice that is pulled out.
pub fn budget() -> Made<SpecialSpec> {
    let mut parts = slices(&["Rent", "Food", "Savings", "Travel", "Other"]);
    parts[2] = parts[2].clone().pulled();
    let made = Pie::new(parts, values(&[920.0, 540.0, 410.0, 260.0, 190.0]))?;
    Ok(SpecialSpec::new("Budget of a month", made).unit("€"))
}

/// Three years as rings.
pub fn travel() -> Made<SpecialSpec> {
    let ring = |year: &str, all: &[f64]| SpecialSeries::new(year, year, values(all));
    let rings = vec![
        ring("2022", &[52.0, 21.0, 15.0, 12.0]),
        ring("2024", &[44.0, 26.0, 19.0, 11.0]),
        ring("2026", &[35.0, 31.0, 25.0, 9.0]),
    ];
    let made = Pie::rings(slices(&["Car", "Train", "Bicycle", "On foot"]), rings)?;
    Ok(SpecialSpec::new("Ways to work", made).unit("people"))
}

/// The languages of a library, of which the small ones stand larger beside the circle.
pub fn languages(shown: PieRest) -> Made<SpecialSpec> {
    let titles = [
        "German", "English", "French", "Spanish", "Italian", "Polish", "Danish",
    ];
    let books = [4_300.0, 2_900.0, 1_150.0, 420.0, 310.0, 240.0, 130.0];
    let made = Pie::new(slices(&titles), values(&books))?.rest(3, shown)?;
    Ok(SpecialSpec::new("Books by language", made).unit("books"))
}

/// Two bicycles over the same properties, as lines.
pub fn bicycles() -> Made<SpecialSpec> {
    let titles = ["Speed", "Comfort", "Load", "Range", "Price", "Weight"];
    let axes = titles.map(|t| RadarAxis::new(t).scale(0.0, 10.0)).to_vec();
    let series = vec![
        SpecialSeries::new("city", "City", values(&[5.0, 9.0, 7.0, 6.0, 8.0, 4.0])),
        SpecialSeries::new("race", "Race", values(&[9.0, 4.0, 2.0, 7.0, 3.0, 9.0])),
    ];
    Ok(SpecialSpec::new("Two bicycles", Radar::new(axes, series)?).shown_as(1))
}

/// The height of a hill as lines on a map.
pub fn hill() -> Made<SpecialSpec> {
    let places: Vec<f64> = (0..=40).map(|i| f64::from(i) * 30.0).collect();
    let height = |x: f64, y: f64| {
        let peak = |a: f64, b: f64, wide: f64, high: f64| {
            high * (-((x - a).powi(2) + (y - b).powi(2)) / (wide * wide)).exp()
        };
        120.0 + peak(420.0, 700.0, 330.0, 240.0) + peak(880.0, 380.0, 260.0, 170.0)
    };
    let rows = places
        .iter()
        .flat_map(|&y| places.iter().map(move |&x| (x, y)));
    let heights = rows
        .map(|(x, y)| Some((height(x, y) * 10.0).round() / 10.0))
        .collect::<Vec<_>>();
    let made = Field::new(places.clone(), places.clone(), heights)?;
    let spec = SpecialSpec::new("Height of two hills", made).unit("m");
    Ok(spec
        .axes("Meters to the east", "Meters to the north")
        .shown_as(2))
}

/// The way of a ball that was thrown twice, through few measured points.
pub fn throws() -> Made<SpecialSpec> {
    let way = |high: f64, far: f64| {
        let at = |i: i32| {
            let t = f64::from(i) / 6.0;
            (far * t, Some((4.0 * high * t * (1.0 - t) + 1.8).round()))
        };
        (0..=6).map(at).collect::<Vec<_>>()
    };
    let series = vec![
        XySeries::new("flat", "Flat throw", way(5.0, 31.0)).mark(XyMark::SmoothBoth),
        XySeries::new("high", "High throw", way(12.0, 24.0)).mark(XyMark::Smooth),
    ];
    Ok(SpecialSpec::new("Two throws", Xy::new(series)?).axes("Meters far", "Meters high"))
}
