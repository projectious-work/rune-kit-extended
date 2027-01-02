//! `calendar-hours@v2`: appointments, schedules and lanes, without a window.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::schedule::{
    Appointment, MOST_FOUND, OccurrenceId, Schedule, ScheduleChange, ScheduleError, When, pack,
};
use rune_kit_extended::model::time::Zone;

use crate::bench::{berlin, day, end_of_time, instant, later};
use crate::desk::{Desk, MONDAY, TUESDAY, WEDNESDAY, card, days, open, timed, times};

fn on(schedule: &Schedule, date: &str, zone: &Zone) -> Vec<String> {
    let first = day(date).day_number();
    let found = schedule.within([first, first + 1], zone);
    let all = found.occurrences.iter();
    all.map(|o| o.id.appointment.to_string()).collect()
}

/// `CHR-001`: the reason of a refusal names the identity that two appointments have.
#[test]
fn chr001_two_appointments_with_one_identity_are_refused() {
    let twice = vec![
        timed("a", "#One", TUESDAY, 540, 600),
        timed("a", "#Two", WEDNESDAY, 540, 600),
    ];
    let refused = Schedule::new(twice).unwrap_err();
    let ScheduleError::Model(ModelError::DuplicateId { id }) = refused else {
        panic!("another reason: {refused:?}");
    };
    assert_eq!(id, Id::new("a"));
}

/// `CHR-001`: an end before the start, for times and for whole days.
#[test]
fn chr001_an_end_before_the_start_is_refused() {
    let times = timed("a", "#One", TUESDAY, 600, 599);
    assert!(Schedule::new(vec![times]).is_err());
    let days = Appointment::new("a", "#One", days(WEDNESDAY, MONDAY));
    assert!(Schedule::new(vec![days]).is_err());
}

/// `CHR-001`: a change that gives no valid schedule leaves the one that is shown.
#[test]
fn chr001_the_schedule_shown_before_stays() {
    let mut rt = open(Desk::new(vec![timed("a", "#One", TUESDAY, 540, 600)]));
    let bad = ScheduleChange {
        occurrence: OccurrenceId::single("a"),
        before: times(TUESDAY, 540, 600),
        after: times(TUESDAY, 600, 540),
        from: None,
        to: None,
    };
    assert!(rt.state.state.schedule().applied(&bad).is_err());
    crate::support::settle(&mut rt);
    assert_eq!(rt.state.state.schedule().appointments().len(), 1);
    assert!(crate::bench::name(&card(&rt, "#One")).contains("[09:00]"));
}

/// `CHR-002`: 23:00 to 01:30 UTC is on two days in UTC, and on one in Tokyo, where it is 08:00 to
/// 10:30 (nine hours later).
#[test]
fn chr002_an_appointment_is_found_on_each_day_of_the_zone_of_the_view() {
    let when = When::Times {
        start: instant("2026-03-03T23:00:00Z"),
        end: instant("2026-03-04T01:30:00Z"),
    };
    let schedule = Schedule::new(vec![Appointment::new("a", "#Night", when)]).unwrap();
    let utc = Zone::utc();
    assert_eq!(on(&schedule, TUESDAY, &utc), ["a"]);
    assert_eq!(on(&schedule, WEDNESDAY, &utc), ["a"]);
    assert!(on(&schedule, "2026-03-05", &utc).is_empty());
    let tokyo = Zone::new("Asia/Tokyo").unwrap();
    assert!(on(&schedule, TUESDAY, &tokyo).is_empty());
    assert_eq!(on(&schedule, WEDNESDAY, &tokyo), ["a"]);
}

/// `CHR-002`: one that ends at midnight does not reach into the next day; whole days are the same
/// days in every zone, and the day after the last one is not among them.
#[test]
fn chr002_a_day_that_is_only_touched_does_not_count() {
    let schedule = Schedule::new(vec![
        timed("late", "#Late", TUESDAY, 22 * 60, 24 * 60),
        Appointment::new("fair", "#Fair", days(TUESDAY, "2026-03-05")),
    ])
    .unwrap();
    assert_eq!(on(&schedule, WEDNESDAY, &berlin()), ["fair"]);
    for zone in ["Pacific/Auckland", "America/Los_Angeles"] {
        let zone = Zone::new(zone).unwrap();
        for (date, there) in [
            (MONDAY, false),
            (TUESDAY, true),
            (WEDNESDAY, true),
            ("2026-03-05", false),
        ] {
            let found = on(&schedule, date, &zone).contains(&"fair".to_owned());
            assert_eq!(found, there, "{date}");
        }
    }
}

