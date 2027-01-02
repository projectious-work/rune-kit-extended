//! `appointment-editing@v2`: edits of a schedule and its reminders, without a window.

use rune_kit_extended::model::base::{Edit, Joint};
use rune_kit_extended::model::schedule::{
    Answer, Appointment, Busy, Ends, Exception, OccurrenceId, Repeats, Rule, Schedule,
    ScheduleEdit, Scope, When,
};
use rune_kit_extended::model::time::Weekday;

use crate::bench::{berlin, day, later, wall};
use crate::desk::{
    MONDAY, THURSDAY, TUESDAY, WEDNESDAY, daily, days, guest, repeating, timed, times,
};

/// A stand-up at 9:00 on four days from Tuesday on.
fn standup() -> Schedule {
    let rule = daily().ends(Ends::After(4));
    Schedule::new(vec![
        repeating(timed("s", "#Standup", TUESDAY, 540, 555), rule),
        timed("o", "#Other", MONDAY, 600, 660),
    ])
    .unwrap()
}

fn at(id: &str, date: &str) -> OccurrenceId {
    OccurrenceId::repeated(id, day(date))
}

/// Title and time of everything in the week, in order.
fn week(schedule: &Schedule) -> Vec<(String, When)> {
    let first = day(MONDAY).day_number();
    let found = schedule.within([first, first + 7], &berlin());
    let mut all: Vec<_> = found
        .occurrences
        .iter()
        .map(|o| {
            let title = schedule.appointment(&o.id.appointment).unwrap().title();
            (title.to_owned(), o.when)
        })
        .collect();
    all.sort_by_key(|(title, when)| (when.absolute(&berlin())[0], title.clone()));
    all
}

fn replace(
    schedule: &Schedule,
    occurrence: OccurrenceId,
    scope: Scope,
    change: impl Fn(Appointment) -> Appointment,
) -> Schedule {
    let record = change(schedule.record(&occurrence, scope).unwrap());
    let edit = ScheduleEdit::Replace {
        occurrence,
        scope,
        record,
    };
    schedule.edited(&edit).unwrap()
}

fn expected(rows: &[(&str, &str, i64, i64)]) -> Vec<(String, When)> {
    let all = rows.iter();
    all.map(|(title, date, from, to)| ((*title).to_owned(), times(date, *from, *to)))
        .collect()
}

/// `APE-010`: an edit gives a new schedule and leaves the old one.
#[test]
fn ape010_an_edit_leaves_the_old_schedule() {
    let old = standup();
    let before = week(&old);
    let new = old
        .edited(&ScheduleEdit::Add(timed("n", "#New", FRIDAY, 600, 660)))
        .unwrap();
    assert_eq!(week(&old), before);
    assert_eq!(week(&new).len(), before.len() + 1);
    let remove = ScheduleEdit::Remove {
        occurrence: OccurrenceId::single("o"),
        scope: Scope::This,
    };
    let fewer = old.edited(&remove).unwrap();
    assert_eq!(week(&fewer), before[1..]);
    assert_eq!(week(&old), before);
}

const FRIDAY: &str = "2026-03-06";
const SATURDAY: &str = "2026-03-07";

/// `APE-010`: an appointment or a date that the schedule does not have is refused, and so is an
/// identity that exists.
#[test]
fn ape010_an_edit_of_what_is_not_there_is_refused() {
    let old = standup();
    let record = timed("x", "#X", TUESDAY, 540, 555);
    let strangers = [
        (OccurrenceId::single("x"), Scope::This),
        (at("s", SATURDAY), Scope::This),
        (at("s", MONDAY), Scope::Following),
        (at("o", TUESDAY), Scope::This),
    ];
    for (occurrence, scope) in strangers {
        let remove = ScheduleEdit::Remove {
            occurrence: occurrence.clone(),
            scope,
        };
        assert!(old.edited(&remove).is_err(), "{occurrence}");
        let replace = ScheduleEdit::Replace {
            occurrence: occurrence.clone(),
            scope,
            record: record.clone(),
        };
        assert!(old.edited(&replace).is_err(), "{occurrence}");
    }
    assert!(
        old.edited(&ScheduleEdit::Add(timed("s", "#Again", TUESDAY, 0, 60)))
            .is_err()
    );
}

