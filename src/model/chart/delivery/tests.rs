//! Hand-computed examples and invariants of the delivery charts.

use super::*;
use crate::model::time::WorkCalendar;

/// A day of March 2026; the first is a Sunday.
fn d(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn item(id: &str, created: i8) -> WorkItem {
    WorkItem::new(Id::new(id), d(created))
}

fn range(from: i8, to: i8, as_of: i8) -> DeliveryRange {
    DeliveryRange {
        from: d(from),
        to: d(to),
        as_of: d(as_of),
    }
}

/// A week from Monday 2 to Friday 6 March: two items at the start, one added on Wednesday,
/// one removed on Thursday.
fn sprint() -> Vec<WorkItem> {
    vec![
        item("a", 2).started(d(2)).finished(d(3)).points(3.0),
        item("b", 2).started(d(3)).finished(d(5)).points(5.0),
        item("c", 4).points(2.0),
        item("x", 2).removed(d(5)).points(1.0),
    ]
}

fn values(items: &[WorkItem], measure: Measure) -> Delivery {
    Delivery::new(items, range(2, 6, 5), measure).unwrap()
}

#[test]
fn dlv010_burn_down_shows_scope_changes_and_the_ideal_line() {
    let days = values(&sprint(), Measure::Items).burn(&WorkCalendar::default());
    let seen: Vec<_> = days
        .iter()
        .map(|b| {
            b.actual
                .map(|v| (v.scope, v.done, v.remaining, v.added, v.removed))
        })
        .collect();
    assert_eq!(
        seen,
        [
            Some((3.0, 0.0, 3.0, 0.0, 0.0)),
            Some((3.0, 0.0, 3.0, 0.0, 0.0)),
            Some((3.0, 1.0, 2.0, 0.0, 0.0)),
            Some((4.0, 1.0, 3.0, 1.0, 0.0)),
            Some((3.0, 2.0, 1.0, 0.0, 1.0)),
            None,
        ]
    );
    let ideal: Vec<_> = days.iter().map(|b| b.ideal.unwrap()).collect();
    let fifths = [5.0, 4.0, 3.0, 2.0, 1.0, 0.0].map(|n| 3.0 * n / 5.0);
    assert_eq!(ideal, fifths);
    assert_eq!(days[0].date, d(1));
}

#[test]
fn dlv012_the_ideal_line_is_level_on_days_off_and_absent_without_working_days() {
    // Friday 6 to Monday 9: two working days.
    let one = [item("a", 6)];
    let delivery = Delivery::new(&one, range(6, 9, 9), Measure::Items).unwrap();
    let ideal: Vec<_> = delivery
        .burn(&WorkCalendar::default())
        .iter()
        .map(|b| b.ideal.unwrap())
        .collect();
    assert_eq!(ideal, [1.0, 0.5, 0.5, 0.5, 0.0]);
    let weekend = Delivery::new(&one, range(7, 8, 8), Measure::Items).unwrap();
    assert!(
        weekend
            .burn(&WorkCalendar::default())
            .iter()
            .all(|b| b.ideal.is_none())
    );
}

#[test]
fn dlv020_the_bands_hold_every_item_once() {
    let delivery = values(&sprint(), Measure::Items);
    let flow = delivery.flow();
    let bands: Vec<_> = flow
        .iter()
        .map(|f| (f.waiting, f.progress, f.done))
        .collect();
    assert_eq!(
        bands,
        [
            (2.0, 1.0, 0.0),
            (1.0, 1.0, 1.0),
            (2.0, 1.0, 1.0),
            (1.0, 0.0, 2.0)
        ]
    );
    // The bands add up to what was created and not removed, which is the scope of the burn-up.
    let burn = delivery.burn(&WorkCalendar::default());
    for (day, burn) in flow.iter().zip(&burn[1..]) {
        assert_eq!(day.total(), burn.actual.unwrap().scope, "{}", day.date);
    }
}

#[test]
fn dlv020_without_removal_the_bands_sum_to_the_items_created() {
    let items: Vec<_> = (0..200_i32)
        .map(|i| {
            let created = (i % 20) as i8 + 1;
            let item = item(&i.to_string(), created);
            match i % 4 {
                0 => item,
                1 => item.started(d(created + 1)),
                2 => item
                    .started(d(created))
                    .finished(d(created + (i % 7) as i8)),
                _ => item.finished(d(created + 2)),
            }
        })
        .collect();
    let delivery = Delivery::new(&items, range(5, 25, 25), Measure::Items).unwrap();
    for day in delivery.flow() {
        let created = items.iter().filter(|i| i.created <= day.date).count();
        assert_eq!(day.total(), created as f64, "{}", day.date);
        assert!(day.waiting >= 0.0 && day.progress >= 0.0);
    }
}

#[test]
fn dlv005_inconsistent_records_are_listed_and_the_rest_counted() {
    let items = [
        item("start", 3).started(d(2)),
        item("finish", 3).finished(d(2)),
        item("order", 2).started(d(4)).finished(d(3)),
        item("gone", 3).removed(d(2)),
        item("after", 2).removed(d(3)).started(d(4)),
        item("points", 2).points(-1.0),
        item("nan", 2).points(f64::NAN),
        item("fine", 2).finished(d(3)).reopened(),
        item("future", 6),
    ];
    let delivery = values(&items, Measure::Points);
    let audit = delivery.audit();
    let why: Vec<_> = audit
        .left_out
        .iter()
        .map(|(id, f)| (id.as_str(), *f))
        .collect();
    use Fault::*;
    assert_eq!(
        why,
        [
            ("start", StartedBeforeCreated),
            ("finish", FinishedBeforeCreated),
            ("order", FinishedBeforeStarted),
            ("gone", RemovedBeforeCreated),
            ("after", WorkedAfterRemoval),
            ("points", BadPoints),
            ("nan", BadPoints),
        ]
    );
    assert_eq!((audit.counted, audit.later), (1, 1));
    assert_eq!(audit.reopened, [Id::new("fine")]);
    assert_eq!(audit.without_start, [Id::new("fine")]);
    assert_eq!(audit.without_points, [Id::new("fine")]);
    // Counting items, bad points do not matter.
    assert_eq!(values(&items, Measure::Items).audit().counted, 3);
}

#[test]
fn dlv007_finished_work_stays_and_later_days_have_not_happened() {
    let items = [
        item("a", 2).finished(d(3)).removed(d(4)),
        item("b", 2).started(d(3)).finished(d(9)),
    ];
    let last = *values(&items, Measure::Items).flow().last().unwrap();
    assert_eq!((last.waiting, last.progress, last.done), (0.0, 1.0, 1.0));
}

#[test]
fn dlv031_percentiles_interpolate_like_the_quartiles() {
    // Cycle times of 1, 2, 3 and 7 days, and one finished without a start.
    let items = [
        item("a", 2).started(d(2)).finished(d(2)),
        item("b", 2).started(d(2)).finished(d(3)),
        item("c", 2).started(d(3)).finished(d(5)),
        item("e", 2).started(d(2)).finished(d(8)),
        item("f", 2).finished(d(5)),
    ];
    let delivery = Delivery::new(&items, range(2, 13, 13), Measure::Items).unwrap();
    let times = delivery
        .cycle_times(&[0.0, 25.0, 50.0, 85.0, 100.0])
        .unwrap();
    let days: Vec<_> = times.points.iter().map(|p| p.days).collect();
    assert_eq!(days, [1, 2, 3, 7]);
    // h = 3 p: 0, 0.75, 1.5, 2.55 and 3.
    assert_eq!(
        times.percentiles,
        [
            (0.0, 1.0),
            (25.0, 1.75),
            (50.0, 2.5),
            (85.0, 5.2),
            (100.0, 7.0)
        ]
    );
    assert_eq!(
        delivery.cycle_times(&[101.0]),
        Err(ModelError::InvalidDomain)
    );
    let none = values(&[], Measure::Items)
        .cycle_times(&PERCENTILES)
        .unwrap();
    assert!(none.points.is_empty() && none.percentiles.is_empty());
}

#[test]
fn dlv032_throughput_has_empty_periods_and_marks_cut_weeks() {
    let items = [
        item("a", 2).finished(d(4)).points(2.0),
        item("b", 2).finished(d(4)).points(3.0),
        item("c", 2).finished(d(17)).points(5.0),
    ];
    // From Wednesday 4 to Tuesday 17.
    let delivery = Delivery::new(&items, range(4, 17, 30), Measure::Points).unwrap();
    let weeks: Vec<_> = delivery
        .throughput(Grain::Week)
        .iter()
        .map(|t| (t.iso.unwrap(), t.value, t.partial))
        .collect();
    assert_eq!(
        weeks,
        [
            ((2026, 10), 5.0, true),
            ((2026, 11), 0.0, false),
            ((2026, 12), 5.0, true)
        ]
    );
    let days = delivery.throughput(Grain::Day);
    assert_eq!(days.len(), 14);
    assert_eq!(days.iter().map(|t| t.value).sum::<f64>(), 10.0);
}

#[test]
fn dlv032_the_last_days_of_a_year_can_belong_to_the_next() {
    let date = |y, m, day| Date::new(y, m, day).unwrap();
    let range = DeliveryRange {
        from: date(2024, 12, 30),
        to: date(2024, 12, 30),
        as_of: date(2024, 12, 30),
    };
    let week = Delivery::new(&[], range, Measure::Items).unwrap();
    assert_eq!(week.throughput(Grain::Week)[0].iso, Some((2025, 1)));
}

#[test]
fn dlv002_a_day_depends_on_the_zone() {
    let instant = Instant::parse("2026-03-02T23:30:00Z").unwrap();
    assert_eq!(day_of(instant, &Zone::utc()), Some(d(2)));
    let berlin = Zone::new("Europe/Berlin").unwrap();
    assert_eq!(day_of(instant, &berlin), Some(d(3)));
}

#[test]
fn dlv050_wrong_input_is_an_error() {
    let new = |items: &[WorkItem], r| Delivery::new(items, r, Measure::Points).map(|_| ());
    let code = |r: Result<(), ModelError>| r.unwrap_err().code();
    assert_eq!(code(new(&[], range(3, 2, 3))), "invalid_interval");
    assert_eq!(code(new(&[], range(3, 4, 2))), "invalid_interval");
    let twice = [item("a", 2), item("a", 2)];
    assert_eq!(code(new(&twice, range(2, 3, 3))), "duplicate_id");
    let huge = [item("a", 2).points(f64::MAX), item("b", 2).points(f64::MAX)];
    assert_eq!(code(new(&huge, range(2, 3, 3))), "overflow");
    let long = DeliveryRange {
        to: Date::new(2040, 1, 1).unwrap(),
        ..range(2, 3, 3)
    };
    assert_eq!(code(new(&[], long)), "limit_exceeded");
}
