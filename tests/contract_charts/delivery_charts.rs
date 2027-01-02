//! `delivery-charts@v1`: records, sprint, flow, cycle time and throughput, and the views (J1 to J3).

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::chart::{
    BurnValues, ChartSpec, Delivery, DeliveryRange, Fault, FlowDay, Grain, Measure, PERCENTILES,
    WorkItem, day_of,
};
use rune_kit_extended::model::plot::StrokePattern;
use rune_kit_extended::model::time::{Date, Instant, WorkCalendar, Zone};
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Color, Cx, El, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartState, FlowChart, FlowEvent, FlowState, burn_down_spec, burn_up_spec, cycle_time_spec,
    delivery_notes, throughput_spec,
};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::stories::stories;
use rune_kit_extended::view::tokens::ChartTokens;

use crate::common::{
    Host, Shot, all_texts, close, counts, facts, fixed, holds, id, named, one_color, only,
    open_chart, open_with, press_at, said, says, shown, taken, translated, words,
};
use crate::support::{click, press, rect, settle, tab_to, type_text};

const SIZE: (f32, f32) = (640.0, 400.0);

/// A day of March 2026; the 2nd is a Monday.
fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn item(name: &str, created: i8) -> WorkItem {
    WorkItem::new(id(name), march(created))
}

fn range(from: i8, to: i8, as_of: i8) -> DeliveryRange {
    DeliveryRange {
        from: march(from),
        to: march(to),
        as_of: march(as_of),
    }
}

/// The sprint of J1, from Thursday the 5th to Monday the 9th, known up to Sunday the 8th.
fn sprint() -> Vec<WorkItem> {
    vec![
        item("a", 1).started(march(2)).finished(march(4)),
        item("b", 1).started(march(5)).finished(march(6)),
        item("c", 1),
        item("d", 6),
        item("e", 1).removed(march(7)),
        item("f", 1).started(march(8)).finished(march(9)),
        item("g", 10),
        item("h", 5),
    ]
}

fn delivery(items: &[WorkItem]) -> Delivery {
    Delivery::new(items, range(5, 9, 8), Measure::Items).unwrap()
}

fn texts() -> Messages {
    Messages::default()
}

/// `DLV-001`: what a record holds.
#[test]
fn dlv001_a_record_holds_days_and_points() {
    let found = item("a", 1)
        .started(march(2))
        .finished(march(4))
        .removed(march(6))
        .points(3.0)
        .reopened();
    assert_eq!((found.id.clone(), found.created), (id("a"), march(1)));
    let days = (found.started, found.finished, found.removed);
    assert_eq!(days, (Some(march(2)), Some(march(4)), Some(march(6))));
    assert_eq!((found.points, found.reopened), (Some(3.0), true));
    let plain = item("b", 1);
    assert_eq!(
        (plain.started, plain.points, plain.reopened),
        (None, None, false)
    );
}

/// `DLV-002`: the day of an instant in a named zone.
#[test]
fn dlv002_an_instant_has_a_day_in_each_zone() {
    // Half past eleven at night in Greenwich is the next day in Berlin and the same in New York.
    let late = Instant::parse("2026-03-01T23:30:00Z").unwrap();
    let day = |zone| day_of(late, &Zone::new(zone).unwrap());
    assert_eq!(day("Europe/Berlin"), Some(march(2)));
    assert_eq!(day("America/New_York"), Some(march(1)));
    assert_eq!(day_of(late, &Zone::utc()), Some(march(1)));
}

/// `DLV-003`: the range with both ends, the day of knowledge and the measure; none may be before `from`.
#[test]
fn dlv003_the_range_is_checked() {
    let found = delivery(&sprint());
    assert_eq!(
        (found.range(), found.measure()),
        (range(5, 9, 8), Measure::Items)
    );
    for wrong in [range(5, 4, 8), range(5, 9, 4)] {
        let found = Delivery::new(&[], wrong, Measure::Items)
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(found, ModelError::InvalidInterval { .. }),
            "{found:?}"
        );
    }
    assert!(Delivery::new(&[], range(5, 5, 5), Measure::Items).is_ok());
}

/// `DLV-004`: what is after `as_of` has not happened; records created later are counted in the report.
#[test]
fn dlv004_later_days_have_not_happened() {
    let found = delivery(&sprint());
    assert_eq!((found.audit().later, found.audit().counted), (1, 7));
    // `f` is finished on the 9th only, so it is in progress on the 8th.
    let last = found.flow().pop().unwrap();
    assert_eq!((last.date, last.progress), (march(8), 1.0));
}