/// `APE-011`: an edit of one date leaves the other three.
#[test]
fn ape011_an_edit_of_one_date_changes_only_this_date() {
    let old = standup();
    let new = replace(&old, at("s", WEDNESDAY), Scope::This, |a| {
        a.titled("#Long").at(times(WEDNESDAY, 600, 660))
    });
    let rows = [
        ("#Other", MONDAY, 600, 660),
        ("#Standup", TUESDAY, 540, 555),
        ("#Long", WEDNESDAY, 600, 660),
        ("#Standup", THURSDAY, 540, 555),
        ("#Standup", FRIDAY, 540, 555),
    ];
    assert_eq!(week(&new), expected(&rows));
    let remove = ScheduleEdit::Remove {
        occurrence: at("s", WEDNESDAY),
        scope: Scope::This,
    };
    let less = old.edited(&remove).unwrap();
    assert_eq!(week(&less), expected(&[rows[0], rows[1], rows[3], rows[4]]));
}

/// `APE-012`: an edit from Thursday on ends the old rule before it; the dates before stay.
#[test]
fn ape012_the_following_dates_become_an_appointment_of_their_own() {
    let old = standup();
    let new = replace(&old, at("s", THURSDAY), Scope::Following, |a| {
        a.titled("#Later").at(times(THURSDAY, 600, 615))
    });
    let rows = [
        ("#Other", MONDAY, 600, 660),
        ("#Standup", TUESDAY, 540, 555),
        ("#Standup", WEDNESDAY, 540, 555),
        ("#Later", THURSDAY, 600, 615),
        ("#Later", FRIDAY, 600, 615),
    ];
    assert_eq!(week(&new), expected(&rows));
    let remove = ScheduleEdit::Remove {
        occurrence: at("s", THURSDAY),
        scope: Scope::Following,
    };
    assert_eq!(week(&old.edited(&remove).unwrap()), expected(&rows[..3]));
}

/// `APE-012`: the new time holds for the date itself too, although it had a time of its own.
#[test]
fn ape012_a_new_time_holds_for_a_date_that_was_moved() {
    let old = standup();
    let moved = Exception::Moved {
        when: times(THURSDAY, 780, 795),
        resources: Vec::new(),
    };
    let appointment = old
        .appointment(&at("s", THURSDAY).appointment)
        .unwrap()
        .clone();
    let repeat = appointment
        .repeat()
        .unwrap()
        .clone()
        .except(day(THURSDAY), moved);
    let schedule = Schedule::new(vec![appointment.repeating(repeat)]).unwrap();
    assert!(week(&schedule).contains(&expected(&[("#Standup", THURSDAY, 780, 795)])[0]));
    let new = replace(&schedule, at("s", THURSDAY), Scope::Following, |a| {
        a.at(times(THURSDAY, 600, 615))
    });
    let rows = [
        ("#Standup", TUESDAY, 540, 555),
        ("#Standup", WEDNESDAY, 540, 555),
        ("#Standup", THURSDAY, 600, 615),
        ("#Standup", FRIDAY, 600, 615),
    ];
    assert_eq!(week(&new), expected(&rows));
}

/// `APE-012`: from the first date on nothing is left of the old appointment, so it goes.
#[test]
fn ape012_an_appointment_without_a_date_goes() {
    let old = standup();
    let new = replace(&old, at("s", TUESDAY), Scope::Following, |a| {
        a.titled("#All")
    });
    assert_eq!(new.appointments().len(), 2);
    assert!(new.appointments().iter().all(|a| a.title() != "#Standup"));
    let remove = ScheduleEdit::Remove {
        occurrence: at("s", TUESDAY),
        scope: Scope::Following,
    };
    assert_eq!(old.edited(&remove).unwrap().appointments().len(), 1);
}

