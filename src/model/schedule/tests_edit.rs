//! Edits of one date, the following ones and all, and reminders (`appointment-editing`).

use super::*;
use crate::model::base::{Id, Joint};
use crate::model::time::{Date, Instant, Weekday, Zone};

/// Monday, 2 March 2026.
const MONDAY: i64 = 20_514;

fn date(day: i64) -> Date {
    Date::from_day_number(MONDAY + day).unwrap()
}

fn at(day: i64, minute: i64) -> Instant {
    Instant::from_millis((MONDAY + day) * 86_400_000 + minute * 60_000).unwrap()
}

fn when(day: i64, from: i64, to: i64) -> When {
    When::Times {
        start: at(day, from),
        end: at(day, to),
    }
}

/// Every Monday and Wednesday, six times, and lunch on Tuesday.
fn schedule() -> Schedule {
    let rule = Rule::new(Repeats::Weekly(vec![Weekday::Monday, Weekday::Wednesday]));
    let repeat = Repeat::new(rule.ends(Ends::After(6)), Zone::utc());
    let team = Appointment::new("team", "Team", when(0, 540, 570)).repeating(repeat);
    let lunch = Appointment::new("lunch", "Lunch", when(1, 720, 780));
    Schedule::new(vec![team, lunch]).unwrap()
}

/// The days after Monday, with titles.
fn shown(schedule: &Schedule) -> Vec<(i64, String)> {
    let found = schedule.within([MONDAY, MONDAY + 60], &Zone::utc());
    let title = |o: &Occurrence| schedule.appointments()[o.at].title().to_owned();
    let day = |o: &Occurrence| o.when.days(&Zone::utc())[0] - MONDAY;
    found
        .occurrences
        .iter()
        .map(|o| (day(o), title(o)))
        .collect()
}

fn days_of(schedule: &Schedule, title: &str) -> Vec<i64> {
    let all = shown(schedule).into_iter();
    all.filter(|(_, t)| t == title).map(|(d, _)| d).collect()
}

fn team(day: i64) -> OccurrenceId {
    OccurrenceId::repeated("team", date(day))
}

fn replace(from: &Schedule, day: i64, scope: Scope, title: &str) -> Schedule {
    let record = from.record(&team(day), scope).unwrap().titled(title);
    let edit = ScheduleEdit::Replace {
        occurrence: team(day),
        scope,
        record,
    };
    from.edited(&edit).unwrap()
}

fn remove(from: &Schedule, occurrence: OccurrenceId, scope: Scope) -> Schedule {
    from.edited(&ScheduleEdit::Remove { occurrence, scope })
        .unwrap()
}

#[test]
fn ape011_an_edit_is_for_one_date_the_following_ones_or_all() {
    let all = schedule();
    assert_eq!(days_of(&all, "Team"), [0, 2, 7, 9, 14, 16]);

    let one = replace(&all, 7, Scope::This, "Other");
    assert_eq!(days_of(&one, "Other"), [7]);
    assert_eq!(days_of(&one, "Team"), [0, 2, 9, 14, 16]);

    let rest = replace(&all, 7, Scope::Following, "Other");
    assert_eq!(days_of(&rest, "Team"), [0, 2]);
    // The number of times goes on, not from the start.
    assert_eq!(days_of(&rest, "Other"), [7, 9, 14, 16]);

    let whole = replace(&all, 7, Scope::All, "Other");
    assert_eq!(days_of(&whole, "Other"), [0, 2, 7, 9, 14, 16]);
    assert_eq!(whole.appointments().len(), 2);
    // From the first date on it is all of them.
    assert_eq!(replace(&all, 0, Scope::Following, "Other"), whole);
}

#[test]
fn ape012_deleting_leaves_the_other_dates() {
    let all = schedule();
    let one = remove(&all, team(7), Scope::This);
    assert_eq!(days_of(&one, "Team"), [0, 2, 9, 14, 16]);
    let rest = remove(&all, team(7), Scope::Following);
    assert_eq!(days_of(&rest, "Team"), [0, 2]);
    for (day, scope) in [(7, Scope::All), (0, Scope::Following)] {
        let none = remove(&all, team(day), scope);
        assert_eq!(shown(&none), [(1, "Lunch".to_owned())]);
    }
    let lunch = remove(&all, OccurrenceId::single("lunch"), Scope::This);
    assert_eq!(lunch.appointments().len(), 1);
    let gone = ScheduleEdit::Remove {
        occurrence: team(1),
        scope: Scope::All,
    };
    assert!(all.edited(&gone).is_err());
}

#[test]
fn ape013_exceptions_stay_where_they_are() {
    let all = remove(&schedule(), team(2), Scope::This);
    let all = remove(&all, team(14), Scope::This);
    let rest = replace(&all, 7, Scope::Following, "Other");
    assert_eq!(days_of(&rest, "Team"), [0]);
    assert_eq!(days_of(&rest, "Other"), [7, 9, 16]);
    let whole = replace(&all, 7, Scope::All, "Other");
    assert_eq!(days_of(&whole, "Other"), [0, 7, 9, 16]);
}

#[test]
fn ape011_another_time_of_one_date_is_an_exception_and_can_go_back() {
    let all = schedule();
    let record = all.record(&team(7), Scope::This).unwrap();
    let edit = |record| ScheduleEdit::Replace {
        occurrence: team(7),
        scope: Scope::This,
        record,
    };
    let later = all
        .edited(&edit(record.clone().at(when(8, 600, 630))))
        .unwrap();
    assert_eq!(later.appointments().len(), 2);
    assert_eq!(days_of(&later, "Team"), [0, 2, 8, 9, 14, 16]);
    assert_eq!(later.edited(&edit(record)).unwrap(), all);
}