/// `DLV-005`, J1: contradicting records are left out of all charts and listed with the reason.
#[test]
fn dlv005_contradicting_records_are_left_out() {
    let bad = [
        (item("s", 4).started(march(3)), Fault::StartedBeforeCreated),
        (
            item("f", 4).finished(march(3)),
            Fault::FinishedBeforeCreated,
        ),
        (
            item("o", 1).started(march(4)).finished(march(3)),
            Fault::FinishedBeforeStarted,
        ),
        (item("r", 4).removed(march(3)), Fault::RemovedBeforeCreated),
        (
            item("w", 1).removed(march(3)).started(march(4)),
            Fault::WorkedAfterRemoval,
        ),
        (
            item("x", 1)
                .started(march(1))
                .removed(march(3))
                .finished(march(4)),
            Fault::WorkedAfterRemoval,
        ),
    ];
    let mut items = vec![item("good", 4).started(march(4)).finished(march(4))];
    items.extend(bad.iter().map(|(item, _)| item.clone()));
    let found = delivery(&items);
    let wanted: Vec<(Id, Fault)> = bad.iter().map(|(i, f)| (i.id.clone(), *f)).collect();
    assert_eq!(found.audit().left_out, wanted);
    assert_eq!(found.audit().counted, 1);
    assert!(
        found
            .flow()
            .iter()
            .all(|d| (d.total(), d.done) == (1.0, 1.0))
    );
    assert_eq!(
        found.burn(&WorkCalendar::default())[0]
            .actual
            .unwrap()
            .scope,
        1.0
    );

    let items = [
        item("a", 1).points(-1.0),
        item("b", 1).points(f64::NAN),
        item("c", 1).points(2.0),
    ];
    let found = Delivery::new(&items, range(5, 9, 8), Measure::Points).unwrap();
    let wanted = [(id("a"), Fault::BadPoints), (id("b"), Fault::BadPoints)];
    assert_eq!(found.audit().left_out, wanted);
    assert!(
        delivery(&items).audit().left_out.is_empty(),
        "points do not matter for items"
    );
}

/// `DLV-006`: reopened records, finished ones without a start, and those without points.
#[test]
fn dlv006_the_report_lists_what_is_unusual() {
    let items = [
        item("a", 1).started(march(2)).reopened().points(5.0),
        item("b", 1).finished(march(5)),
        item("c", 1).points(3.0),
    ];
    let found = Delivery::new(&items, range(5, 9, 8), Measure::Points).unwrap();
    let audit = found.audit();
    assert_eq!(audit.reopened, [id("a")]);
    assert_eq!(audit.without_start, [id("b")]);
    assert_eq!(audit.without_points, [id("b")]);
    assert!(audit.left_out.is_empty());
    assert_eq!(found.flow()[0].total(), 8.0, "no points count as zero");
    assert!(delivery(&items).audit().without_points.is_empty());
}

/// `DLV-007`: finished work stays when it is removed on that day or later.
#[test]
fn dlv007_finished_work_stays() {
    let items = [
        item("a", 1)
            .started(march(2))
            .finished(march(6))
            .removed(march(6)),
        item("b", 1)
            .started(march(2))
            .finished(march(6))
            .removed(march(7)),
    ];
    let found = delivery(&items);
    assert!(found.audit().left_out.is_empty());
    let last = found.flow().pop().unwrap();
    assert_eq!((last.done, last.total()), (2.0, 2.0));
    let burn = found.burn(&WorkCalendar::default());
    let last = burn.iter().filter_map(|d| d.actual).next_back().unwrap();
    assert_eq!((last.scope, last.done, last.removed), (2.0, 2.0, 0.0));
}

/// `DLV-010`, `DLV-011`, `DLV-013`, J1, the quality of correctness. The first value, of the 4th, has the
/// scope with `h` of the 5th: a, b, c, e, f, h. The sums of what was added and removed after the 5th are read
/// as those up to the end of the day.
#[test]
fn dlv010_the_sprint_has_the_values_computed_by_hand() {
    let found = delivery(&sprint()).burn(&WorkCalendar::default());
    let dates: Vec<_> = found.iter().map(|d| d.date).collect();
    assert_eq!(dates, [4, 5, 6, 7, 8, 9].map(march));
    let day = |scope, done, added, removed| {
        Some(BurnValues {
            scope,
            done,
            remaining: scope - done,
            added,
            removed,
        })
    };
    let wanted = [
        day(6.0, 1.0, 0.0, 0.0),
        day(6.0, 1.0, 0.0, 0.0),
        day(7.0, 2.0, 1.0, 0.0),
        day(6.0, 2.0, 1.0, 1.0),
        day(6.0, 2.0, 1.0, 1.0),
        None,
    ];
    let actual: Vec<_> = found.iter().map(|d| d.actual).collect();
    assert_eq!(actual, wanted);
}

