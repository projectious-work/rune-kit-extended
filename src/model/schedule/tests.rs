//! Appointments, bookings and lanes (`CHR-*`, `RSC-*`, `REC-*` of the model).

use super::{
    Appointment, Ends, Exception, MOST_FOUND, Occurrence, OccurrenceId, Repeat, Repeats, Rule,
    RuleError, Schedule, ScheduleChange, ScheduleError, When, pack,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::{Date, Instant, Weekday, Zone};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

fn times(start: &str, end: &str) -> When {
    When::Times {
        start: at(start),
        end: at(end),
    }
}

fn days(start: &str, end: &str) -> When {
    When::Days {
        start: date(start),
        end: date(end),
    }
}

fn berlin() -> Zone {
    Zone::new("Europe/Berlin").unwrap()
}

fn between(schedule: &Schedule, from: &str, to: &str, zone: &Zone) -> Vec<Occurrence> {
    let range = [date(from).day_number(), date(to).day_number()];
    schedule.within(range, zone).occurrences
}

fn starts(found: &[Occurrence]) -> Vec<String> {
    let text = |o: &Occurrence| match o.when {
        When::Days { start, .. } => start.to_string(),
        When::Times { start, .. } => start.to_string(),
    };
    found.iter().map(text).collect()
}

/// A stand-up on every working day at 9:00 in Berlin, across the change of the clocks.
fn standup() -> Schedule {
    let weekdays = Weekday::ALL[..5].to_vec();
    let rule = Rule::new(Repeats::Weekly(weekdays));
    let when = times("2026-03-02T08:00:00Z", "2026-03-02T08:15:00Z");
    let item = Appointment::new("standup", "Stand-up", when)
        .resources(["room"])
        .repeating(Repeat::new(rule, berlin()));
    Schedule::new(vec![item]).unwrap()
}

fn change(id: OccurrenceId, before: When, after: When) -> ScheduleChange {
    ScheduleChange {
        occurrence: id,
        before,
        after,
        from: None,
        to: None,
    }
}

#[test]
fn chr001_contradictory_appointments_are_refused() {
    let day = days("2026-03-02", "2026-03-03");
    let twice = vec![
        Appointment::new("a", "A", day),
        Appointment::new("a", "B", day),
    ];
    assert_eq!(
        Schedule::new(twice),
        Err(ModelError::DuplicateId { id: Id::new("a") }.into())
    );
    for bad in [
        days("2026-03-02", "2026-03-02"),
        times("2026-03-02T09:00:00Z", "2026-03-02T08:00:00Z"),
    ] {
        let bad = Schedule::new(vec![Appointment::new("a", "A", bad)]);
        assert_eq!(bad, Err(ModelError::InvalidInterval { index: 0 }.into()));
    }
    let rule = Rule::new(Repeats::Weekly(vec![Weekday::Friday]));
    let wrong = Appointment::new("a", "A", day).repeating(Repeat::new(rule.clone(), Zone::utc()));
    let error = Schedule::new(vec![wrong]).unwrap_err();
    assert!(matches!(
        error,
        ScheduleError::Rule {
            error: RuleError::Start,
            ..
        }
    ));
    let long = Appointment::new("a", "A", days("2026-03-02", "2026-05-02"))
        .repeating(Repeat::new(Rule::new(Repeats::Daily), Zone::utc()));
    assert!(matches!(
        Schedule::new(vec![long]),
        Err(ScheduleError::TooLong { .. })
    ));
}

#[test]
fn chr002_days_and_times_are_found_where_they_reach_into_the_range() {
    let schedule = Schedule::new(vec![
        Appointment::new(
            "late",
            "Late",
            times("2026-03-02T21:30:00Z", "2026-03-02T23:30:00Z"),
        ),
        Appointment::new("trip", "Trip", days("2026-02-27", "2026-03-04")),
        Appointment::new(
            "point",
            "Point",
            times("2026-03-03T23:00:00Z", "2026-03-03T23:00:00Z"),
        ),
        Appointment::new(
            "until",
            "Until midnight",
            times("2026-03-02T20:00:00Z", "2026-03-02T23:00:00Z"),
        ),
    ])
    .unwrap();
    let names = |from, to| {
        let found = between(&schedule, from, to, &berlin());
        found.iter().map(|o| o.id.to_string()).collect::<Vec<_>>()
    };
    // In Berlin the late one ends at 0:30 of the third, and the point is midnight of the fourth.
    assert_eq!(names("2026-03-03", "2026-03-04"), ["trip", "late"]);
    assert_eq!(names("2026-03-04", "2026-03-05"), ["point"]);
    assert_eq!(names("2026-03-02", "2026-03-03"), ["trip", "until", "late"]);
}

#[test]
fn rec010_the_time_of_day_stays_when_the_clocks_change() {
    let found = between(&standup(), "2026-03-27", "2026-03-31", &berlin());
    assert_eq!(
        starts(&found),
        ["2026-03-27T08:00:00Z", "2026-03-30T07:00:00Z"]
    );
    // Seen from Tokyo they are in the afternoon; the dates of the rule stay those of Berlin.
    let tokyo = Zone::new("Asia/Tokyo").unwrap();
    let found = between(&standup(), "2026-03-30", "2026-03-31", &tokyo);
    assert_eq!(found[0].id.date, Some(date("2026-03-30")));
    assert_eq!(
        found[0].when.wall(&tokyo)[0].rem_euclid(86_400_000),
        16 * 3_600_000
    );
    // A date of another zone is found on the edge of the range too.
    let auckland = Zone::new("Pacific/Auckland").unwrap();
    let late = Appointment::new(
        "a",
        "A",
        times("2026-03-02T20:00:00Z", "2026-03-02T21:00:00Z"),
    )
    .repeating(Repeat::new(Rule::new(Repeats::Daily), berlin()));
    let late = Schedule::new(vec![late]).unwrap();
    for day in ["2026-03-04", "2026-03-05"] {
        let next = Date::from_day_number(date(day).day_number() + 1).unwrap();
        assert_eq!(between(&late, day, &next.to_string(), &auckland).len(), 1);
    }
}

#[test]
fn rec011_one_time_can_be_cancelled_moved_and_put_back() {
    let schedule = standup();
    let id = OccurrenceId::repeated("standup", date("2026-03-04"));
    let before = schedule.occurrence(&id).unwrap().when;
    let after = times("2026-03-05T12:00:00Z", "2026-03-05T12:15:00Z");
    let mut change = change(id.clone(), before, after);
    (change.from, change.to) = (Some(Id::new("room")), Some(Id::new("hall")));
    let moved = schedule.applied(&change).unwrap();
    let found = between(&moved, "2026-03-04", "2026-03-06", &berlin());
    assert_eq!(
        starts(&found),
        ["2026-03-05T08:00:00Z", "2026-03-05T12:00:00Z"]
    );
    assert!(found[1].moved);
    assert_eq!(found[1].id, id);
    assert_eq!(moved.resources_of(&found[1]), [Id::new("hall")]);
    assert_eq!(moved.resources_of(&found[0]), [Id::new("room")]);
    assert_eq!(moved.applied(&change.inverse()).unwrap(), schedule);

    let item = schedule.appointments()[0].clone();
    let repeat = item.repeat().unwrap().clone().without(date("2026-03-04"));
    let cancelled = Schedule::new(vec![item.repeating(repeat)]).unwrap();
    assert_eq!(cancelled.occurrence(&id), None);
    assert!(between(&cancelled, "2026-03-04", "2026-03-05", &berlin()).is_empty());
    let error = cancelled.applied(&change).unwrap_err();
    assert!(matches!(
        error,
        ScheduleError::Model(ModelError::UnknownId { .. })
    ));
    // A date that the rule does not give is no occurrence.
    let sunday = OccurrenceId::repeated("standup", date("2026-03-08"));
    assert_eq!(schedule.occurrence(&sunday), None);
    // Nor does an exception for one make one.
    let extra = Exception::Moved {
        when: after,
        resources: Vec::new(),
    };
    let item = schedule.appointments()[0].clone();
    let repeat = item
        .repeat()
        .unwrap()
        .clone()
        .except(date("2026-03-08"), extra);
    let odd = Schedule::new(vec![item.repeating(repeat)]).unwrap();
    assert_eq!(
        between(&odd, "2026-03-05", "2026-03-06", &berlin()).len(),
        1
    );
}

#[test]
fn rec012_all_times_move_with_the_rule_and_its_exceptions() {
    let rule = Rule::new(Repeats::Weekly(vec![Weekday::Monday, Weekday::Sunday]))
        .ends(Ends::On(date("2026-03-22")));
    let repeat = Repeat::new(rule, berlin()).without(date("2026-03-09"));
    let when = times("2026-03-02T08:00:00Z", "2026-03-02T09:00:00Z");
    let item = Appointment::new("a", "A", when).repeating(repeat);
    let schedule = Schedule::new(vec![item]).unwrap();
    let id = OccurrenceId::repeated("a", date("2026-03-16"));
    let before = schedule.occurrence(&id).unwrap().when;
    // A day later and half an hour longer.
    let after = times("2026-03-17T08:00:00Z", "2026-03-17T09:30:00Z");
    let all = schedule.applied_to_all(&change(id, before, after)).unwrap();
    let found = between(&all, "2026-03-01", "2026-04-01", &berlin());
    assert_eq!(
        starts(&found),
        [
            "2026-03-03T08:00:00Z",
            "2026-03-09T08:00:00Z",
            "2026-03-16T08:00:00Z",
            "2026-03-17T08:00:00Z",
            "2026-03-23T08:00:00Z"
        ]
    );
    assert_eq!(
        found[0].when,
        times("2026-03-03T08:00:00Z", "2026-03-03T09:30:00Z")
    );

    let monthly = Appointment::new("m", "M", days("2026-03-10", "2026-03-11")).repeating(
        Repeat::new(Rule::new(Repeats::MonthlyOnDay(10)), Zone::utc()),
    );
    let monthly = Schedule::new(vec![monthly]).unwrap();
    let id = OccurrenceId::repeated("m", date("2026-04-10"));
    let to_eleventh = change(
        id,
        days("2026-04-10", "2026-04-11"),
        days("2026-04-11", "2026-04-12"),
    );
    assert!(matches!(
        monthly.applied_to_all(&to_eleventh),
        Err(ScheduleError::NamesDay { .. })
    ));
    assert!(monthly.applied(&to_eleventh).is_ok());
}

#[test]
fn rsc001_conflicts_name_what_uses_the_resource_at_that_time() {
    let mut items = standup().appointments().to_vec();
    items.push(
        Appointment::new("fair", "Fair", days("2026-03-05", "2026-03-06")).resources(["room"]),
    );
    items.push(
        Appointment::new(
            "other",
            "Other",
            times("2026-03-04T08:00:00Z", "2026-03-04T09:00:00Z"),
        )
        .resources(["hall"]),
    );
    let schedule = Schedule::new(items).unwrap();
    let ask = |start, end, except: Option<&OccurrenceId>| {
        let when = times(start, end);
        let found = schedule.conflicts(&Id::new("room"), &when, except, &berlin());
        found.iter().map(|o| o.id.to_string()).collect::<Vec<_>>()
    };
    let morning = ("2026-03-04T07:00:00Z", "2026-03-04T08:05:00Z");
    assert_eq!(ask(morning.0, morning.1, None), ["standup@2026-03-04"]);
    let own = OccurrenceId::repeated("standup", date("2026-03-04"));
    assert!(ask(morning.0, morning.1, Some(&own)).is_empty());
    // One that ends where the other begins is no conflict.
    assert!(ask("2026-03-04T08:15:00Z", "2026-03-04T09:00:00Z", None).is_empty());
    assert_eq!(
        ask("2026-03-05T20:00:00Z", "2026-03-05T21:00:00Z", None),
        ["fair"]
    );
}

#[test]
fn rec013_a_flood_of_occurrences_is_cut_and_says_so() {
    let day = days("2026-03-02", "2026-03-03");
    let repeat = || Repeat::new(Rule::new(Repeats::Daily), Zone::utc());
    let many: Vec<_> = (0..200)
        .map(|n| Appointment::new(format!("a{n}"), "A", day).repeating(repeat()))
        .collect();
    let schedule = Schedule::new(many).unwrap();
    let from = day.days(&Zone::utc())[0];
    let found = schedule.within([from, from + 365], &Zone::utc());
    assert!(found.cut);
    assert_eq!(found.occurrences.len(), MOST_FOUND);
    let week = schedule.within([from + 1_000_000, from + 1_000_007], &Zone::utc());
    assert_eq!((week.occurrences.len(), week.cut), (1_400, false));
    // Days that no calendar has are none, not a fault.
    assert!(
        schedule
            .within([i64::MAX - 1, i64::MAX], &Zone::utc())
            .occurrences
            .is_empty()
    );
}

#[test]
fn chr003_moving_keeps_the_length_and_whole_days() {
    let zone = berlin();
    let hour = 3_600_000;
    let night = times("2026-03-28T22:00:00Z", "2026-03-28T23:30:00Z");
    // 23:00 in Berlin; three hours and a half later is 2:30, which the clocks skip that night.
    let moved = night.moved(3 * hour + hour / 2, &zone).unwrap();
    assert_eq!(moved, times("2026-03-29T01:30:00Z", "2026-03-29T03:00:00Z"));
    assert_eq!(night.moved(0, &zone), Some(night));
    let trip = days("2026-03-02", "2026-03-04");
    assert_eq!(
        trip.moved(25 * hour, &zone),
        Some(days("2026-03-03", "2026-03-05"))
    );
    assert_eq!(trip.moved(i64::MAX, &zone), None);
    let short = night.stretched(-5 * hour, hour / 4, &zone);
    assert_eq!(
        short,
        Some(times("2026-03-28T22:00:00Z", "2026-03-28T22:15:00Z"))
    );
    assert_eq!(
        trip.stretched(-240 * hour, 0, &zone),
        Some(days("2026-03-02", "2026-03-03"))
    );
}

#[test]
fn chr010_overlapping_ranges_stand_beside_each_other() {
    let lanes = |ranges: &[(i64, i64)], most| {
        let ranges: Vec<_> = ranges
            .iter()
            .zip(0..)
            .map(|(&(a, b), n)| (a, b, n))
            .collect();
        pack(&ranges, 1, most)
    };
    let packed = lanes(&[(0, 10), (0, 4), (4, 8), (10, 12), (9, 10)], 4);
    let of: Vec<_> = packed
        .placed
        .iter()
        .map(|p| (p.what, p.lane, p.lanes))
        .collect();
    assert_eq!(of, [(0, 0, 2), (1, 1, 2), (2, 1, 2), (4, 1, 2), (3, 0, 1)]);
    // More than there is room for: the last lane says how many.
    let packed = lanes(&[(0, 9), (1, 9), (2, 9), (3, 9), (20, 21)], 3);
    assert_eq!(packed.placed.len(), 3);
    assert_eq!(
        (
            packed.crowds[0].count,
            packed.crowds[0].span,
            packed.crowds[0].lanes
        ),
        (2, [2, 9], 3)
    );
    let all: usize = packed.placed.len() + packed.crowds.iter().map(|c| c.count).sum::<usize>();
    assert_eq!(all, 5);
    // A point in time takes the length that it is drawn with.
    let packed = pack(&[(5, 5, 0), (6, 7, 1)], 3, 4);
    assert_eq!(packed.placed[1].lane, 1);
    assert!(pack(&[], 1, 2).placed.is_empty());
}

#[test]
fn rec012_whole_days_become_a_time_of_day_and_back_without_leaving_their_dates() {
    let rule = Rule::new(Repeats::Weekly(vec![Weekday::Monday])).ends(Ends::After(10));
    let repeat = Repeat::new(rule, berlin()).without(date("2026-03-09"));
    let whole = days("2026-03-02", "2026-03-03");
    let item = Appointment::new("a", "A", whole).repeating(repeat);
    let schedule = Schedule::new(vec![item]).unwrap();
    // The date that is changed lies behind the change of the clocks.
    let id = OccurrenceId::repeated("a", date("2026-04-06"));
    let before = schedule.occurrence(&id).unwrap().when;
    let timed = times("2026-04-06T08:00:00Z", "2026-04-06T09:00:00Z");
    let to_time = change(id.clone(), before, timed);
    let next = schedule.applied_to_all(&to_time).unwrap();
    assert_eq!(
        next.appointments()[0].when(),
        times("2026-03-02T09:00:00Z", "2026-03-02T10:00:00Z")
    );
    let found = between(&next, "2026-03-01", "2026-06-01", &berlin());
    assert_eq!(found.len(), 9);
    assert!(!starts(&found).iter().any(|s| s.starts_with("2026-03-09")));
    assert_eq!(next.occurrence(&id).unwrap().when, timed);
    let back = next.applied_to_all(&change(id, timed, before)).unwrap();
    assert_eq!(back, schedule);
}

#[test]
fn rsc021_a_conflict_is_found_behind_any_number_of_other_bookings() {
    let morning = times("2026-03-02T00:01:00Z", "2026-03-02T00:02:00Z");
    let late = times("2026-03-02T15:00:00Z", "2026-03-02T16:00:00Z");
    let small = (0..=3 * MOST_FOUND)
        .map(|n| Appointment::new(format!("s{n}"), "S", morning).resources(["room"]));
    let last = Appointment::new("late", "Late", late).resources(["room"]);
    let schedule = Schedule::new(small.chain([last]).collect()).unwrap();
    let found = schedule.conflicts(&Id::new("room"), &late, None, &Zone::utc());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, OccurrenceId::single("late"));
}
