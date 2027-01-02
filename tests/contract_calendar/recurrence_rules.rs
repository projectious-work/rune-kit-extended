//! `recurrence@v1`: rules, their text and repeated appointments, without a window (J2, J4).

use rune_kit_extended::model::schedule::{
    Appointment, Ends, Exception, MOST_COUNT, MOST_INTERVAL, OccurrenceId, Repeat, Repeats, Rule,
    RuleError, Schedule, ScheduleChange, When,
};
use rune_kit_extended::model::time::{Date, Weekday, Zone};

use crate::bench::{berlin, day, instant, later, wall};
use crate::desk::{MONDAY, THURSDAY, TUESDAY, WEDNESDAY, daily, days, repeating, timed, times};

/// The first dates of a rule from its start on.
fn dates(rule: &Rule, start: &str, most: usize) -> Vec<String> {
    let all = rule.dates(day(start), day(start), most).unwrap();
    all.iter().map(Date::to_string).collect()
}

fn weekly(days: &[Weekday]) -> Rule {
    Rule::new(Repeats::Weekly(days.to_vec()))
}

/// `REC-001`: every third day; Tuesday and Thursday of every second week.
#[test]
fn rec001_days_and_weeks() {
    let third = daily().every(3);
    assert_eq!(
        dates(&third, "2026-02-26", 4),
        ["2026-02-26", "2026-03-01", "2026-03-04", "2026-03-07"]
    );
    let other = weekly(&[Weekday::Tuesday, Weekday::Thursday]).every(2);
    assert_eq!(
        dates(&other, TUESDAY, 5),
        [TUESDAY, THURSDAY, "2026-03-17", "2026-03-19", "2026-03-31"]
    );
}

/// `REC-001`: the 31st leaves out the months without it. 2026 has it in January, March, May, July.
#[test]
fn rec001_months_without_the_day_are_left_out() {
    let rule = Rule::new(Repeats::MonthlyOnDay(31));
    assert_eq!(
        dates(&rule, "2026-01-31", 4),
        ["2026-01-31", "2026-03-31", "2026-05-31", "2026-07-31"]
    );
    let other = Rule::new(Repeats::MonthlyOnDay(31)).every(2);
    // January, March, May, July, September (30 days), November (30 days), January.
    assert_eq!(dates(&other, "2026-01-31", 5)[4], "2027-01-31");
}

/// `REC-001`: a weekday of the month. March 2026 begins on a Sunday: its second Tuesday is the 10th,
/// its fifth Monday the 30th and its last Friday the 27th.
#[test]
fn rec001_a_weekday_of_each_month() {
    let on = |nth, weekday| Rule::new(Repeats::MonthlyOn { nth, weekday });
    let second = on(2, Weekday::Tuesday);
    assert_eq!(
        dates(&second, "2026-03-10", 3),
        ["2026-03-10", "2026-04-14", "2026-05-12"]
    );
    let last = on(-1, Weekday::Friday);
    assert_eq!(
        dates(&last, "2026-03-27", 3),
        ["2026-03-27", "2026-04-24", "2026-05-29"]
    );
    // April and May have four Mondays, June has five.
    let fifth = on(5, Weekday::Monday);
    assert_eq!(dates(&fifth, "2026-03-30", 2), ["2026-03-30", "2026-06-29"]);
}

/// `REC-001`: 29 February comes again in the next leap year, every second year too.
#[test]
fn rec001_years_without_the_date_are_left_out() {
    let yearly = Rule::new(Repeats::Yearly);
    assert_eq!(
        dates(&yearly, "2024-02-29", 3),
        ["2024-02-29", "2028-02-29", "2032-02-29"]
    );
    assert_eq!(dates(&yearly, TUESDAY, 2), [TUESDAY, "2027-03-03"]);
    assert_eq!(
        dates(&yearly.every(3), "2024-02-29", 2),
        ["2024-02-29", "2036-02-29"]
    );
}

