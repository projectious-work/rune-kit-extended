//! The page `compare`: stacked and horizontal bars, connected points, bubbles, a donut, a slope
//! chart and a calendar, from made-up data (`stacked-charts@v1`, `point-charts@v1`,
//! `calendar-heatmap@v1`).

use rune::{El, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, Bubble, ChartSpec, DayValues, Mark, Series, SharePart, Stacking,
};
use rune_kit_extended::model::time::{Date, Weekday};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::charts::{
    CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState, Change, ChartState, ChartView,
    DonutChart, DonutEvent, DonutState, SlopeChart, SlopeEvent, SlopeState,
};

use super::patterns::{note, words};
use super::tabled::{
    First, Made, Read, Table, Tabled, cells, dates, name, named, names, series, short, with,
};
use super::values::Order;
use super::{Gallery, export, layout, space, tabled};

const HEIGHT: f32 = 380.0;
/// How many of the tables, from the first on, take values that the user moves in the chart.
const MOVED: usize = 4;
/// The width of the choice how the bars stand.
const CHOICE: f32 = 280.0;
/// The ways to put the bars together.
const STACKING: [(&str, Stacking); 3] = [
    ("Stacked", Stacking::Values),
    ("Shares", Stacking::Shares),
    ("Groups", Stacking::None),
];

/// The charts of the page.
pub struct Compare {
    /// Quarters, teams, hours and projects.
    charts: [ChartState; 4],
    stacking: usize,
    costs: DonutState,
    cities: SlopeState,
    orders: CalendarHeatmapState,
    /// What the user chose last in the costs, the cities and the orders.
    said: [String; 3],
}

/// The tables of the page.
pub static TABLES: [Table; 7] = [
    Table {
        id: "compare-quarters",
        first: |_| {
            first(
                &["Quarter", "Shop", "Web", "Partners"],
                &[
                    ("Q1", &[32.0, 18.0, 12.0]),
                    ("Q2", &[28.0, 26.0, 9.0]),
                    ("Q3", &[41.0, 30.0, 14.0]),
                    ("Q4", &[46.0, 39.0, 11.0]),
                ],
            )
        },
        draw: |g, _, rows| {
            let compare = own_mut(g);
            let spec = quarters(rows, STACKING[compare.stacking].1);
            tabled::show(&mut compare.charts[0], spec)
        },
    },
    Table {
        id: "compare-teams",
        first: |_| {
            first(
                &["Team", "Office", "Remote"],
                &[
                    ("Customer service and returns", &[42.0, 18.0]),
                    ("Research and development", &[36.0, 31.0]),
                    ("Marketing", &[21.0, 12.0]),
                    ("Finance", &[14.0, 9.0]),
                    ("Facilities", &[6.0, 0.0]),
                ],
            )
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[1], teams(rows)),
    },
    Table {
        id: "compare-hours",
        first: |_| {
            first(
                &["Team", "Before", "After"],
                &[
                    ("Support", &[41.0, 37.0]),
                    ("Sales", &[44.0, 39.0]),
                    ("Product", &[39.0, 38.5]),
                    ("Finance", &[38.0, 40.0]),
                    ("Marketing", &[42.5, 38.0]),
                ],
            )
        },
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[2], hours(rows)),
    },
    Table {
        id: "compare-projects",
        first: |_| Some(first_projects()),
        draw: |g, _, rows| tabled::show(&mut own_mut(g).charts[3], projects(rows)?),
    },
    Table {
        id: "compare-costs",
        first: |_| {
            first(
                &["Kind", "Thousand €"],
                &[
                    ("Staff", &[412.0]),
                    ("Rent and energy", &[138.0]),
                    ("Software", &[74.0]),
                    ("Travel", &[41.0]),
                    ("Marketing and events", &[96.0]),
                    ("Training", &[18.0]),
                    ("Insurance", &[12.0]),
                    ("Postage", &[3.0]),
                ],
            )
        },
        draw: |g, _, rows| Ok(own_mut(g).costs.set_parts(costs(rows)?)?),
    },
    Table {
        id: "compare-cities",
        first: |_| {
            first(
                &["City", "2024", "2026"],
                &[
                    ("Hamburg", &[62.0, 81.0]),
                    ("Berlin", &[71.0, 74.0]),
                    ("Munich", &[78.0, 77.0]),
                    ("Cologne", &[55.0, 58.0]),
                    ("Frankfurt am Main", &[69.0, 51.0]),
                    ("Leipzig", &[48.0, 60.0]),
                    ("Bremen", &[57.0, 57.0]),
                ],
            )
        },
        draw: |g, _, rows| Ok(own_mut(g).cities.set_changes(cities(rows)?)?),
    },
    Table {
        id: "compare-orders",
        first: |_| first_orders(),
        draw: |g, _, rows| {
            own_mut(g).orders.set_days(orders(rows)?);
            Ok(())
        },
    },
];