/// `DLV-012`, `DLV-013`: 5 remain; Thursday, Friday and Monday are working days, so each takes 5 / 3.
#[test]
fn dlv012_the_ideal_line_falls_on_working_days() {
    let found = delivery(&sprint()).burn(&WorkCalendar::default());
    let third = 5.0 / 3.0;
    let wanted = [5.0, 2.0 * third, third, third, third, 0.0];
    for (day, wanted) in found.iter().zip(wanted) {
        close(day.ideal.unwrap(), wanted, 1e-12);
    }
    let free = WorkCalendar::new(&[]);
    assert!(
        delivery(&sprint())
            .burn(&free)
            .iter()
            .all(|d| d.ideal.is_none())
    );
    let holiday = WorkCalendar::default().holiday(march(6));
    let found = delivery(&sprint()).burn(&holiday);
    let ideal: Vec<_> = found.iter().map(|d| d.ideal.unwrap()).collect();
    for (found, wanted) in ideal.iter().zip([5.0, 2.5, 2.5, 2.5, 2.5, 0.0]) {
        close(*found, wanted, 1e-12);
    }
}

fn flow_day(day: i8, waiting: f64, progress: f64, done: f64) -> FlowDay {
    FlowDay {
        date: march(day),
        waiting,
        progress,
        done,
    }
}

/// `DLV-020`, `DLV-021`, J2: every item is in one band on every day, and the days end at `as_of`.
#[test]
fn dlv020_each_item_is_in_one_band() {
    let found = delivery(&sprint()).flow();
    let wanted = [
        flow_day(5, 4.0, 1.0, 1.0),
        flow_day(6, 5.0, 0.0, 2.0),
        flow_day(7, 4.0, 0.0, 2.0),
        flow_day(8, 3.0, 1.0, 2.0),
    ];
    assert_eq!(found, wanted);
    let still = Delivery::new(&[item("a", 1)], range(5, 7, 20), Measure::Items).unwrap();
    let wanted = [5, 6, 7].map(|d| flow_day(d, 1.0, 0.0, 0.0));
    assert_eq!(
        still.flow(),
        wanted,
        "a day without a change repeats the day before"
    );
}

/// `DLV-030`, `DLV-031`, J3: from the 2nd to the 6th are 5 days. Of 1, 2, 3, 5, 9 the median is 3 and 85 % is
/// at h = 3.4, so 5 + 0.4 * 4 = 6.6.
#[test]
fn dlv030_cycle_times_and_percentiles() {
    let worked =
        |name: &str, from: i8, to: i8| item(name, 1).started(march(from)).finished(march(to));
    let items = [
        worked("a", 10, 10),
        worked("b", 10, 11),
        worked("c", 9, 11),
        worked("d", 8, 12),
        worked("e", 4, 12),
        worked("early", 2, 4),
        item("none", 1).finished(march(11)),
        worked("later", 10, 15),
    ];
    let found = Delivery::new(&items, range(5, 20, 14), Measure::Items).unwrap();
    let times = found.cycle_times(&[0.0, 50.0, 85.0, 100.0]).unwrap();
    let mut days: Vec<_> = times
        .points
        .iter()
        .map(|p| (p.id.to_string(), p.days))
        .collect();
    days.sort();
    let wanted = [("a", 1), ("b", 2), ("c", 3), ("d", 5), ("e", 9)];
    assert_eq!(days, wanted.map(|(name, days)| (name.to_owned(), days)));
    for ((p, value), wanted) in times.percentiles.iter().zip([1.0, 3.0, 6.6, 9.0]) {
        close(*value, wanted, 1e-12);
        assert!([0.0, 50.0, 85.0, 100.0].contains(p));
    }
    assert_eq!(PERCENTILES, [50.0, 70.0, 85.0, 95.0]);
    let none = delivery(&[item("a", 1)]).cycle_times(&PERCENTILES).unwrap();
    assert!(none.points.is_empty() && none.percentiles.is_empty());
}