/// The stand-up with Wednesday left out and Thursday at 13:00.
fn with_exceptions() -> Schedule {
    let old = standup();
    let first = old.appointments()[0].clone();
    let moved = Exception::Moved {
        when: times(THURSDAY, 780, 795),
        resources: Vec::new(),
    };
    let repeat = first
        .repeat()
        .unwrap()
        .clone()
        .without(day(WEDNESDAY))
        .except(day(THURSDAY), moved);
    Schedule::new(vec![first.repeating(repeat)]).unwrap()
}

/// `APE-013`: another title for all dates keeps what was moved and left out.
#[test]
fn ape013_an_edit_of_all_keeps_the_exceptions() {
    let new = replace(&with_exceptions(), at("s", FRIDAY), Scope::All, |a| {
        a.titled("#Daily")
    });
    let rows = [
        ("#Daily", TUESDAY, 540, 555),
        ("#Daily", THURSDAY, 780, 795),
        ("#Daily", FRIDAY, 540, 555),
    ];
    assert_eq!(week(&new), expected(&rows));
}

/// `APE-013`: another rule gives its dates anew.
#[test]
fn ape013_another_rule_drops_the_exceptions() {
    let old = with_exceptions();
    let rule = daily().ends(Ends::After(3));
    let new = replace(&old, at("s", TUESDAY), Scope::All, |a| {
        repeating(a, rule.clone())
    });
    let rows = [
        ("#Standup", TUESDAY, 540, 555),
        ("#Standup", WEDNESDAY, 540, 555),
        ("#Standup", THURSDAY, 540, 555),
    ];
    assert_eq!(week(&new), expected(&rows));
}

/// `APE-013`: with Thursday as the first date the rule gives Wednesday no more, so its exception goes;
/// that of Thursday stays.
#[test]
fn ape013_another_first_date_keeps_the_exceptions_that_the_rule_still_gives() {
    let old = with_exceptions();
    let new = replace(&old, at("s", TUESDAY), Scope::All, |a| {
        a.at(times(THURSDAY, 540, 555))
    });
    let appointment = &new.appointments()[0];
    let dates: Vec<_> = appointment
        .repeat()
        .unwrap()
        .exceptions()
        .map(|(date, _)| date)
        .collect();
    assert_eq!(dates, [day(THURSDAY)]);
}

/// `APE-014`: a rule for Tuesdays fits a first date on a Thursday when it is for Thursdays; one for
/// the third day of the month becomes one for the fifth.
#[test]
fn ape014_the_rule_fits_another_first_date() {
    let rules = [
        (
            Repeats::Weekly(vec![Weekday::Tuesday]),
            Repeats::Weekly(vec![Weekday::Thursday]),
        ),
        (Repeats::MonthlyOnDay(3), Repeats::MonthlyOnDay(5)),
        (Repeats::Yearly, Repeats::Yearly),
    ];
    for (before, after) in rules {
        let first = repeating(timed("s", "#S", TUESDAY, 540, 555), Rule::new(before));
        let old = Schedule::new(vec![first]).unwrap();
        let new = replace(&old, at("s", TUESDAY), Scope::All, |a| {
            a.at(times(THURSDAY, 540, 555))
        });
        let rule = new.appointments()[0].repeat().unwrap().rule();
        assert_eq!(rule.repeats(), &after);
        assert_eq!(rule.check(day(THURSDAY)), Ok(()));
        assert_eq!(week(&new), expected(&[("#S", THURSDAY, 540, 555)]));
    }
}

/// `APE-015`: an identity that is taken is never given again.
#[test]
fn ape015_new_appointments_get_identities_of_their_own() {
    let mut schedule = standup();
    for _ in 0..20 {
        let id = schedule.free_id("s");
        assert!(
            schedule
                .appointments()
                .iter()
                .all(|a| a.id().as_str() != id),
            "{id}"
        );
        let new = timed(&id, "#New", FRIDAY, 600, 660);
        schedule = schedule.edited(&ScheduleEdit::Add(new)).unwrap();
    }
    assert_eq!(schedule.appointments().len(), 22);
    // Two edits of single dates give two appointments of their own.
    let one = replace(&standup(), at("s", WEDNESDAY), Scope::This, |a| {
        a.titled("#A")
    });
    let two = replace(&one, at("s", THURSDAY), Scope::This, |a| a.titled("#B"));
    let mut ids: Vec<_> = two
        .appointments()
        .iter()
        .map(|a| a.id().to_string())
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), two.appointments().len());
}

