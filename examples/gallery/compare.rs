//! The page `compare`: stacked and horizontal bars, connected points, bubbles, a donut, a slope
//! chart and a calendar, from made-up data (`stacked-charts@v1`, `point-charts@v1`,
//! `calendar-heatmap@v1`).

use rune::{El, col};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, AxisSpec, Bubble, ChartSpec, DayValues, Mark, Series, SharePart, Stacking,
};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::{Date, Weekday};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::charts::{
    CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState, Change, ChartState, ChartView,
    DonutChart, DonutEvent, DonutState, SlopeChart, SlopeEvent, SlopeState,
};

use super::patterns::{note, words};
use super::{Gallery, export, layout, space};

const HEIGHT: f32 = 380.0;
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

fn quarters(stacking: Stacking) -> ChartSpec {
    ChartSpec::new(
        "Revenue by channel",
        axis("Quarter", names(&["Q1", "Q2", "Q3", "Q4"])),
        axis("Thousand euros", AxisKind::Linear),
    )
    .series(series("Shop", Mark::Bars, &[32.0, 28.0, 41.0, 46.0]))
    .series(series("Web", Mark::Bars, &[18.0, 26.0, 30.0, 39.0]))
    .series(series("Partners", Mark::Bars, &[12.0, 9.0, 14.0, 11.0]))
    .stacked(stacking)
}

fn teams() -> ChartSpec {
    let teams = [
        "Customer service and returns",
        "Research and development",
        "Marketing",
        "Finance",
        "Facilities",
    ];
    ChartSpec::new(
        "People by team",
        axis("Team", names(&teams)),
        axis("People", AxisKind::Linear),
    )
    .series(series("Office", Mark::Bars, &[42.0, 36.0, 21.0, 14.0, 6.0]))
    .series(series("Remote", Mark::Bars, &[18.0, 31.0, 12.0, 9.0, 0.0]))
    .horizontal()
    .stacked(Stacking::Values)
}

fn hours() -> ChartSpec {
    let teams = ["Support", "Sales", "Product", "Finance", "Marketing"];
    let before = [41.0, 44.0, 39.0, 38.0, 42.5];
    let after = [37.0, 39.0, 38.5, 40.0, 38.0];
    ChartSpec::new(
        "Working hours before and after",
        axis("Team", names(&teams)),
        axis("Hours per week", AxisKind::Linear),
    )
    .series(series("Before", Mark::Points, &before))
    .series(series("After", Mark::Points, &after))
    .horizontal()
    .connected()
}

fn projects() -> ChartSpec {
    let group = |name: &str, shift: f64, count: u32| {
        let of = |i: u32| {
            let at = f64::from(i);
            let x = (at * 0.618_034 + shift).fract() * 60.0 + 20.0;
            Bubble {
                x: x.round(),
                y: Some((x * 0.6 + (at * 0.75 + shift).fract() * 30.0).round()),
                size: ((at * 0.57 + shift).fract() * 90.0 + 4.0).round(),
            }
        };
        let all: Vec<Bubble> = (0..count).map(of).collect();
        Series::bubbles(Id::new(name), name, &all)
    };
    ChartSpec::new(
        "Projects by effort and gain",
        axis("Effort in days", AxisKind::Linear),
        axis("Gain in points", AxisKind::Linear),
    )
    .series(group("Product", 0.1, 9))
    .series(group("Internal", 0.4, 7))
    .size_title("Budget in thousand euros")
}

fn costs() -> Vec<SharePart> {
    [
        ("Staff", 412.0),
        ("Rent and energy", 138.0),
        ("Software", 74.0),
        ("Travel", 41.0),
        ("Marketing and events", 96.0),
        ("Training", 18.0),
        ("Insurance", 12.0),
        ("Postage", 3.0),
    ]
    .iter()
    .map(|&(name, value)| SharePart::new(Id::new(name), name, value))
    .collect()
}

fn cities() -> Vec<Change> {
    let city = |name: &str, before, after| Change::new(Id::new(name), name, before, after);
    vec![
        city("Hamburg", 62.0, 81.0).marked(),
        city("Berlin", 71.0, 74.0),
        city("Munich", 78.0, 77.0),
        city("Cologne", 55.0, 58.0),
        city("Frankfurt am Main", 69.0, 51.0).marked(),
        city("Leipzig", 48.0, 60.0),
        city("Bremen", 57.0, 57.0),
    ]
}

/// The orders of a shop that is closed on Sundays.
fn orders() -> Option<DayValues> {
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
    let values: Vec<_> = open.map(|day| (day, value(day))).collect();
    DayValues::new(from, to, &values).ok()
}

impl Compare {
    /// The charts as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Compare> {
        let all = || -> Result<[ChartState; 4], ModelError> {
            Ok([
                ChartState::new("compare-quarters", quarters(STACKING[0].1))?,
                ChartState::new("compare-teams", teams())?,
                ChartState::new("compare-hours", hours())?,
                ChartState::new("compare-projects", projects())?,
            ])
        };
        let times = ["2024".to_owned(), "2026".to_owned()];
        let title = "Satisfaction by city, points of 100";
        Some(Compare {
            charts: all().ok()?,
            stacking: 0,
            costs: DonutState::new("compare-costs", "Costs of a year, thousand euros", costs())
                .ok()?,
            cities: SlopeState::new("compare-cities", title, times, cities()).ok()?,
            orders: CalendarHeatmapState::new("compare-orders", "Orders per day", orders()?),
            said: [
                "Choose a part with the arrow keys or the pointer.".into(),
                "Choose a line with the arrow keys or the pointer.".into(),
                "The arrow keys go by day and by week.".into(),
            ],
        })
    }
}

impl Compare {
    /// Puts the bars of the quarters together in another way.
    fn stack(&mut self, at: usize) {
        if let Some((_, stacking)) = STACKING.get(at)
            && self.charts[0].set_spec(quarters(*stacking)).is_ok()
        {
            self.stacking = at;
            self.charts[0].reset_viewport();
        }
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

fn framed(k: &Kit, lead: &str, chart: El, below: Option<El>) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(HEIGHT).self_stretch().child(chart))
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
    let choice = choice.on_pick(|g: &mut Gallery, at, _| own_mut(g).stack(at));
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
    let chart =
        ChartView::new(|g| &own(g).charts[N], |g| &mut own_mut(g).charts[N]).build(state, k);
    let key = format!("compare/{N}");
    let chart = export::on(state, k, &key, |g| &own(g).charts[N], chart);
    framed(k, lead, chart, None)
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
    let lead = "The three smallest parts are one; the table has all of them.";
    let chart = export::on(state, k, "compare/costs", |g| &own(g).costs, chart);
    let said = note(k, "compare/costs", &compare.said[0]);
    framed(k, lead, chart, Some(said))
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
    let lead = "Two cities stand out; the others are the ground to compare them with.";
    let chart = export::on(state, k, "compare/cities", |g| &own(g).cities, chart);
    let said = note(k, "compare/cities", &compare.said[1]);
    framed(k, lead, chart, Some(said))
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
    framed(k, lead, chart, Some(said))
}