/// `DLV-032`, J3: per day and per ISO week with the empty ones; a week that is cut is partial.
#[test]
fn dlv032_throughput_has_empty_periods() {
    let done = |name: &str, day: i8| item(name, 1).started(march(2)).finished(march(day));
    let items = [
        done("a", 6),
        done("b", 7),
        done("c", 16),
        done("d", 17),
        done("e", 18),
    ];
    let found = Delivery::new(&items, range(5, 22, 17), Measure::Items).unwrap();
    let days = found.throughput(Grain::Day);
    let values: Vec<_> = days.iter().map(|d| d.value).collect();
    let wanted = [
        0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    ];
    assert_eq!(values, wanted, "the 5th to the 17th");
    assert_eq!((days[0].first, days[12].first), (march(5), march(17)));
    // 2026-03-02 begins week 10: 1 January is a Thursday, so week 1 begins on 29 December.
    let weeks: Vec<_> = found
        .throughput(Grain::Week)
        .iter()
        .map(|w| (w.iso.unwrap(), w.value, w.partial))
        .collect();
    let wanted = [
        ((2026, 10), 2.0, true),
        ((2026, 11), 0.0, false),
        ((2026, 12), 2.0, true),
    ];
    assert_eq!(weeks, wanted);
    // The first days of 2027 belong to week 53 of 2026.
    let day = |y, m, d| Date::new(y, m, d).unwrap();
    let turn = DeliveryRange {
        from: day(2026, 12, 28),
        to: day(2027, 1, 3),
        as_of: day(2027, 1, 3),
    };
    let found = Delivery::new(&[], turn, Measure::Items)
        .unwrap()
        .throughput(Grain::Week);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].iso, found[0].partial), (Some((2026, 53)), false));
}

/// `DLV-050`, the quality of capacity: exactly the limits are accepted, one more is refused.
#[test]
fn dlv050_records_and_days_are_limited() {
    let items = |count: u32| -> Vec<_> { (0..count).map(|n| item(&n.to_string(), 1)).collect() };
    let error = |items: &[WorkItem], range| {
        Delivery::new(items, range, Measure::Items)
            .map(|_| ())
            .unwrap_err()
    };
    let all = items(100_000);
    assert!(Delivery::new(&all, range(5, 9, 8), Measure::Items).is_ok());
    let limit = ModelError::LimitExceeded {
        limit: "delivery.items",
    };
    assert_eq!(error(&items(100_001), range(5, 9, 8)), limit);
    let days = |count: i64| DeliveryRange {
        from: march(5),
        to: Date::from_day_number(march(5).day_number() + count - 1).unwrap(),
        as_of: march(5),
    };
    assert!(Delivery::new(&[], days(3660), Measure::Items).is_ok());
    let limit = ModelError::LimitExceeded {
        limit: "delivery.days",
    };
    assert_eq!(error(&[], days(3661)), limit);
}

/// `DLV-050`: repeated identities, percentiles, sums and bands that cannot be shown.
#[test]
fn dlv050_wrong_data_are_refused() {
    let twice = [item("a", 1), item("a", 2)];
    let found = Delivery::new(&twice, range(5, 9, 8), Measure::Items).map(|_| ());
    assert_eq!(found, Err(ModelError::DuplicateId { id: id("a") }));
    for wrong in [-0.1, 100.1, f64::NAN] {
        let found = delivery(&sprint()).cycle_times(&[50.0, wrong]).map(|_| ());
        assert_eq!(found, Err(ModelError::InvalidDomain), "{wrong}");
    }
    let large = [item("a", 1).points(f64::MAX), item("b", 1).points(f64::MAX)];
    let found = Delivery::new(&large, range(5, 9, 8), Measure::Points).map(|_| ());
    assert_eq!(found, Err(ModelError::Overflow));
    let huge = vec![flow_day(5, f64::MAX, f64::MAX, f64::MAX)];
    let found = FlowState::new("w", huge).map(|_| ());
    assert_eq!(found, Err(ModelError::InvalidDomain));
}

/// The values of the series whose title has the texts of a template.
#[track_caller]
fn line(spec: &ChartSpec, title: &str) -> Vec<f64> {
    let parts = fixed(title);
    let found = spec
        .all_series()
        .iter()
        .find(|s| parts.iter().all(|p| s.title.contains(p)));
    let found = found.unwrap_or_else(|| panic!("{title} in {:?}", spec.all_series()));
    found.samples.iter().filter_map(|s| s.y).collect()
}

