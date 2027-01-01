//! The page `trends`: a forecast, a plan against its result, a trend with its spread, error bars,
//! the overview of a long time with notes, charts with one zoom, and an index chart, from made-up
//! data (`band-charts@v1`, `chart-notes@v1`, `range-overview@v1`).

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, BandSample, ChartSpec, Mark, Series, Trend,
};
use rune_kit_extended::model::grid::CellValue;
use rune_kit_extended::model::plot::Window;
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartGroup, ChartNote, ChartState, ChartView, IndexChart, IndexState, NoteMode, ValueMove,
};

use super::patterns::words;
use super::tabled::{First, Made, Read, Table, Tabled, cells, dates, series, short, typed, with};
use super::values::{DAY_MS, Order, Row, number};
use super::{Gallery, export, space, tabled};

const HEIGHT: f32 = 380.0;
/// With the strip of the overview below the plot.
const TALL: f32 = 460.0;
/// Of each of two charts, one above the other.
const HALF: f32 = 220.0;
/// The day number of 2026-01-01.
const START: i64 = 20_454;
/// The place of the visits among the charts.
const VISITS: usize = 4;
/// The place of the index chart among the tables. Its lines are computed from the values.
const INDEX: usize = 6;

/// The charts of the page.
pub struct Trends {
    /// The forecast, the revenue, the requests, the measurements and the visits of a long time.
    charts: [ChartState; 5],
    group: ChartGroup,
    index: IndexState,
}

/// The tables of the page.
pub static TABLES: [Table; 7] = [
    Table {
        id: "trends-forecast",
        first: |_| {
            let rows = (0..50).map(|i| {
                let mean = 60.0 + f64::from(i) * 0.7 + 6.0 * (f64::from(i) / 5.0).sin();
                let wide = f64::from(i - 30) * 0.9;
                let end = |v: f64| typed((i >= 30).then(|| v.round()));
                cells![day(i), mean.round(), end(mean - wide), end(mean + wide)]
            });
            Some(First {
                columns: with(dates("Day"), &["Orders", "Lowest", "Highest"]),
                rows: rows.collect(),
            })
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[0], forecast(rows)?),
    },
    Table {
        id: "trends-revenue",
        first: |_| {
            let plan = |i: i32| 20.0 + f64::from(i);
            let actual = |i: i32| (plan(i) + 7.0 * (f64::from(i) / 6.0).sin()).round();
            daily(40, &["Plan", "Actual"], &|i| vec![plan(i), actual(i)])
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[1], revenue(rows)?),
    },
    Table {
        id: "trends-requests",
        first: |_| {
            let noise = |i: i32| (f64::from(i) * 0.618_034).fract() * 14.0;
            let value = |i: i32| (40.0 + f64::from(i) * 0.5 + noise(i)).round();
            daily(90, &["Requests"], &|i| vec![value(i)])
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[2], requests(rows)?),
    },
    Table {
        id: "trends-measured",
        first: |_| {
            let rows = [("1.0", 12.0), ("1.1", 18.0), ("1.2", 15.0), ("2.0", 22.0)];
            let rows =
                rows.map(|(name, mean)| cells![name, mean, mean - 2.0 - mean / 10.0, mean + 3.0]);
            Some(First {
                columns: with(short("Version"), &["Mean", "Fastest", "Slowest"]),
                rows: rows.to_vec(),
            })
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[3], measured(rows)?),
    },
    Table {
        id: "trends-visits",
        first: |_| {
            daily(730, &["Visits"], &|i| {
                let t = f64::from(i);
                vec![(60.0 + 18.0 * (t / 57.0).sin() + 6.0 * (t / 2.3).sin()).round()]
            })
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[VISITS], visits(rows)?),
    },
    Table {
        id: "trends-linked",
        first: |_| {
            let value = |i: i32, height: f64, pace: f64| {
                (height * (1.5 + (f64::from(i) / pace).sin())).round()
            };
            daily(90, &["Load", "Memory"], &|i| {
                vec![value(i, 38.0, 9.0), value(i, 12.0, 14.0)]
            })
        },
        draw: |g, _, rows| {
            // Both are checked before one of them changes.
            let specs = linked(rows)?;
            let group = &mut own_mut(g).group;
            let window = group.window();
            let whole = group.charts().iter().any(ChartState::shows_all);
            for (at, spec) in specs.into_iter().enumerate() {
                if let Some(chart) = group.chart_mut(at) {
                    chart.set_spec(spec)?;
                }
            }
            if whole || !group.set_window(window) {
                group.show_all();
            }
            Ok(())
        },
    },
    Table {
        id: "trends-index",
        first: |_| {
            let value = |i: i32, base: f64, slope: f64| {
                let t = f64::from(i);
                let grown = 1.0 + slope * t / 100.0 + 0.04 * (t / 7.0 + base).sin();
                (base * grown * 100.0).round() / 100.0
            };
            daily(120, &["North", "South", "West"], &|i| {
                vec![
                    value(i, 40.0, 0.3),
                    value(i, 900.0, 0.1),
                    value(i, 7.0, -0.12),
                ]
            })
        },
        draw: |g, _, rows| Ok(own_mut(g).index.set_spec(courses(rows)?)?),
    },
];