/// A table of names with their numbers.
fn first(titles: &[&str], rows: &[(&str, &[f64])]) -> Option<First> {
    let (first, others) = titles.split_first()?;
    Some(First {
        columns: with(names(first), others),
        rows: named(rows),
    })
}

fn axis(title: &str, kind: AxisKind) -> AxisSpec {
    AxisSpec::new(title, kind)
}

/// The chart with a series for each column of numbers.
fn columns(spec: ChartSpec, rows: &Read<'_>, mark: Mark) -> ChartSpec {
    let all = (1..).zip(rows.titles(1));
    all.fold(spec, |spec, (at, title)| {
        spec.series(series(title, mark, rows.categories(at)))
    })
}

fn quarters(rows: &Read<'_>, stacking: Stacking) -> ChartSpec {
    let spec = ChartSpec::new(
        "Revenue by channel",
        axis("Quarter", AxisKind::Categories(rows.names(0).into())),
        axis("Thousand euros", AxisKind::Linear),
    );
    columns(spec, rows, Mark::Bars).stacked(stacking)
}

fn teams(rows: &Read<'_>) -> ChartSpec {
    let spec = ChartSpec::new(
        "People by team",
        axis("Team", AxisKind::Categories(rows.names(0).into())),
        axis("People", AxisKind::Linear),
    );
    columns(spec, rows, Mark::Bars)
        .horizontal()
        .stacked(Stacking::Values)
}

fn hours(rows: &Read<'_>) -> ChartSpec {
    let spec = ChartSpec::new(
        "Working hours before and after",
        axis("Team", AxisKind::Categories(rows.names(0).into())),
        axis("Hours per week", AxisKind::Linear),
    );
    columns(spec, rows, Mark::Points).horizontal().connected()
}

fn first_projects() -> First {
    let group = |name: &'static str, shift: f64, count: u32| {
        (0..count).map(move |i| {
            let at = f64::from(i);
            let x = (at * 0.618_034 + shift).fract() * 60.0 + 20.0;
            let y = x * 0.6 + (at * 0.75 + shift).fract() * 30.0;
            let size = (at * 0.57 + shift).fract() * 90.0 + 4.0;
            cells![name, x.round(), y.round(), size.round()]
        })
    };
    First {
        columns: with(short("Kind"), &["Effort", "Gain", "Budget"]),
        rows: group("Product", 0.1, 9)
            .chain(group("Internal", 0.4, 7))
            .collect(),
    }
}

/// A series for each kind of project.
fn projects(rows: &Read<'_>) -> Made<ChartSpec> {
    let (kinds, of) = rows.groups(0);
    let mut all = vec![Vec::new(); kinds.len()];
    for (row, kind) in rows.rows().zip(of) {
        all[kind].push(Bubble {
            x: rows.need(row, 1)?,
            y: row.number(2),
            size: rows.need(row, 3)?,
        });
    }
    let spec = ChartSpec::new(
        "Projects by effort and gain",
        axis("Effort in days", AxisKind::Linear),
        axis("Gain in points", AxisKind::Linear),
    )
    .size_title("Budget in thousand euros");
    Ok(kinds.iter().zip(all).fold(spec, |spec, (kind, all)| {
        spec.series(Series::bubbles(Id::new(kind), kind, &all))
    }))
}

fn costs(rows: &Read<'_>) -> Made<Vec<SharePart>> {
    let part = |row| {
        let title = name(row, 0);
        Ok(SharePart::new(Id::new(title), title, rows.need(row, 1)?))
    };
    rows.rows().map(part).collect()
}

/// The cities. The one that rose most and the one that fell most stand out.
fn cities(rows: &Read<'_>) -> Made<Vec<Change>> {
    let mut all = Vec::with_capacity(rows.len());
    let (mut most, mut least) = ((0.0, None), (0.0, None));
    for (at, row) in rows.rows().enumerate() {
        let [before, after] = [rows.need(row, 1)?, rows.need(row, 2)?];
        let title = name(row, 0);
        all.push(Change::new(Id::new(title), title, before, after));
        let by = after - before;
        if by > most.0 {
            most = (by, Some(at));
        }
        if by < least.0 {
            least = (by, Some(at));
        }
    }
    for at in [most.1, least.1].into_iter().flatten() {
        all[at] = all[at].clone().marked();
    }
    Ok(all)
}