/// `REC-002`: after a number of times, or with the last time on or before a date; dates with an
/// exception count.
#[test]
fn rec002_a_rule_ends() {
    let after = daily().ends(Ends::After(3));
    assert_eq!(dates(&after, TUESDAY, 10), [TUESDAY, WEDNESDAY, THURSDAY]);
    let even = daily().every(2).ends(Ends::On(day("2026-03-07")));
    assert_eq!(dates(&even, TUESDAY, 10), [TUESDAY, THURSDAY, "2026-03-07"]);
    let between = daily().every(2).ends(Ends::On(day("2026-03-06")));
    assert_eq!(dates(&between, TUESDAY, 10), [TUESDAY, THURSDAY]);
    assert_eq!(dates(&daily(), TUESDAY, 500).len(), 500);

    let repeat = Repeat::new(after, berlin()).without(day(WEDNESDAY));
    let all = Schedule::new(vec![timed("a", "#A", TUESDAY, 540, 600).repeating(repeat)]).unwrap();
    assert_eq!(
        found(&all, MONDAY, 20),
        [times(TUESDAY, 540, 600), times(THURSDAY, 540, 600)]
    );
}

/// `REC-003`: dates of a range that is thousands of years away are right, and given at once from its
/// first day on.
#[test]
fn rec003_a_range_far_away_is_found() {
    let start = day(TUESDAY);
    let week = weekly(&[Weekday::Tuesday]);
    let from = later(start, 7 * 100_000 - 3);
    let all = week.dates(start, from, 2).unwrap();
    assert_eq!(all, [later(start, 7 * 100_000), later(start, 7 * 100_001)]);
    let all = daily()
        .every(1000)
        .dates(start, later(start, 1_000_001), 1)
        .unwrap();
    assert_eq!(all, [later(start, 1_001_000)]);
    let counted = daily()
        .ends(Ends::After(1000))
        .dates(start, later(start, 998), 10)
        .unwrap();
    assert_eq!(counted, [later(start, 998), later(start, 999)]);
}

/// `REC-004`, `[limits]`: interval and count from 1 to 1000; at the limit a rule is valid.
#[test]
fn rec004_the_limits_of_a_rule() {
    assert_eq!((MOST_INTERVAL, MOST_COUNT), (1000, 1000));
    let start = day(TUESDAY);
    for interval in [1, 1000] {
        assert_eq!(daily().every(interval).check(start), Ok(()));
    }
    for interval in [0, 1001] {
        assert_eq!(
            daily().every(interval).check(start),
            Err(RuleError::Interval)
        );
    }
    for count in [1, 1000] {
        assert_eq!(daily().ends(Ends::After(count)).check(start), Ok(()));
    }
    for count in [0, 1001] {
        assert_eq!(
            daily().ends(Ends::After(count)).check(start),
            Err(RuleError::Count)
        );
    }
}

/// `REC-004`: a rule without a possible day, one that ends before it starts and one that does not
/// fall on its first date are refused, and so is a schedule with one.
#[test]
fn rec004_a_rule_that_cannot_be_is_refused() {
    let start = day(TUESDAY);
    assert_eq!(weekly(&[]).check(start), Err(RuleError::NoWeekday));
    for bad in [0, 32] {
        let rule = Rule::new(Repeats::MonthlyOnDay(bad));
        assert_eq!(rule.check(start), Err(RuleError::Day), "day {bad}");
    }
    for nth in [0, 6, -6] {
        let rule = Rule::new(Repeats::MonthlyOn {
            nth,
            weekday: Weekday::Tuesday,
        });
        assert!(rule.check(start).is_err(), "nth {nth}");
    }
    let early = daily().ends(Ends::On(day(MONDAY)));
    assert_eq!(early.check(start), Err(RuleError::Ended));
    for other in [
        weekly(&[Weekday::Monday]),
        Rule::new(Repeats::MonthlyOnDay(4)),
    ] {
        assert_eq!(other.check(start), Err(RuleError::Start));
        assert!(other.dates(start, start, 3).is_err());
        let bad = repeating(timed("a", "#A", TUESDAY, 540, 600), other);
        assert!(Schedule::new(vec![bad]).is_err());
    }
}

fn read(text: &str) -> Result<Rule, RuleError> {
    Rule::parse(text, &times(TUESDAY, 540, 600), &berlin())
}

/// The parts of a rule, whatever their order.
fn parts(text: &str) -> Vec<String> {
    let mut all: Vec<_> = text
        .trim_start_matches("RRULE:")
        .split(';')
        .map(str::to_owned)
        .collect();
    all.sort();
    all
}