/// `DLV-040`, `DLV-011`, `DLV-012`, J1: burn-down and burn-up are charts of `core-charts` with the scope.
#[test]
fn dlv040_burn_charts_show_scope_and_ideal_line() {
    let days = delivery(&sprint()).burn(&WorkCalendar::default());
    let down = burn_down_spec("Sprint", &days, Measure::Items, &texts());
    assert_eq!(
        line(&down, &texts().delivery_remaining),
        [5.0, 5.0, 5.0, 4.0, 4.0]
    );
    assert_eq!(
        line(&down, &texts().delivery_scope),
        [6.0, 6.0, 7.0, 6.0, 6.0]
    );
    let ideal = line(&down, &texts().delivery_ideal);
    assert_eq!((ideal[0], ideal[ideal.len() - 1]), (5.0, 0.0));
    let up = burn_up_spec("Sprint", &days, Measure::Items, &texts());
    assert_eq!(line(&up, &texts().delivery_done), [1.0, 1.0, 2.0, 2.0, 2.0]);
    assert_eq!(
        line(&up, &texts().delivery_scope),
        [6.0, 6.0, 7.0, 6.0, 6.0]
    );
    // From the first done value 1 to the first scope 6.
    let ideal = line(&up, &texts().delivery_ideal);
    close(ideal[0], 1.0, 1e-12);
    close(ideal[ideal.len() - 1], 6.0, 1e-12);
    for spec in [down, up] {
        let mut rt = open_chart(spec, SIZE);
        assert!(!named(&rt, "Sprint").description.is_empty());
        tab_to(&mut rt, "c/plot");
        let _ = said(&mut rt);
        press(&mut rt, Key::Right);
        assert!(!said(&mut rt).is_empty());
        rt.state.chart.set_table(true);
        settle(&mut rt);
    }
    // A scope that is no day and no other value of the table.
    let sized: Vec<_> = [item("a", 1).points(5.25), item("b", 1).points(2.0)].into();
    let found = Delivery::new(&sized, range(5, 9, 8), Measure::Points).unwrap();
    let days = found.burn(&WorkCalendar::default());
    for spec in [
        burn_down_spec("Sprint", &days, Measure::Points, &texts()),
        burn_up_spec("Sprint", &days, Measure::Points, &texts()),
    ] {
        assert_eq!(line(&spec, &texts().delivery_scope)[0], 7.25);
        let mut rt = open_chart(spec, SIZE);
        rt.state.chart.set_table(true);
        settle(&mut rt);
        counts(&shown(&rt), &["7.25"]);
    }
}

/// `DLV-040`, J3: the names of the percentile lines state the value; throughput has its empty week.
#[test]
fn dlv040_cycle_time_and_throughput_are_charts() {
    let items = [
        item("a", 1).started(march(5)).finished(march(6)),
        item("b", 1).started(march(2)).finished(march(16)),
    ];
    let found = Delivery::new(&items, range(5, 20, 20), Measure::Items).unwrap();
    // 2 and 15 days; 85 %: 2 + 0.85 * 13 = 13.05.
    let times = found.cycle_times(&[85.0]).unwrap();
    close(times.percentiles[0].1, 13.05, 1e-12);
    let spec = cycle_time_spec("Cycle", &times, &texts());
    let names: Vec<_> = spec.all_series().iter().map(|s| s.title.clone()).collect();
    let named = names.iter().any(|n| n.contains("85") && n.contains("13"));
    assert!(named, "{names:?}");
    let points: Vec<f64> = spec.all_series()[0]
        .samples
        .iter()
        .filter_map(|s| s.y)
        .collect();
    assert!(
        points.contains(&2.0) && points.contains(&15.0),
        "{points:?}"
    );
    let weeks = found.throughput(Grain::Week);
    let spec = throughput_spec("Weeks", &weeks, Measure::Items, &texts());
    let values: f64 = spec
        .all_series()
        .iter()
        .flat_map(|s| s.samples.iter().filter_map(|s| s.y).collect::<Vec<_>>())
        .sum();
    close(values, 2.0, 1e-12);
    assert!(ChartState::new("c", spec).is_ok());
}

type H = Host<FlowState, FlowEvent>;