/// A table with a row for each day.
fn daily(count: i32, titles: &[&str], values: &dyn Fn(i32) -> Vec<f64>) -> Option<First> {
    let row = |i| {
        let values = values(i).into_iter().map(|v| v.to_string());
        std::iter::once(day(i)).chain(values).collect()
    };
    Some(First {
        columns: with(dates("Day"), titles),
        rows: (0..count).map(row).collect(),
    })
}

/// The day at this place, as it would be typed.
fn day(i: i32) -> String {
    let day = Date::from_day_number(START + i64::from(i));
    day.map_or_else(String::new, |day| day.to_string())
}

/// The same day on the axis.
fn at(i: i32) -> f64 {
    (START + i64::from(i)) as f64 * DAY_MS
}

fn on_days(title: &str, y: &str) -> ChartSpec {
    ChartSpec::new(
        title,
        AxisSpec::new("Day", AxisKind::Time),
        AxisSpec::new(y, AxisKind::Linear),
    )
}

/// A range that a row has from the column `at` on: both ends or none.
fn range(row: Row<'_>, at: usize) -> Made<Option<(f64, f64)>> {
    match (row.number(at), row.number(at + 1)) {
        (Some(low), Some(high)) if low <= high => Ok(Some((low, high))),
        (Some(_), Some(_)) => Err(row.fault("The range ends before it begins").into()),
        (None, None) => Ok(None),
        _ => Err(row.fault("One end of the range is missing").into()),
    }
}

fn forecast(rows: &Read<'_>) -> Made<ChartSpec> {
    let rows = rows.clone().sorted(0)?;
    let mut likely = Vec::new();
    for row in rows.rows() {
        let (x, range) = (rows.place(row, 0)?, range(row, 2)?);
        likely.extend(range.map(|range| BandSample {
            x,
            range: Some(range),
        }));
    }
    let band = Series::band(Id::new("likely"), "Likely range", &likely);
    Ok(on_days("Orders with forecast", "Orders")
        .series(series("Orders", Mark::Line, rows.along(1)?))
        .series(band.colored_like(Id::new("Orders"))))
}

fn revenue(rows: &Read<'_>) -> Made<ChartSpec> {
    let rows = rows.clone().sorted(0)?;
    Ok(on_days("Revenue against plan", "Thousand euros")
        .series(series("Plan", Mark::Line, rows.along(1)?))
        .series(series("Actual", Mark::Line, rows.along(2)?))
        .difference(Id::new("Actual"), Id::new("Plan")))
}