/// `REC-005`, J4.1: the usual rules of RFC 5545 are read and written again with the same parts.
#[test]
fn rec005_rules_are_read_and_written() {
    let fourth = Repeats::MonthlyOn {
        nth: 1,
        weekday: Weekday::Tuesday,
    };
    let rules = [
        (
            "FREQ=DAILY;INTERVAL=2;COUNT=10",
            daily().every(2).ends(Ends::After(10)),
        ),
        (
            "FREQ=WEEKLY;BYDAY=TU,TH",
            weekly(&[Weekday::Tuesday, Weekday::Thursday]),
        ),
        (
            "FREQ=MONTHLY;BYMONTHDAY=3",
            Rule::new(Repeats::MonthlyOnDay(3)),
        ),
        ("FREQ=MONTHLY;BYDAY=1TU", Rule::new(fourth)),
        ("FREQ=YEARLY", Rule::new(Repeats::Yearly)),
    ];
    for (text, rule) in rules {
        assert_eq!(read(text).as_ref(), Ok(&rule), "{text}");
        assert_eq!(parts(&rule.to_string()), parts(text));
        assert_eq!(read(&rule.to_string()), Ok(rule));
    }
    // The last day of a rule: read for whole days, and read again as it was written.
    let until = daily().ends(Ends::On(day(THURSDAY)));
    let whole = days(TUESDAY, WEDNESDAY);
    let text = "FREQ=DAILY;UNTIL=20260305";
    assert_eq!(Rule::parse(text, &whole, &berlin()).as_ref(), Ok(&until));
    let written = until.to_string();
    assert!(written.contains("UNTIL=20260305"), "{written}");
    assert_eq!(Rule::parse(&written, &whole, &berlin()), Ok(until));

    let last = Repeats::MonthlyOn {
        nth: -1,
        weekday: Weekday::Tuesday,
    };
    let text = "FREQ=MONTHLY;BYDAY=-1TU";
    let read = Rule::parse(text, &times("2026-03-31", 540, 600), &berlin());
    assert_eq!(read, Ok(Rule::new(last)));
}

/// `REC-005`, J4.1: a part that is not known is refused by its name; so are numbers out of range and
/// text that is no rule.
#[test]
fn rec005_what_is_not_known_is_refused() {
    for (text, part) in [
        ("FREQ=DAILY;BYHOUR=9", "BYHOUR"),
        ("FREQ=YEARLY;BYWEEKNO=20", "BYWEEKNO"),
        ("FREQ=MONTHLY;BYMONTHDAY=3;BYSETPOS=1", "BYSETPOS"),
    ] {
        let Err(RuleError::Unsupported(named)) = read(text) else {
            panic!("{text}: {:?}", read(text));
        };
        assert_eq!(named, part);
    }
    assert!(read("FREQ=DAILY;INTERVAL=1001").is_err());
    assert!(read("FREQ=DAILY;COUNT=0").is_err());
    assert!(read("FREQ=DAILY;COUNT=99999999999999999999").is_err());
    for text in [
        "",
        "FREQ",
        "FREQ=",
        "DAILY",
        "INTERVAL=2",
        "FREQ=DAILY;UNTIL=soon",
        "FREQ=DAILY;FREQ=WEEKLY",
    ] {
        assert!(read(text).is_err(), "{text:?}");
    }
    assert!(read(&"FREQ=DAILY;".repeat(100_000)).is_err());
}

/// `REC-006`: 9:00 in Berlin is 08:00 UTC in March. A rule until 08:00 UTC on Thursday has Thursday
/// as its last time, one until a second earlier has Wednesday.
#[test]
fn rec006_an_end_at_an_instant_is_the_last_start_before_it() {
    for (until, last) in [
        ("20260305T080000Z", THURSDAY),
        ("20260305T075959Z", WEDNESDAY),
    ] {
        let rule = read(&format!("FREQ=DAILY;UNTIL={until}")).unwrap();
        assert_eq!(dates(&rule, TUESDAY, 9).last().unwrap(), last);
    }
    let whole = Rule::parse(
        "FREQ=DAILY;UNTIL=20260305",
        &days(TUESDAY, WEDNESDAY),
        &berlin(),
    );
    assert_eq!(dates(&whole.unwrap(), TUESDAY, 9).last().unwrap(), THURSDAY);
}