fn page(s: &H, _: &mut Cx<H>) -> El {
    let chart = FlowChart::new(|h: &H| &h.chart, |h: &mut H| &mut h.chart)
        .title("Flow")
        .data(s.data.clone())
        .on_event(|h: &mut H, event, _| h.log.push(event))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

fn open(days: Vec<FlowDay>, kit: Kit) -> Runtime<H> {
    let state = FlowState::new("w", days).unwrap();
    open_with(Host::with_kit(state, kit), page, SIZE)
}

/// Twelve days, each with its own numbers.
fn days() -> Vec<FlowDay> {
    (1..=12)
        .map(|d| flow_day(d, 40.0 - f64::from(d), 20.0, 100.0 + f64::from(d)))
        .collect()
}

/// `DLV-041`, J2: one tab stop; days and weeks by key, Enter, Escape and T.
#[test]
fn dlv041_the_flow_is_read_by_keyboard() {
    let mut rt = open(days(), Kit::neutral(false));
    let key = named(&rt, "Flow").key;
    tab_to(&mut rt, &key);
    let _ = said(&mut rt);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.chart.current(), Some(march(1)));
    holds(&said(&mut rt), &["39", "20", "101"]);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.chart.current(), Some(march(2)));
    holds(&said(&mut rt), &["38", "20", "102"]);
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.chart.current(), Some(march(9)));
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.chart.current(), Some(march(8)));
    press(&mut rt, Key::PageUp);
    assert_eq!(rt.state.chart.current(), Some(march(1)));
    press(&mut rt, Key::End);
    assert_eq!(rt.state.chart.current(), Some(march(12)));
    assert!(taken(&mut rt).is_empty());
    press(&mut rt, Key::Enter);
    assert_eq!(only(&mut rt), FlowEvent::Activated(march(12)));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.chart.current(), None);
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), FlowEvent::TableToggled(true));
    assert!(rt.state.chart.shows_table());
    let heads = facts(&rt)
        .into_iter()
        .filter(|f| f.role == Role::ColumnHeader);
    assert!(heads.count() >= 4, "the day and three bands");
    holds(&shown(&rt), &["39", "101"]);
    type_text(&mut rt, "t");
    assert_eq!(only(&mut rt), FlowEvent::TableToggled(false));
}

/// `DLV-041`: a click reports the day at the pointer, and a button shows the table.
#[test]
fn dlv041_the_flow_is_read_by_pointer() {
    let mut rt = open(days(), Kit::neutral(false));
    let [x, y, width, height] = rect(&rt, &named(&rt, "Flow").key);
    press_at(&mut rt, x + width * 0.55, y + height * 0.5);
    let FlowEvent::Activated(day) = only(&mut rt) else {
        panic!("a day");
    };
    assert!((march(5)..=march(9)).contains(&day), "{day}");
    let all = facts(&rt);
    let button = all
        .iter()
        .find(|f| f.role == Role::Button && f.name == texts().chart_table);
    let key = button.unwrap_or_else(|| panic!("{all:#?}")).key.clone();
    click(&mut rt, &key);
    assert_eq!(only(&mut rt), FlowEvent::TableToggled(true));
    assert!(rt.state.chart.shows_table());
}

/// `DLV-041`: the plot is one tab stop, whatever the number of days.
#[test]
fn dlv041_the_plot_is_one_tab_stop() {
    let stops = |days| {
        let rt = open(days, Kit::neutral(false));
        rt.elements().iter().filter(|e| e.focusable).count()
    };
    assert_eq!(stops(days()), stops(days()[..3].to_vec()));
}

/// `DLV-022`, J2: with one color for all, each band still differs from the others.
#[test]
fn dlv022_bands_differ_by_more_than_color() {
    let filled = |band: usize| {
        let of = |d| {
            let part = |n| if n == band { 50.0 } else { 0.0 };
            flow_day(d, part(0), part(1), part(2))
        };
        let mut rt = open((1..=5).map(of).collect(), one_color());
        let place = rect(&rt, &named(&rt, "Flow").key);
        (Shot::of(&mut rt, SIZE), place)
    };
    let shots = [filled(0), filled(1), filled(2)];
    for (one, other) in [(0, 1), (1, 2), (0, 2)] {
        let [x, y, width, height] = shots[one].1;
        // The middle of the plot, away from labels at its edges.
        let place = [x + width * 0.3, y + height * 0.3, width * 0.4, height * 0.4];
        let changed = shots[one].0.changed_in(&shots[other].0, place);
        assert!(changed.is_some(), "band {one} and band {other}");
    }
}

/// `DLV-042`, J2: the range, the three bands at the end and the rule for days.
#[test]
fn dlv042_the_flow_describes_itself() {
    let rt = open(days(), Kit::neutral(false));
    let about = named(&rt, "Flow").description;
    counts(&about, &["28", "20", "112"]);
    // The range: 1 to 12 March, with or without a zero in front.
    let days: Vec<u32> = about
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect();
    assert!(days.contains(&1) && days.contains(&12), "{about}");
    says(&about, &texts().delivery_flow_summary);
}