fn requests(rows: &Read<'_>) -> Made<ChartSpec> {
    let rows = rows.clone().sorted(0)?;
    if rows.numbers(1).iter().flatten().count() < 2 {
        return Err("A trend needs at least two days with a value".into());
    }
    let requests = series("Requests", Mark::Line, rows.along(1)?);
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

fn measured(rows: &Read<'_>) -> Made<ChartSpec> {
    let ranges: Vec<_> = rows.rows().map(|row| range(row, 2)).collect::<Made<_>>()?;
    let mean = series("Mean", Mark::Bars, rows.categories(1)).errors(ranges);
    Ok(ChartSpec::new(
        "Response time with its spread",
        AxisSpec::new("Version", AxisKind::Categories(rows.names(0).into())),
        AxisSpec::new("Milliseconds", AxisKind::Linear),
    )
    .series(mean))
}

fn visits(rows: &Read<'_>) -> Made<ChartSpec> {
    let visits = series("Visits", Mark::Line, rows.clone().sorted(0)?.along(1)?);
    Ok(on_days("Visits per day", "Thousand").series(visits))
}

/// The state of the visits, with an overview and two notes.
fn noted(spec: ChartSpec) -> Result<ChartState, ModelError> {
    let mut state = ChartState::new("trends-visits", spec)?;
    state.set_overview(true);
    state
        .plot_mut()
        .set_x_window(Window::new(at(300), at(420))?);
    let note = |id: &str, day, text: &str| ChartNote {
        id: Id::new(id),
        series: Id::new("Visits"),
        x: at(day),
        text: text.to_owned(),
    };
    state.set_notes(vec![
        note("campaign", 330, "The newsletter went to all customers."),
        note("outage", 391, "Two hours without a connection."),
    ])?;
    Ok(state)
}

fn linked(rows: &Read<'_>) -> Made<[ChartSpec; 2]> {
    let rows = rows.clone().sorted(0)?;
    let one = |title: &str, unit: &str, values| {
        on_days(title, unit).series(series(title, Mark::Area, values))
    };
    let specs = [
        one("Processor load", "Percent", rows.along(1)?),
        one("Memory", "Gigabytes", rows.along(2)?),
    ];
    for spec in &specs {
        ChartState::new("check", spec.clone())?;
    }
    Ok(specs)
}

fn courses(rows: &Read<'_>) -> Made<ChartSpec> {
    let rows = rows.clone().sorted(0)?;
    let mut spec = on_days("Growth since the start", "Change");
    for (at, title) in (1..).zip(rows.titles(1)) {
        spec = spec.series(series(title, Mark::Line, rows.along(at)?));
    }
    Ok(spec)
}

impl Trends {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new(tables: &Tabled) -> Option<Trends> {
        let read = |id: &str| tables.read(id);
        let chart = |id: &str, spec: ChartSpec| ChartState::new(id, spec).ok();
        let [load, memory] = linked(&read("trends-linked")?).ok()?;
        let index = courses(&read("trends-index")?).ok()?;
        Some(Trends {
            charts: [
                chart("trends-forecast", forecast(&read("trends-forecast")?).ok()?)?,
                chart("trends-revenue", revenue(&read("trends-revenue")?).ok()?)?,
                chart("trends-requests", requests(&read("trends-requests")?).ok()?)?,
                chart("trends-measured", measured(&read("trends-measured")?).ok()?)?,
                noted(visits(&read("trends-visits")?).ok()?).ok()?,
            ],
            group: ChartGroup::new(vec![
                chart("trends-load", load)?,
                chart("trends-memory", memory)?,
            ])
            .ok()?,
            index: IndexState::new("trends-index", index, at(30), "Start").ok()?,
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

/// A chart with its table, by its place among [`TABLES`].
fn framed(state: &Gallery, k: &Kit, lead: &str, chart: El, at: usize) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(if at == INDEX {
            tabled::beside(state, k, TABLES[at].id, chart)
        } else {
            tabled::movable(state, k, TABLES[at].id, chart)
        })
}

/// The cells of a mean that the user moved. Its range goes along, as in the chart.
fn with_range(g: &Gallery, id: &str, moved: &ValueMove) -> Option<Vec<(usize, usize, CellValue)>> {
    let rows = g.tabled.read(id)?;
    let row = rows.rows().nth(moved.index)?;
    let (from, to) = (moved.from.y?, moved.to.y?);
    if row.number(1) != Some(from) {
        return None;
    }
    let along = |at| {
        let value = row.number(at)? + to - from;
        // Without the digits that only the sum has.
        Some((row.place(), at, number((value * 1e6).round() / 1e6)))
    };
    let cells = std::iter::once((row.place(), 1, number(to)));
    Some(cells.chain([2, 3].into_iter().filter_map(along)).collect())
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
    let height = if N == VISITS {
        chart = chart.notes(NoteMode::Edit);
        TALL
    } else {
        HEIGHT
    };
    let order = if TABLES[N].id == "trends-measured" {
        Order::Listed
    } else {
        Order::Sorted
    };
    let chart = chart
        .on_move(move |g, moved, _| {
            let (id, series) = (TABLES[N].id, moved.series.as_str());
            if matches!(order, Order::Listed) {
                let cells = with_range(g, id, &moved).unwrap_or_default();
                return tabled::put(g, id, &cells);
            }
            tabled::moved(g, id, order, series, &moved);
        })
        .build(state, k);
    let key = format!("trends/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    let chart = col().h(height).self_stretch().child(chart);
    framed(state, k, lead, chart, N)
}

/// Two charts with one zoom.
pub fn linked_charts(state: &Gallery, k: &Kit) -> El {
    if state.trends.is_none() {
        return col();
    }
    let one = |at: usize| {
        let chart = ChartGroup::view(|g| &own(g).group, |g| &mut own_mut(g).group, at);
        let chart = chart
            .legend(false)
            .on_move(move |g, moved, _| {
                let name = ["Load", "Memory"][at];
                tabled::moved(g, "trends-linked", Order::Sorted, name, &moved);
            })
            .build(state, k);
        let key = format!("trends/linked/{at}");
        let chart = export::on(state, k, &key, move |g| &own(g).group.charts()[at], chart);
        row().h(HALF).self_stretch().child(chart)
    };
    let both = col()
        .self_stretch()
        .gap(space::of(k).group)
        .children([one(0), one(1)]);
    let lead = "Zoom, move or point in one of them, and the other follows.";
    framed(state, k, lead, both, 5)
}

/// The growth since a day that the user moves.
pub fn index(state: &Gallery, k: &Kit) -> El {
    if state.trends.is_none() {
        return col();
    }
    let chart = IndexChart::new(|g| &own(g).index, |g| &mut own_mut(g).index).build(state, k);
    let lead = "Press on a day, and every line is compared with its own value on that day.";
    let chart = export::on(state, k, "trends/index", |g| &own(g).index, chart);
    let chart = col().h(HEIGHT).self_stretch().child(chart);
    framed(state, k, lead, chart, INDEX)
}