/// `CHR-003`: a change for all dates keeps the length, here told by the inverse too.
#[test]
fn chr003_the_inverse_of_a_change_puts_an_appointment_back() {
    let start = Schedule::new(vec![timed("a", "#One", TUESDAY, 540, 600)]).unwrap();
    let change = ScheduleChange {
        occurrence: OccurrenceId::single("a"),
        before: times(TUESDAY, 540, 600),
        after: times(WEDNESDAY, 555, 615),
        from: None,
        to: None,
    };
    let moved = start.applied(&change).unwrap();
    assert_eq!(moved.appointments()[0].when(), times(WEDNESDAY, 555, 615));
    assert_eq!(start.appointments()[0].when(), times(TUESDAY, 540, 600));
    let back = moved.applied(&change.inverse()).unwrap();
    assert_eq!(back.appointments()[0].when(), times(TUESDAY, 540, 600));
}

/// `CHR-010`: whoever shares time gets a lane of their own, and who does not may share one. A short
/// one counts as long as it is drawn, so that it does not cover the next.
#[test]
fn chr010_lanes_keep_what_overlaps_apart() {
    let packed = pack(&[(0, 60, 0), (30, 90, 1), (60, 120, 2)], 1, 4);
    assert!(packed.crowds.is_empty());
    let lane = |what| {
        let found = packed.placed.iter().find(|p| p.what == what);
        found.unwrap().lane
    };
    assert_ne!(lane(0), lane(1));
    assert_ne!(lane(1), lane(2));
    assert!(packed.placed.iter().all(|p| p.lane < p.lanes));
    let short = pack(&[(0, 5, 0), (5, 60, 1)], 20, 4);
    assert_ne!(short.placed[0].lane, short.placed[1].lane);
}

/// `CHR-014`: with five at one time and room for three, the rest is counted.
#[test]
fn chr014_what_has_no_room_is_counted() {
    let five: Vec<_> = (0..5).map(|what| (0, 60, what)).collect();
    let packed = pack(&five, 1, 3);
    assert!(!packed.crowds.is_empty());
    let hidden: usize = packed.crowds.iter().map(|c| c.count).sum();
    assert_eq!(packed.placed.len() + hidden, 5);
    assert!(packed.placed.iter().all(|p| p.lane < 3));
    assert!(pack(&five, 1, 5).crowds.is_empty());
}

/// `CHR-018`, `[limits] found = 5000`: exactly at the limit nothing is cut, one more is.
#[test]
fn chr018_more_than_5000_appointments_are_cut() {
    assert_eq!(MOST_FOUND, 5000);
    let many = |count: usize| {
        let all = (0..count).map(|n| timed(&format!("a{n}"), "#Many", TUESDAY, 540, 600));
        Schedule::new(all.collect()).unwrap()
    };
    let first = day(TUESDAY).day_number();
    let whole = many(5000).within([first, first + 1], &berlin());
    assert_eq!((whole.occurrences.len(), whole.cut), (5000, false));
    let cut = many(5001).within([first, first + 1], &berlin());
    assert_eq!((cut.occurrences.len(), cut.cut), (5000, true));
}

/// `CHR-036`: a conflict is an appointment that needs the same resource at the same time, not the
/// one that is changed, not one with another resource and not one that only touches.
#[test]
fn chr036_conflicts_are_those_of_the_same_resource_and_time() {
    let schedule = Schedule::new(vec![
        timed("held", "#Held", TUESDAY, 540, 600).resources(["room"]),
        timed("same", "#Same", TUESDAY, 570, 630).resources(["room", "ann"]),
        timed("other", "#Other", TUESDAY, 570, 630).resources(["ann"]),
        timed("after", "#After", TUESDAY, 630, 660).resources(["room"]),
    ])
    .unwrap();
    let held = OccurrenceId::single("held");
    let found = schedule.conflicts(
        &Id::new("room"),
        &times(TUESDAY, 540, 630),
        Some(&held),
        &berlin(),
    );
    let ids: Vec<_> = found.iter().map(|o| o.id.clone()).collect();
    assert_eq!(ids, [OccurrenceId::single("same")]);
}

/// Reliability: appointments at both ends of the calendar, and titles that are empty, very long or
/// in both directions, are found and drawn without a panic.
#[test]
fn chr_quality_titles_and_dates_at_the_ends_do_no_harm() {
    let long = "#".repeat(4000);
    let titles = ["", long.as_str(), "#שלום hello مرحبا"];
    // The day after an appointment of whole days is its end, so the last one lies a day earlier.
    for date in [end_of_time(false), later(end_of_time(true), -1)] {
        let all = titles.iter().enumerate().map(|(n, title)| {
            let when = When::day(date).unwrap();
            Appointment::new(format!("a{n}"), *title, when)
        });
        let mut desk = Desk::new(all.collect());
        desk.state.show(date);
        let rt = open(desk);
        assert_eq!(rt.state.state.date(), Some(date));
        let first = date.day_number();
        let found = rt
            .state
            .state
            .schedule()
            .within([first, first + 1], &berlin());
        assert_eq!(found.occurrences.len(), 3);
    }
}