#[test]
fn ape015_new_identities_never_meet_old_ones() {
    let one = replace(&schedule(), 7, Scope::This, "Other");
    let named = |s: &Schedule, id: &str| s.appointment(&Id::new(id)).is_some();
    let id = format!("team@{}", date(7));
    assert!(named(&one, &id));
    assert_eq!(one.free_id(&id), format!("{id}-2"));
    assert_eq!(one.free_id("new"), "new");
    let twice = ScheduleEdit::Add(one.appointments()[0].clone());
    assert!(one.edited(&twice).is_err());
}

#[test]
fn ape016_steps_lead_to_the_edited_schedule() {
    let all = schedule();
    let next = remove(
        &replace(&all, 7, Scope::Following, "Other"),
        OccurrenceId::single("lunch"),
        Scope::This,
    );
    let mut shared = all.clone();
    for step in all.steps_to(&next) {
        assert!(shared.apply(&step));
    }
    assert_eq!(shown(&shared), shown(&next));
    assert!(all.steps_to(&all).is_empty());
}

#[test]
fn ape030_reminders_fall_due_once() {
    let all = schedule();
    let record = all.record(&team(0), Scope::All).unwrap().reminder(Some(15));
    let edit = ScheduleEdit::Replace {
        occurrence: team(0),
        scope: Scope::All,
        record,
    };
    let all = all.edited(&edit).unwrap();
    let due = |from, to| {
        let due = all.reminders([from, to], &Zone::utc());
        due.into_iter().map(|r| r.due).collect::<Vec<_>>()
    };
    assert_eq!(due(at(0, 500), at(0, 525)), [at(0, 525)]);
    assert!(due(at(0, 525), at(0, 600)).is_empty());
    assert_eq!(due(at(0, 0), at(3, 0)), [at(0, 525), at(2, 525)]);
    // A reminder a week before, of something beyond the days asked for.
    let early = Appointment::new("fair", "Fair", when(9, 0, 60)).reminder(Some(7 * 1_440));
    let all = Schedule::new(vec![early]).unwrap();
    assert_eq!(all.reminders([at(1, 0), at(2, 0)], &Zone::utc()).len(), 1);
    // Very early ones leave the others as they are, and whole days begin in the zone of the view.
    let days = When::Days {
        start: date(400),
        end: date(401),
    };
    let year = Appointment::new("year", "Year", days).reminder(Some(400 * 1_440 - 5));
    let far = Appointment::new("far", "Far", when(9, 0, 60)).reminder(Some(u32::MAX));
    let near = Appointment::new("near", "Near", when(0, 20, 60)).reminder(Some(15));
    let all = Schedule::new(vec![far, year, near]).unwrap();
    let due = all.reminders([at(0, 0), at(0, 60)], &Zone::utc());
    let names = due.iter().map(|r| r.occurrence.id.appointment.as_str());
    assert_eq!(names.collect::<Vec<_>>(), ["near", "year"]);
}

#[test]
fn ape014_a_rule_follows_its_first_date() {
    let weekly = |days: &[Weekday]| Rule::new(Repeats::Weekly(days.to_vec()));
    let one = weekly(&[Weekday::Monday]).starting(date(3));
    assert_eq!(one, weekly(&[Weekday::Thursday]));
    let two = weekly(&[Weekday::Monday, Weekday::Tuesday]).starting(date(3));
    assert_eq!(
        two.repeats(),
        weekly(&Weekday::ALL[..2]).starting(date(3)).repeats()
    );
    assert!(two.check(date(3)).is_ok());
    for repeats in [
        Repeats::MonthlyOnDay(2),
        Repeats::MonthlyOn {
            nth: 1,
            weekday: Weekday::Monday,
        },
        Repeats::Yearly,
        Repeats::Daily,
    ] {
        let rule = Rule::new(repeats).ends(Ends::On(date(1)));
        for day in [3, 28, 59, 364] {
            assert!(rule.starting(date(day)).check(date(day)).is_ok());
        }
    }
}

#[test]
fn chr038_the_start_moves_up_to_the_end() {
    let zone = Zone::utc();
    let quarter = 15 * 60_000;
    let begun = |by: i64| {
        when(0, 540, 600)
            .begun(by * 60_000, quarter, &zone)
            .unwrap()
    };
    assert_eq!(begun(-30), when(0, 510, 600));
    assert_eq!(begun(300), when(0, 585, 600));
    let days = When::Days {
        start: date(0),
        end: date(2),
    };
    let last = When::day(date(1));
    assert_eq!(days.begun(9 * 86_400_000, quarter, &zone), last);
}

#[test]
fn ape010_an_edit_of_what_is_not_there_is_refused() {
    let before = schedule();
    let gone = OccurrenceId::single("nobody");
    let remove = ScheduleEdit::Remove {
        occurrence: gone,
        scope: Scope::All,
    };
    assert!(before.edited(&remove).is_err());
}

#[test]
fn ape012_nothing_stays_of_a_rule_without_dates() {
    let left = remove(&schedule(), team(0), Scope::This);
    let rest = remove(&left, team(2), Scope::Following);
    assert!(rest.appointment(&Id::new("team")).is_none());
}