/// `DLV-043`: with German texts in the `Kit` no English text is left.
#[test]
fn dlv043_all_texts_come_from_the_kit() {
    let (english, german) = (texts(), Messages::german());
    let pairs = [
        (&english.delivery_waiting, &german.delivery_waiting),
        (&english.delivery_progress, &german.delivery_progress),
        (&english.delivery_done, &german.delivery_done),
        (
            &english.delivery_flow_summary,
            &german.delivery_flow_summary,
        ),
        (&english.delivery_flow_day, &german.delivery_flow_day),
        (&english.delivery_date, &german.delivery_date),
        (&english.delivery_total, &german.delivery_total),
        (&english.chart_table, &german.chart_table),
    ];
    let mut rt = open(days(), Kit::neutral(false).with_ext(german.clone()));
    says(&all_texts(&mut rt), &german.delivery_waiting);
    let key = named(&rt, "Flow").key;
    tab_to(&mut rt, &key);
    press(&mut rt, Key::Right);
    translated(&all_texts(&mut rt), &pairs);
    type_text(&mut rt, "t");
    translated(&all_texts(&mut rt), &pairs);
    // The specs take their texts from the messages that they get.
    let burn = delivery(&sprint()).burn(&WorkCalendar::default());
    let spec = burn_down_spec("Sprint", &burn, Measure::Items, &german);
    assert_eq!(line(&spec, &german.delivery_remaining).len(), 5);
}

/// `DLV-043`: the colors of the bands come from tokens or the `Kit`: with another theme and other tokens none
/// of them stays.
#[test]
fn dlv043_all_colors_come_from_tokens_or_the_kit() {
    let dark = Kit::neutral(true);
    let mut tokens = dark.ext::<ChartTokens>().into_owned();
    tokens.series = [
        0x00D0_0000,
        0x0000_A000,
        0x0000_00C0,
        0x0080_8000,
        0x0080_0080,
    ]
    .map(Color::srgb);
    (tokens.gain, tokens.loss) = (tokens.series[1], tokens.series[0]);
    tokens.annotation = tokens.series[2];
    let other = dark.with_ext(tokens);
    for band in 0..3 {
        let often = |kit: Kit| {
            let part = |n| if n == band { 50.0 } else { 0.0 };
            let days = (1..=5).map(|d| flow_day(d, part(0), part(1), part(2)));
            let mut rt = open(days.collect(), kit);
            let [x, y, width, height] = rect(&rt, &named(&rt, "Flow").key);
            let shot = Shot::of(&mut rt, SIZE);
            // 40 by 40 places in the middle of the band; a color of one in 20 of them belongs to it.
            let mut found: Vec<([u8; 3], usize)> = Vec::new();
            for n in 0..1600_u16 {
                let (across, down) = (f32::from(n % 40) / 100.0, f32::from(n / 40) / 100.0);
                let color = shot.at(x + width * (0.3 + across), y + height * (0.3 + down));
                match found.iter_mut().find(|(c, _)| *c == color) {
                    Some((_, count)) => *count += 1,
                    None => found.push((color, 1)),
                }
            }
            found.retain(|(_, count)| *count >= 80);
            found
                .into_iter()
                .map(|(color, _)| color)
                .collect::<Vec<_>>()
        };
        let (one, two) = (often(Kit::neutral(false)), often(other.clone()));
        assert!(!one.is_empty() && !two.is_empty());
        assert!(one.iter().all(|c| !two.contains(c)), "band {band}: {one:?}");
    }
}

fn notes(s: &Host<Delivery, ()>, _: &mut Cx<Host<Delivery, ()>>) -> El {
    let notes = delivery_notes("notes", s.chart.audit(), &s.kit);
    col().w_full().h_full().child(notes)
}

/// `DLV-044`, J1: a line names at most ten identities and how many more there are; the audit has all.
#[test]
fn dlv044_the_report_is_a_list_of_lines() {
    let mut items: Vec<_> = (0..17)
        .map(|n| item(&format!("wrong{n}x"), 4).started(march(3)))
        .collect();
    items.push(item("again", 1).started(march(2)).reopened());
    items.push(item("later", 20));
    let found = delivery(&items);
    assert_eq!((found.audit().left_out.len(), found.audit().later), (17, 1));
    let rt = open_with(Host::<_, ()>::new(found), notes, (900.0, 600.0));
    let lines: Vec<_> = words(&rt).into_iter().map(|w| w.text).collect();
    let all = lines.join("\n");
    let named = (0..17)
        .filter(|n| all.contains(&format!("wrong{n}x")))
        .count();
    assert_eq!(named, 10, "{all}");
    let mut rest = all.clone();
    for n in 0..17 {
        rest = rest.replace(&format!("wrong{n}x"), "");
    }
    // 17 less the 10 that are named.
    counts(&rest, &["7"]);
    holds(&all, &["again"]);
    says(&all, &texts().delivery_reopened);
    says(&all, &texts().delivery_later);
}