/// `APE-016`: the steps, applied in their order, lead from the one schedule to the other.
#[test]
fn ape016_the_steps_lead_to_the_other_schedule() {
    let old = standup();
    let split = replace(&old, at("s", THURSDAY), Scope::Following, |a| {
        a.titled("#Later")
    });
    let less = old
        .edited(&ScheduleEdit::Remove {
            occurrence: OccurrenceId::single("o"),
            scope: Scope::All,
        })
        .unwrap();
    let more = split
        .edited(&ScheduleEdit::Add(timed("n", "#New", FRIDAY, 0, 60)))
        .unwrap();
    for (from, to) in [
        (&old, &split),
        (&split, &old),
        (&old, &less),
        (&less, &more),
        (&more, &old),
    ] {
        let mut now = from.clone();
        let steps: Vec<Edit<_, _>> = from.steps_to(to);
        for step in &steps {
            assert!(now.apply(step));
        }
        assert_eq!(now.appointments(), to.appointments());
    }
    assert!(old.steps_to(&old).is_empty());
}

/// `APE-030`: the reminders due between two instants: 15 minutes before each date, at the start for
/// 0 minutes, and none for an appointment without one.
#[test]
fn ape030_the_schedule_names_the_reminders_that_are_due() {
    let rule = daily().ends(Ends::After(4));
    let schedule = Schedule::new(vec![
        repeating(timed("s", "#S", TUESDAY, 540, 555).reminder(Some(15)), rule),
        timed("z", "#Z", TUESDAY, 600, 660).reminder(Some(0)),
        timed("w", "#W", "2026-03-10", 540, 600).reminder(Some(7 * 1440)),
        timed("n", "#N", TUESDAY, 540, 600),
    ])
    .unwrap();
    let zone = berlin();
    let due = |from: (&str, i64), to: (&str, i64)| {
        let range = [wall(&zone, from.0, from.1), wall(&zone, to.0, to.1)];
        let mut all: Vec<_> = schedule.reminders(range, &zone).into_iter().collect();
        all.sort_by_key(|r| (r.due, r.occurrence.id.to_string()));
        all.iter()
            .map(|r| (r.occurrence.id.clone(), r.due))
            .collect::<Vec<_>>()
    };
    let expected = [
        (at("s", TUESDAY), wall(&zone, TUESDAY, 525)),
        (OccurrenceId::single("w"), wall(&zone, TUESDAY, 540)),
        (OccurrenceId::single("z"), wall(&zone, TUESDAY, 600)),
        (at("s", WEDNESDAY), wall(&zone, WEDNESDAY, 525)),
    ];
    assert_eq!(due((TUESDAY, 480), (WEDNESDAY, 530)), expected);
    assert_eq!(due((TUESDAY, 526), (TUESDAY, 539)), []);
}

/// `[model_schedule]`: an appointment gives back what it was given, and `busy` is the default.
#[test]
fn ape020_an_appointment_holds_its_contents() {
    let plain = timed("a", "#A", TUESDAY, 540, 600);
    assert_eq!(plain.busy_kind(), Busy::Busy);
    assert_eq!((plain.is_private(), plain.own_answer()), (false, None));
    let full = plain
        .place("Room 1")
        .busy(Busy::Away)
        .private(true)
        .reminder(Some(1440))
        .guests([guest("Ann").answered(Answer::Accepted)])
        .answer(Some(Answer::Open))
        .at(days(TUESDAY, WEDNESDAY));
    assert_eq!(full.place_text(), Some("Room 1"));
    assert_eq!(full.busy_kind(), Busy::Away);
    assert!(full.is_private());
    assert_eq!(full.reminder_minutes(), Some(1440));
    assert_eq!(full.guest_list(), [guest("Ann").answered(Answer::Accepted)]);
    assert_eq!(full.own_answer(), Some(Answer::Open));
    assert_eq!(
        full.when(),
        days(TUESDAY, &later(day(TUESDAY), 1).to_string())
    );
}
