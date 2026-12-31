//! The donut, the slope chart and the calendar without a window (`point-charts@v1`,
//! `calendar-heatmap@v1`). It also writes pictures to `target/gallery/chart-whole/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "charts-core")]

mod chart_support;

use chart_support::{App, Stage, axis, cat, id, points, series};
use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{AxisKind, ChartSpec, Mark, SharePart};
use rune_kit_extended::rune::Key;
use rune_kit_extended::view::charts::{
    Change, ChartState, ChartView, DonutChart, DonutEvent, DonutState, SlopeChart, SlopeEvent,
    SlopeState,
};

type Donut = Stage<DonutState, DonutEvent>;
type Slope = Stage<SlopeState, SlopeEvent>;

fn parts() -> Vec<SharePart> {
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
    .map(|&(name, value)| SharePart::new(id(name), name, value))
    .collect()
}

fn donut(parts: Vec<SharePart>) -> Donut {
    let state = DonutState::new("donut", "Costs in 2026, thousand euros", parts).unwrap();
    Stage::new(state, |s, kit| {
        DonutChart::new(|s: &App<DonutState, DonutEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn changes() -> Vec<Change> {
    let all = [
        ("Hamburg", 62.0, 81.0, true),
        ("Berlin", 71.0, 74.0, false),
        ("München", 78.0, 77.0, false),
        ("Köln", 55.0, 58.0, false),
        ("Frankfurt am Main", 69.0, 51.0, true),
        ("Leipzig", 48.0, 60.0, false),
        ("Bremen", 57.0, 57.0, false),
    ];
    all.iter()
        .map(|&(name, before, after, marked)| {
            let change = Change::new(id(name), name, before, after);
            if marked { change.marked() } else { change }
        })
        .collect()
}

fn slope() -> Slope {
    let times = ["2024".to_owned(), "2026".to_owned()];
    let state = SlopeState::new("slope", "Satisfaction by city", times, changes()).unwrap();
    Stage::new(state, |s, kit| {
        SlopeChart::new(|s: &App<SlopeState, SlopeEvent>| &s.chart, |s| &mut s.chart)
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
    })
}

fn dots() -> Stage<ChartState, ()> {
    let names = ["Support", "Sales", "Product", "Finance"];
    let spec = ChartSpec::new(
        "Working hours before and after",
        axis("Team", cat(&names)),
        axis("Hours per week", AxisKind::Linear),
    )
    .series(series(
        "before",
        Mark::Points,
        points(&[41.0, 44.0, 39.0, 38.0]),
    ))
    .series(series(
        "after",
        Mark::Points,
        points(&[37.0, 39.0, 38.5, 40.0]),
    ))
    .horizontal()
    .connected();
    Stage::new(ChartState::new("dots", spec).unwrap(), |s, kit| {
        ChartView::new(|s: &App<ChartState, ()>| &s.chart, |s| &mut s.chart).build(s, kit)
    })
}

#[cfg(feature = "charts-statistical")]
mod days {
    use super::{App, Stage};
    use rune_kit_extended::model::chart::{ColorScale, DayValues};
    use rune_kit_extended::model::time::{Date, Weekday};
    use rune_kit_extended::rune::Key;
    use rune_kit_extended::view::charts::{
        CalendarHeatmap, CalendarHeatmapEvent, CalendarHeatmapState,
    };

    type Calendar = Stage<CalendarHeatmapState, CalendarHeatmapEvent>;

    pub(super) fn day(text: &str) -> Date {
        Date::parse(text).unwrap()
    }

    /// Orders of a shop that is closed on Sundays.
    pub(super) fn values(from: &str, to: &str) -> DayValues {
        let (from, to) = (day(from), day(to));
        let days = (from.day_number()..=to.day_number()).filter_map(Date::from_day_number);
        let open = days.filter(|d| d.weekday() != Weekday::Sunday);
        let value = |d: Date| {
            let n = d.day_number() as f64;
            let week = if d.weekday() == Weekday::Saturday {
                25.0
            } else {
                0.0
            };
            (40.0 + 22.0 * (n / 58.0).sin() + 12.0 * (n * 1.7).sin() + week).round()
        };
        let all: Vec<_> = open.map(|d| (d, value(d))).collect();
        DayValues::new(from, to, &all).unwrap()
    }

    pub(super) fn calendar(days: DayValues, scale: ColorScale) -> Calendar {
        let state = CalendarHeatmapState::new("days", "Orders per day", days).scale(scale);
        Stage::new(state, |s, kit| {
            CalendarHeatmap::new(
                |s: &App<CalendarHeatmapState, CalendarHeatmapEvent>| &s.chart,
                |s| &mut s.chart,
            )
            .on_event(|s, event, _| s.events.push(event))
            .build(s, kit)
        })
    }

    #[test]
    fn cal010_arrows_go_as_the_days_stand() {
        let mut page = calendar(values("2026-01-01", "2026-12-31"), ColorScale::Sequential);
        page.focus("days/plot");
        page.press(Key::Home);
        assert_eq!(page.said(), ["Thu 1 Jan 2026: 63"]);
        page.press(Key::Right);
        assert_eq!(page.rt.state.chart.current(), Some(day("2026-01-08")));
        page.press(Key::Down);
        assert_eq!(page.rt.state.chart.current(), Some(day("2026-01-09")));
        page.press(Key::PageDown);
        assert_eq!(page.rt.state.chart.current(), Some(day("2026-02-06")));
        page.press(Key::End);
        page.press(Key::Right);
        assert_eq!(page.rt.state.chart.current(), Some(day("2026-12-31")));
        page.press(Key::Enter);
        assert_eq!(
            page.events(),
            [CalendarHeatmapEvent::Activated(day("2026-12-31"))]
        );
    }

    #[test]
    fn cal003_a_day_without_a_value_is_no_zero() {
        let mut page = calendar(values("2026-01-01", "2026-01-31"), ColorScale::Sequential);
        assert!(page.texts("days").contains(&"No value".to_owned()));
        page.focus("days/plot");
        page.press(Key::Home);
        for _ in 0..3 {
            page.press(Key::Down);
        }
        assert_eq!(
            page.said().last().map(String::as_str),
            Some("Sun 4 Jan 2026: No value")
        );
        page.press(Key::Text("t".into()));
        page.settle();
        let table = page.texts("days/table");
        assert!(table.contains(&"Sun 4 Jan 2026".to_owned()), "{table:?}");
        assert_eq!(page.events(), [CalendarHeatmapEvent::TableToggled(true)]);
    }

    #[test]
    fn cal005_new_days_keep_the_current_one() {
        let mut state = CalendarHeatmapState::new("d", "", values("2026-01-01", "2026-01-31"));
        assert_eq!(state.current(), None);
        state.set_days(values("2026-02-01", "2026-02-28"));
        assert_eq!(state.current(), None);
        let mut page = calendar(values("2026-01-01", "2026-01-31"), ColorScale::Sequential);
        page.focus("days/plot");
        page.press(Key::End);
        let chart = &mut page.rt.state.chart;
        chart.set_days(values("2026-01-20", "2026-02-28"));
        assert_eq!(chart.current(), Some(day("2026-01-31")));
        chart.set_days(values("2026-02-01", "2026-02-28"));
        assert_eq!(chart.current(), None);
    }

    #[test]
    fn pictures_of_days() {
        let year = values("2026-01-01", "2026-12-31");
        calendar(year, ColorScale::Sequential).save("chart-whole", "days-year");
        let quarter = values("2026-04-01", "2026-06-30");
        calendar(quarter, ColorScale::Diverging { middle: 40.0 })
            .save("chart-whole", "days-quarter");
        let long = values("2024-07-01", "2026-12-31");
        calendar(long, ColorScale::Sequential).save("chart-whole", "days-long");
        let mut read = calendar(values("2026-01-01", "2026-12-31"), ColorScale::Sequential);
        read.focus("days/plot");
        read.press(Key::Home);
        read.press(Key::PageDown);
        read.save("chart-whole", "days-read");
    }
}

#[test]
fn pictures() {
    donut(parts()).save("chart-whole", "donut");
    donut(parts()[..3].to_vec()).save("chart-whole", "donut-few");
    donut(Vec::new()).save("chart-whole", "donut-empty");
    slope().save("chart-whole", "slope");
    dots().save("chart-whole", "dots");
}

#[test]
fn ptc011_the_small_parts_are_one_and_the_table_has_all() {
    let mut page = donut(parts());
    let texts = page.texts("donut");
    assert!(texts.contains(&"Other".to_owned()) && !texts.contains(&"Postage".to_owned()));
    page.focus("donut/plot");
    page.press(Key::End);
    assert_eq!(page.said(), ["Other: 33 (4.2 %)"]);
    page.press(Key::Enter);
    page.press(Key::Home);
    page.press(Key::Enter);
    assert_eq!(
        page.events(),
        [
            DonutEvent::Activated(None),
            DonutEvent::Activated(Some(id("Staff")))
        ]
    );
    page.press(Key::Text("t".into()));
    page.settle();
    assert!(page.texts("donut/table").contains(&"Postage".to_owned()));
}

#[test]
fn ptc012_parts_are_refused() {
    let of = |parts| DonutState::new("d", "", parts).map(|_| ());
    let part = |name: &str, value| SharePart::new(id(name), name, value);
    assert_eq!(of(vec![part("a", -1.0)]), Err(ModelError::InvalidDomain));
    assert!(matches!(
        of(vec![part("a", 1.0), part("a", 1.0)]),
        Err(ModelError::DuplicateId { .. })
    ));
    assert_eq!(of(Vec::new()), Ok(()));
}

#[test]
fn ptc014_the_pointer_finds_ring_and_list() {
    let mut page = donut(parts());
    // The right side of the ring is the first and largest part.
    page.press_at("donut/area", [0.38, 0.5]);
    assert_eq!(page.events(), [DonutEvent::Activated(Some(id("Staff")))]);
    page.hover("donut/area", [0.6, 0.53]);
    // The middle shows what the list line is about.
    let count = |page: &Donut, t: &str| page.texts("donut").iter().filter(|x| *x == t).count();
    assert_eq!(count(&page, "Travel"), 2);
}

#[test]
fn ptc020_only_points_of_categories_are_connected() {
    let spec = |mark| {
        ChartSpec::new("", axis("", cat(&["a", "b"])), axis("", AxisKind::Linear))
            .series(series("one", mark, points(&[1.0, 2.0])))
            .connected()
    };
    assert!(ChartState::new("c", spec(Mark::Points)).is_ok());
    assert!(ChartState::new("c", spec(Mark::Bars)).is_err());
}

#[test]
fn ptc031_a_line_says_both_values_and_the_change() {
    let mut page = slope();
    page.focus("slope/plot");
    page.press(Key::Home);
    assert_eq!(page.said(), ["Hamburg: 62 to 81, +19"]);
    page.press(Key::End);
    page.press(Key::Enter);
    assert_eq!(
        page.events(),
        [SlopeEvent::Activated(id("Frankfurt am Main"))]
    );
    page.press(Key::Text("t".into()));
    page.settle();
    let table = page.texts("slope/table");
    assert!(table.contains(&"\u{2212}18".to_owned()), "{table:?}");
}

#[test]
fn ptc034_no_two_labels_cover_each_other() {
    let of = |i: u32| {
        Change::new(
            id(&i.to_string()),
            format!("Line {i}"),
            5.0,
            f64::from(i % 3),
        )
    };
    let mut page = slope();
    let all = (0..60).map(of).collect();
    page.rt.state.chart.set_changes(all).unwrap();
    page.settle();
    let shown = page.texts("slope").len();
    // As many as fit at both ends, and not all.
    page.save("chart-whole", "slope-many");
    assert!(shown > 20 && shown < 100, "{shown}");
}

#[test]
fn ptc016_a_finger_hits_each_line_of_the_list() {
    let mut page = donut(parts());
    page.rt.state.touch = true;
    page.resize((760, 440));
    page.settle();
    let area = page.rect("donut/area");
    // The list stands in the middle of the height: 6 lines of 44 points.
    let count = 6.0;
    let top = (area[3] - count * 44.0) / 2.0;
    for (line, part) in parts().iter().take(2).enumerate() {
        for within in [3.0, 41.0] {
            let y = top + line as f32 * 44.0 + within;
            page.press_at("donut/area", [0.8, y / area[3]]);
            let chosen = DonutEvent::Activated(Some(part.id.clone()));
            assert_eq!(page.events(), [chosen], "{line} {within}");
        }
    }
    page.save("chart-whole", "donut-touch");
}