/// `FlowState::set_days`, `DLV-050`: days that are refused change nothing; no data show no plot.
#[test]
fn dlv050_wrong_days_change_nothing() {
    let mut rt = open(days(), Kit::neutral(false));
    let huge = vec![flow_day(1, f64::MAX, f64::MAX, 0.0)];
    assert_eq!(
        rt.state.chart.set_days(huge),
        Err(ModelError::InvalidDomain)
    );
    assert_eq!(rt.state.chart.days(), days());
    rt.state.chart.set_days(vec![]).unwrap();
    settle(&mut rt);
    says(&all_texts(&mut rt), &texts().delivery_flow_empty);
    rt.state.data = Loadable::Loading;
    settle(&mut rt);
    says(&all_texts(&mut rt), &texts().loading);
}

/// `DLV-040`: the lines of a burn-down differ by more than color.
#[test]
fn dlv040_the_lines_of_a_sprint_differ_by_dashes() {
    use rune_kit_extended::model::plot::Primitive;
    let days = delivery(&sprint()).burn(&WorkCalendar::default());
    let rt = open_chart(
        burn_down_spec("Sprint", &days, Measure::Items, &texts()),
        SIZE,
    );
    let mut found: Vec<StrokePattern> = Vec::new();
    for part in rt.state.chart.plot().scene().primitives() {
        if let Primitive::Polyline { pattern, .. } = part
            && !found.contains(pattern)
        {
            found.push(*pattern);
        }
    }
    assert!(found.len() >= 2, "{found:?}");
}

/// `stories.items`: the contract names this identity.
#[test]
fn dlv041_the_story_has_its_identity() {
    assert!(stories().iter().any(|s| s.id == "charts.delivery.flow"));
}

/// `DLV-011`, J1: scope is what was created and not removed, and remaining is scope less done, in points.
#[test]
fn dlv011_remaining_is_scope_less_done() {
    let items = [
        item("a", 1)
            .points(8.0)
            .started(march(5))
            .finished(march(6)),
        item("b", 1).points(5.0).removed(march(7)),
        item("c", 6).points(3.0),
    ];
    let found = Delivery::new(&items, range(5, 7, 7), Measure::Points).unwrap();
    let burn = found.burn(&WorkCalendar::default());
    let last = burn[3].actual.unwrap();
    assert_eq!(burn[0].actual.unwrap().scope, 13.0);
    // 8 + 3 are left of 8 + 5 + 3, and 8 are done.
    assert_eq!((last.scope, last.done, last.remaining), (11.0, 8.0, 3.0));
    assert_eq!((last.added, last.removed), (3.0, 5.0));
}

/// `DLV-013`: the actual values end at `as_of` or at `to`, whichever is earlier; the ideal line reaches `to`.
#[test]
fn dlv013_actual_values_end_at_the_earlier_day() {
    let count = |as_of| {
        let found = Delivery::new(&sprint(), range(5, 9, as_of), Measure::Items).unwrap();
        let burn = found.burn(&WorkCalendar::default());
        assert_eq!(burn.len(), 6);
        assert!(burn.iter().all(|d| d.ideal.is_some()));
        burn.iter().filter(|d| d.actual.is_some()).count()
    };
    // The day before, then the 5th to the 6th, the 9th and the 9th again.
    assert_eq!([6, 9, 20].map(count), [3, 6, 6]);
}

/// `DLV-021`: every day up to the earlier of `as_of` and `to` has values, also those without a change.
#[test]
fn dlv021_every_day_has_values() {
    let days = |as_of| {
        let found = Delivery::new(&[item("a", 1)], range(5, 12, as_of), Measure::Items).unwrap();
        found
            .flow()
            .iter()
            .map(|d| (d.date, d.waiting))
            .collect::<Vec<_>>()
    };
    assert_eq!(days(7), [5, 6, 7].map(|d| (march(d), 1.0)));
    assert_eq!(
        days(30),
        [5, 6, 7, 8, 9, 10, 11, 12].map(|d| (march(d), 1.0))
    );
}

/// `DLV-031`: of two items with 1 and 5 days, 70 % is at h = 0.7, so 1 + 0.7 * 4 = 3.8.
#[test]
fn dlv031_percentiles_are_interpolated() {
    let items = [
        item("a", 1).started(march(6)).finished(march(6)),
        item("b", 1).started(march(2)).finished(march(6)),
    ];
    let found = delivery(&items).cycle_times(&[70.0]).unwrap();
    assert_eq!(found.percentiles.len(), 1);
    assert_eq!(found.percentiles[0].0, 70.0);
    close(found.percentiles[0].1, 3.8, 1e-12);
}