/// What takes place from a date on, for so many days.
fn found(schedule: &Schedule, from: &str, days: i64) -> Vec<When> {
    let first = day(from).day_number();
    let all = schedule.within([first, first + days], &berlin());
    let mut all: Vec<_> = all.occurrences.iter().map(|o| o.when).collect();
    all.sort_by_key(|w| w.absolute(&berlin())[0]);
    all
}

/// `REC-010`: 9:00 stays 9:00 in Berlin: 08:00 UTC on 28 March and 07:00 UTC on 29 March 2026, when
/// the clocks have changed; in New York the time follows the zone of the rule.
#[test]
fn rec010_each_time_starts_at_the_same_time_of_day() {
    let all = repeating(
        timed("a", "#A", "2026-03-28", 540, 600),
        daily().ends(Ends::After(2)),
    );
    let all = Schedule::new(vec![all]).unwrap();
    let starts: Vec<_> = found(&all, "2026-03-28", 3)
        .iter()
        .map(|w| w.absolute(&berlin())[0])
        .collect();
    let expected = ["2026-03-28T08:00:00Z", "2026-03-29T07:00:00Z"];
    assert_eq!(starts, expected.map(|t| instant(t).millis()));

    // The clocks of New York changed on 8 March: 9:00 is 14:00 UTC before and 13:00 UTC after.
    let zone = Zone::new("America/New_York").unwrap();
    let when = When::Times {
        start: wall(&zone, "2026-03-07", 540),
        end: wall(&zone, "2026-03-07", 600),
    };
    let repeat = Repeat::new(daily().ends(Ends::After(2)), zone);
    let all = Schedule::new(vec![Appointment::new("a", "#A", when).repeating(repeat)]).unwrap();
    let starts: Vec<_> = found(&all, "2026-03-07", 3)
        .iter()
        .map(|w| w.absolute(&berlin())[0])
        .collect();
    let expected = ["2026-03-07T14:00:00Z", "2026-03-08T13:00:00Z"];
    assert_eq!(starts, expected.map(|t| instant(t).millis()));
}

fn move_of(date: &str, to: &str, from: i64) -> ScheduleChange {
    ScheduleChange {
        occurrence: OccurrenceId::repeated("a", day(date)),
        before: times(date, 540, 600),
        after: times(to, from, from + 60),
        from: None,
        to: None,
    }
}

fn daily_three() -> Schedule {
    let rule = daily().ends(Ends::After(3));
    Schedule::new(vec![repeating(timed("a", "#A", TUESDAY, 540, 600), rule)]).unwrap()
}

/// `REC-010`, `REC-011`, J2.1: a change of one date leaves the others, its inverse puts it back.
#[test]
fn rec010_a_change_of_one_date_leaves_the_others() {
    let old = daily_three();
    let change = move_of(WEDNESDAY, WEDNESDAY, 660);
    let new = old.applied(&change).unwrap();
    let moved = times(WEDNESDAY, 660, 720);
    let (first, last) = (times(TUESDAY, 540, 600), times(THURSDAY, 540, 600));
    assert_eq!(found(&new, MONDAY, 7), [first, moved, last]);
    let id = OccurrenceId::repeated("a", day(WEDNESDAY));
    assert!(new.occurrence(&id).unwrap().moved);
    assert!(
        !new.occurrence(&OccurrenceId::repeated("a", day(TUESDAY)))
            .unwrap()
            .moved
    );
    let back = new.applied(&change.inverse()).unwrap();
    assert_eq!(found(&back, MONDAY, 7), found(&old, MONDAY, 7));
}

/// `REC-011`: the host cancels a date, moves it and puts it back.
#[test]
fn rec011_a_date_is_cancelled_moved_and_put_back() {
    let rule = daily().ends(Ends::After(3));
    let of = |repeat: Repeat| {
        Schedule::new(vec![timed("a", "#A", TUESDAY, 540, 600).repeating(repeat)]).unwrap()
    };
    let plain = Repeat::new(rule, berlin());
    let (first, last) = (times(TUESDAY, 540, 600), times(THURSDAY, 540, 600));
    for gone in [
        plain.clone().without(day(WEDNESDAY)),
        plain.clone().except(day(WEDNESDAY), Exception::Cancelled),
    ] {
        assert_eq!(gone.exceptions().count(), 1);
        let all = of(gone);
        assert_eq!(found(&all, MONDAY, 7), [first, last]);
        assert!(
            all.occurrence(&OccurrenceId::repeated("a", day(WEDNESDAY)))
                .is_none()
        );
    }
    let elsewhere = times("2026-03-07", 600, 660);
    let moved = Exception::Moved {
        when: elsewhere,
        resources: Vec::new(),
    };
    let all = of(plain.except(day(WEDNESDAY), moved));
    assert_eq!(found(&all, MONDAY, 7), [first, last, elsewhere]);
}