/// The orders of a shop that is closed on Sundays.
fn first_orders() -> Option<First> {
    let (from, to) = (Date::new(2026, 1, 1)?, Date::new(2026, 12, 31)?);
    let days = (from.day_number()..=to.day_number()).filter_map(Date::from_day_number);
    let value = |day: Date| {
        let n = f64::from(i32::try_from(day.day_number()).unwrap_or(0));
        let more = if day.weekday() == Weekday::Saturday {
            25.0
        } else {
            0.0
        };
        (40.0 + 22.0 * (n / 58.0).sin() + 12.0 * (n * 1.7).sin() + more).round()
    };
    let open = days.filter(|d| d.weekday() != Weekday::Sunday);
    Some(First {
        columns: with(dates("Day"), &["Orders"]),
        rows: open.map(|day| cells![day, value(day)]).collect(),
    })
}

/// The days of the rows, in whole years.
fn orders(rows: &Read<'_>) -> Made<DayValues> {
    let mut values = Vec::with_capacity(rows.len());
    for row in rows.rows() {
        let day = row.needs(row.date(0), "Day")?;
        // A day without a value is shown as one.
        values.extend(row.number(1).map(|value| (day, value)));
    }
    let days = || values.iter().map(|(day, _)| *day);
    let (Some(from), Some(to)) = (days().min(), days().max()) else {
        return Err("There is no day with a value".into());
    };
    let from = Date::new(from.year(), 1, 1).unwrap_or(from);
    let to = Date::new(to.year(), 12, 31).unwrap_or(to);
    match DayValues::new(from, to, &values) {
        Err(ModelError::DuplicateId { .. }) => Err("A day is there twice".into()),
        Err(ModelError::LimitExceeded { .. }) => {
            Err("The calendar shows at most five years".into())
        }
        made => Ok(made?),
    }
}

impl Compare {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new(tables: &Tabled) -> Option<Compare> {
        let read = |id: &str| tables.read(id);
        let chart = |id: &str, spec: ChartSpec| ChartState::new(id, spec).ok();
        let times = ["2024".to_owned(), "2026".to_owned()];
        let title = "Satisfaction by city, points of 100";
        let days = orders(&read("compare-orders")?).ok()?;
        let parts = costs(&read("compare-costs")?).ok()?;
        let changes = cities(&read("compare-cities")?).ok()?;
        let stacked = quarters(&read("compare-quarters")?, STACKING[0].1);
        Some(Compare {
            charts: [
                chart("compare-quarters", stacked)?,
                chart("compare-teams", teams(&read("compare-teams")?))?,
                chart("compare-hours", hours(&read("compare-hours")?))?,
                chart(
                    "compare-projects",
                    projects(&read("compare-projects")?).ok()?,
                )?,
            ],
            stacking: 0,
            costs: DonutState::new("compare-costs", "Costs of a year, thousand euros", parts)
                .ok()?,
            cities: SlopeState::new("compare-cities", title, times, changes).ok()?,
            orders: CalendarHeatmapState::new("compare-orders", "Orders per day", days),
            said: [
                "Choose a part with the arrow keys or the pointer.".into(),
                "Choose a line with the arrow keys or the pointer.".into(),
                "The arrow keys go by day and by week.".into(),
            ],
        })
    }
}

/// Puts the bars of the quarters together in another way.
fn stack(g: &mut Gallery, at: usize) {
    let Some((_, stacking)) = STACKING.get(at) else {
        return;
    };
    let spec = g.tabled.read("compare-quarters");
    let spec = spec.map(|rows| quarters(&rows, *stacking));
    let compare = own_mut(g);
    if let Some(spec) = spec
        && compare.charts[0].set_spec(spec).is_ok()
    {
        compare.stacking = at;
        compare.charts[0].reset_viewport();
    }
}