/// `REC-012`, J2.2: a change for all dates moves the rule and its exceptions along: Tuesdays and
/// their exception become Wednesdays at 10:00.
#[test]
fn rec012_a_change_of_all_moves_the_rule_and_its_exceptions() {
    let rule = weekly(&[Weekday::Tuesday]).ends(Ends::After(3));
    let repeat = Repeat::new(rule, berlin()).without(day("2026-03-10"));
    let old = Schedule::new(vec![timed("a", "#A", TUESDAY, 540, 600).repeating(repeat)]).unwrap();
    let new = old
        .applied_to_all(&move_of("2026-03-17", "2026-03-18", 600))
        .unwrap();
    let all = [times(WEDNESDAY, 600, 660), times("2026-03-18", 600, 660)];
    assert_eq!(found(&new, MONDAY, 60), all);
    let repeat = new.appointments()[0].repeat().unwrap();
    assert_eq!(
        repeat.rule().repeats(),
        &Repeats::Weekly(vec![Weekday::Wednesday])
    );
    let dates: Vec<_> = repeat.exceptions().map(|(date, _)| date).collect();
    assert_eq!(dates, [day("2026-03-11")]);
}

/// `REC-012`: a rule for the third day of each month is not moved to the fourth, but to another time
/// of the same day.
#[test]
fn rec012_a_change_that_leaves_the_day_of_the_month_is_refused() {
    let rule = Rule::new(Repeats::MonthlyOnDay(3));
    let old = Schedule::new(vec![repeating(timed("a", "#A", TUESDAY, 540, 600), rule)]).unwrap();
    assert!(
        old.applied_to_all(&move_of(TUESDAY, WEDNESDAY, 540))
            .is_err()
    );
    let new = old.applied_to_all(&move_of(TUESDAY, TUESDAY, 600)).unwrap();
    assert_eq!(found(&new, MONDAY, 7), [times(TUESDAY, 600, 660)]);
}

/// `REC-013`, `[limits] found = 5000`, J4.2: six daily appointments give 6,000 dates in 1,000 days;
/// five give exactly 5,000.
#[test]
fn rec013_more_than_5000_dates_are_cut() {
    for (count, cut) in [(5, false), (6, true)] {
        let all = (0..count)
            .map(|n| repeating(timed(&format!("a{n}"), "#A", TUESDAY, 540, 600), daily()));
        let all = Schedule::new(all.collect()).unwrap();
        let first = day(TUESDAY).day_number();
        let found = all.within([first, first + 1000], &berlin());
        assert_eq!((found.occurrences.len(), found.cut), (5000, cut));
    }
}

/// `[limits] repeated_appointment_days = 31`: a repeated appointment lasts at most 31 days.
#[test]
fn rec004_a_repeated_appointment_lasts_at_most_31_days() {
    let rule = Rule::new(Repeats::Yearly);
    let lasts = |count: i64| {
        let end = later(day(TUESDAY), count).to_string();
        let one = Appointment::new("a", "#A", days(TUESDAY, &end));
        Schedule::new(vec![repeating(one, rule.clone())])
    };
    assert!(lasts(31).is_ok());
    assert!(lasts(32).is_err());
}

/// Reliability: rules at the ends of the calendar give what is there and do not panic.
#[test]
fn rec_quality_rules_at_the_end_of_the_calendar() {
    let last = Date::new(9999, 12, 30).unwrap();
    for repeats in [
        Repeats::Daily,
        Repeats::Weekly(vec![last.weekday()]),
        Repeats::MonthlyOnDay(30),
        Repeats::MonthlyOn {
            nth: -1,
            weekday: last.weekday(),
        },
        Repeats::Yearly,
    ] {
        let all = Rule::new(repeats).every(1000).dates(last, last, 9).unwrap();
        assert_eq!(all.first(), Some(&last));
        assert!(all.iter().all(|d| *d >= last));
    }
}