/// The state of the page. The page asks only while the charts are there.
fn own(g: &Gallery) -> &Compare {
    g.compare.as_deref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Compare {
    g.compare.as_deref_mut().unwrap_or_else(|| unreachable!())
}

fn table(on: bool) -> String {
    if on { "Table shown" } else { "Chart shown" }.into()
}

/// A chart with its table, by its place among [`TABLES`].
fn framed(state: &Gallery, k: &Kit, lead: &str, chart: El, at: usize, below: Option<El>) -> El {
    let chart = col().h(HEIGHT).self_stretch().child(chart);
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(if at < MOVED {
            tabled::movable(state, k, TABLES[at].id, chart)
        } else {
            tabled::beside(state, k, TABLES[at].id, chart)
        })
        .children(below)
}

/// The quarters, with the choice how their bars stand.
pub fn stacked(state: &Gallery, k: &Kit) -> El {
    let Some(compare) = &state.compare else {
        return col();
    };
    let titles = STACKING.map(|(title, _)| title);
    let mut choice = SegmentedControl::new(&titles, Some(compare.stacking))
        .label("How the bars stand")
        .key("compare/stacking")
        .width(Some(CHOICE));
    for at in 0..titles.len() {
        choice = choice.segment_key(at, format!("compare/stacking/{at}"));
    }
    let choice = choice.on_pick(|g: &mut Gallery, at, _| stack(g, at));
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(layout::controls(k, [choice.build(k)]))
        .child(chart::<0>(state, k))
}

/// The teams (1), the hours (2) or the projects (3).
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    if state.compare.is_none() {
        return col();
    }
    let lead = [
        "The height is the whole; the tooltip gives each part and its share.",
        "Bars from left to right leave room for long names.",
        "The line joins the two values of a team.",
        "The area of a bubble is the budget.",
    ][N];
    let order = if N == 3 {
        Order::Grouped
    } else {
        Order::Listed
    };
    let chart = ChartView::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N])
        .on_move(move |g, moved, _| {
            tabled::moved(g, TABLES[N].id, order, moved.series.as_str(), &moved);
        })
        .build(state, k);
    let key = format!("compare/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    framed(state, k, lead, chart, N, None)
}

/// The costs as a donut.
pub fn donut(state: &Gallery, k: &Kit) -> El {
    let Some(compare) = &state.compare else {
        return col();
    };
    let chart = DonutChart::new(|g| &own(g).costs, |g| &mut own_mut(g).costs)
        .on_event(|g: &mut Gallery, event, _| {
            let compare = own_mut(g);
            compare.said[0] = match event {
                DonutEvent::Activated(Some(id)) => format!("Chosen: {}", id.as_str()),
                DonutEvent::Activated(None) => "Chosen: the small parts".into(),
                DonutEvent::TableToggled(on) => table(on),
                // Also what a later version adds.
                _ => return,
            };
        })
        .build(state, k);
    let lead = "The smallest parts are one; the table has all of them.";
    let chart = export::on(state, k, "compare/costs", |g| &own(g).costs, chart);
    let said = note(k, "compare/costs", &compare.said[0]);
    framed(state, k, lead, chart, 4, Some(said))
}

/// The cities as a slope chart.
pub fn slope(state: &Gallery, k: &Kit) -> El {
    let Some(compare) = &state.compare else {
        return col();
    };
    let chart = SlopeChart::new(|g| &own(g).cities, |g| &mut own_mut(g).cities)
        .on_event(|g: &mut Gallery, event, _| {
            let compare = own_mut(g);
            compare.said[1] = match event {
                SlopeEvent::Activated(id) => format!("Chosen: {}", id.as_str()),
                SlopeEvent::TableToggled(on) => table(on),
                // Also what a later version adds.
                _ => return,
            };
        })
        .build(state, k);
    let lead = "The largest rise and the largest fall stand out; the others are the ground to compare them with.";
    let chart = export::on(state, k, "compare/cities", |g| &own(g).cities, chart);
    let said = note(k, "compare/cities", &compare.said[1]);
    framed(state, k, lead, chart, 5, Some(said))
}

/// The orders as a calendar.
pub fn calendar(state: &Gallery, k: &Kit) -> El {
    let Some(compare) = &state.compare else {
        return col();
    };
    let chart = CalendarHeatmap::new(|g| &own(g).orders, |g| &mut own_mut(g).orders)
        .on_event(|g: &mut Gallery, event, _| {
            let compare = own_mut(g);
            compare.said[2] = match event {
                CalendarHeatmapEvent::Activated(day) => format!("Chosen: {day}"),
                CalendarHeatmapEvent::TableToggled(on) => table(on),
                // Also what a later version adds.
                _ => return,
            };
        })
        .build(state, k);
    let lead = "Saturdays are strong, and on Sundays the shop is closed.";
    let chart = export::on(state, k, "compare/orders", |g| &own(g).orders, chart);
    let said = note(k, "compare/orders", &compare.said[2]);
    framed(state, k, lead, chart, 6, Some(said))
}
