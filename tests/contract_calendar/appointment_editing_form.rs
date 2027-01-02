//! `appointment-editing@v2`: the form (J3).

use rune_kit_extended::model::schedule::{
    Answer, Appointment, Busy, Ends, Repeat, Repeats, Rule, Schedule, When,
};
use rune_kit_extended::model::time::{Weekday, Zone};
use rune_kit_extended::rune::{Key, Mods, Runtime};

use crate::appointment_editing_menu::{desk, menu_of};
use crate::bench::{
    can_use, control, instant, is_seen, mark, name, named, press_at, press_on, shows, shows_mark,
    texts, use_control,
};
use crate::desk::{
    Desk, THURSDAY, TUESDAY, WEDNESDAY, card, cards, choose, daily, days, guest, open, repeating,
    timed, times,
};
use crate::support::{press, press_with, settle, type_text};

/// Opens the form of an appointment.
fn form_of(appointment: Appointment) -> Runtime<Desk> {
    let title = appointment.title().to_owned();
    let mut rt = open(desk(vec![appointment]));
    choose(&mut rt, &title);
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_editing(), "the form does not open");
    rt.state.events.clear();
    rt
}

fn one() -> Appointment {
    timed("a", "#One", TUESDAY, 540, 660)
}

/// Puts other words into a field of the form.
pub fn fill(rt: &mut Runtime<Desk>, field: &str, words: &str) {
    let found = control(rt, field).unwrap_or_else(|| panic!("no {field} in {:#?}", texts(rt)));
    press_on(rt, &found);
    let all = Mods {
        cmd: true,
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::Command('a'), all);
    press(rt, Key::Backspace);
    type_text(rt, words);
}

fn saved(rt: &mut Runtime<Desk>) -> Appointment {
    use_control(rt, &["save"]);
    assert_eq!(rt.state.edits(), 1, "{:#?}", texts(rt));
    assert!(!rt.state.state.is_editing());
    rt.state.state.schedule().appointments()[0].clone()
}

/// Opens the form for all dates of an appointment that repeats, at its first date.
fn form_of_all(appointment: Appointment) -> Runtime<Desk> {
    let title = appointment.title().to_owned();
    let mut rt = open(desk(vec![appointment]));
    let first = cards(&rt, &title)[0].clone();
    press_on(&mut rt, &first);
    press(&mut rt, Key::Enter);
    use_control(&mut rt, &["all_dates"]);
    assert!(rt.state.state.is_editing(), "the form does not open");
    rt.state.events.clear();
    rt
}

/// Chooses a value of a field, whose values stand there or in its list: the first with these words.
fn pick(rt: &mut Runtime<Desk>, field: &str, words: &[&str]) {
    let there = |rt: &Runtime<Desk>| {
        let all = named(rt, words).into_iter().filter(is_seen);
        all.min_by(|a, b| a.rect[3].total_cmp(&b.rect[3]))
    };
    if there(rt).is_none() {
        use_control(rt, &[field]);
    }
    let value = there(rt).unwrap_or_else(|| panic!("no {words:?} in {:#?}", texts(rt)));
    press_on(rt, &value);
}

/// Changes a part of a date or time by the arrow keys: Up adds one to the part with the focus.
fn step(rt: &mut Runtime<Desk>, field: &str, key: &Key) {
    let found = control(rt, field).unwrap_or_else(|| panic!("no {field} in {:#?}", texts(rt)));
    let [x, y, _, h] = found.visible;
    press_at(rt, (x + 10.0, y + h / 2.0));
    press(rt, key.clone());
}

/// `APE-020`, `APE-025`, J3.1: title, place, guests and notes are typed, Enter in a line saves, and
/// what was not touched stays.
#[test]
fn ape020_typed_texts_are_saved_with_one_edit() {
    let before = one().color(1).reminder(Some(30)).resources(["room"]);
    let mut rt = form_of(before.clone());
    fill(&mut rt, "title", "#Two");
    fill(&mut rt, "place", "Room 7");
    fill(&mut rt, "guests", "Ann, Bob");
    fill(&mut rt, "note", "Bring cake");
    let title = control(&rt, "title").unwrap();
    press_on(&mut rt, &title);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.edits(), 1);
    assert!(!rt.state.state.is_editing());
    let expected = before
        .titled("#Two")
        .place("Room 7")
        .guests([guest("Ann"), guest("Bob")])
        .note("Bring cake");
    assert_eq!(rt.state.state.schedule().appointments()[0], expected);
}

/// `APE-020`: without a change nothing is reported.
#[test]
fn ape020_without_a_change_nothing_is_reported() {
    let mut rt = form_of(one().place(" Room ").guests([guest("Lee, Ann")]));
    use_control(&mut rt, &["save"]);
    assert_eq!(rt.state.edits(), 0);
    assert!(!rt.state.state.is_editing());
}

/// `APE-020`: seconds, spaces at the ends and a name with a comma stay when another field changes.
#[test]
fn ape020_what_was_not_changed_keeps_every_detail() {
    let when = When::Times {
        start: instant("2026-03-03T08:00:17Z"),
        end: instant("2026-03-03T09:30:42Z"),
    };
    let before = Appointment::new("a", "#One ", when)
        .place("  Room 7 ")
        .note("line\n\n  last ")
        .guests([guest("Lee, Ann").answered(Answer::Declined)]);
    let mut rt = form_of(before.clone());
    use_control(&mut rt, &["private"]);
    assert_eq!(saved(&mut rt), before.private(true));
}

/// `APE-020`: whole days, the way the time is shown and the category can be set here.
#[test]
fn ape020_boxes_and_lists_of_the_form() {
    let mut rt = form_of(one());
    for field in [
        "title",
        "place",
        "start_date",
        "start_time",
        "end_date",
        "end_time",
        "whole_day",
        "repeat",
        "show_as",
        "reminder",
        "category",
        "private",
        "guests",
        "note",
    ] {
        let field_or_all_day = [
            field,
            if field == "whole_day" {
                "all_day"
            } else {
                field
            },
        ];
        let there = field_or_all_day.iter().any(|f| shows(&rt, &mark(f)));
        assert!(there, "{field} in {:#?}", texts(&rt));
    }
    use_control(&mut rt, &["whole_day", "all_day"]);
    assert_eq!(saved(&mut rt).when(), days(TUESDAY, WEDNESDAY));
}

/// `APE-020`: how the time is shown, the reminder and the category are changed here, each alone.
#[test]
fn ape020_show_as_reminder_and_category_are_saved() {
    let tentative = mark("tentative");
    let before = mark("minutes_before");
    for (field, words, expected) in [
        (
            "show_as",
            vec![tentative.as_str()],
            one().busy(Busy::Tentative),
        ),
        (
            "reminder",
            vec!["10", before.as_str()],
            one().reminder(Some(10)),
        ),
        ("category", vec!["Family"], one().color(1)),
    ] {
        let mut rt = form_of(one());
        pick(&mut rt, field, &words);
        assert_eq!(saved(&mut rt), expected, "{field}");
    }
}

/// `APE-021`: an hour later at the start, the end keeps its distance of two hours.
#[test]
fn ape021_the_end_keeps_its_distance() {
    let mut rt = form_of(one());
    step(&mut rt, "start_time", &Key::Up);
    let When::Times { start, end } = saved(&mut rt).when() else {
        panic!("no times");
    };
    let When::Times { start: before, .. } = times(TUESDAY, 540, 660) else {
        unreachable!()
    };
    assert_ne!(start, before, "the start did not change");
    assert_eq!(end.millis() - start.millis(), 2 * 3_600_000);
}

/// `APE-021`: whole days turned off begin at 9:00.
#[test]
fn ape021_without_whole_days_the_form_begins_at_nine() {
    let mut rt = form_of(Appointment::new("a", "#Fair", days(TUESDAY, WEDNESDAY)));
    use_control(&mut rt, &["whole_day", "all_day"]);
    let When::Times { start, end } = saved(&mut rt).when() else {
        panic!("still whole days");
    };
    let When::Times { start: nine, .. } = times(TUESDAY, 540, 600) else {
        unreachable!()
    };
    assert_eq!(start, nine);
    assert!(end > start);
}

/// `APE-021`: an appointment from 22:00 to midnight takes one day when it becomes whole days: its end
/// counts as the end of Tuesday.
#[test]
fn ape021_an_end_at_midnight_is_the_end_of_the_day_before() {
    let mut desk = desk(vec![timed("a", "#One", TUESDAY, 1320, 1440)]);
    // The week opens at 20:00, so that the appointment is in view.
    desk.state
        .set_calendar(Some(crate::desk::office(20 * 60, 23 * 60)));
    let mut rt = open(desk);
    choose(&mut rt, "#One");
    press(&mut rt, Key::Enter);
    rt.state.events.clear();
    use_control(&mut rt, &["whole_day", "all_day"]);
    assert_eq!(saved(&mut rt).when(), days(TUESDAY, WEDNESDAY));
}

/// `APE-022`: a rule in the zone of New York is named as such in a calendar of Berlin, and saving
/// another title keeps its time. In the zone of the view nothing is named.
#[test]
fn ape022_the_form_names_the_zone_of_the_rule() {
    let zone = Zone::new("America/New_York").unwrap();
    let far = one().repeating(Repeat::new(daily().ends(Ends::After(3)), zone));
    let mut rt = form_of_all(far.clone());
    assert!(
        shows(&rt, "New_York") || shows(&rt, "New York"),
        "{:#?}",
        texts(&rt)
    );
    fill(&mut rt, "title", "#Far");
    assert_eq!(saved(&mut rt), far.titled("#Far"));
    let near = form_of_all(repeating(one(), daily().ends(Ends::After(3))));
    assert!(!shows(&near, "Berlin"));
    assert!(!shows_mark(&near, &["zone_of"]));
}

/// `APE-023`, J3.2: with an end before the start the form stays open and says so, and what was typed
/// stays.
#[test]
fn ape023_an_end_before_the_start_is_said() {
    let mut rt = form_of(timed("a", "#One", TUESDAY, 540, 555));
    fill(&mut rt, "title", "#Typed");
    step(&mut rt, "end_time", &Key::Down);
    use_control(&mut rt, &["save"]);
    assert_eq!(rt.state.edits(), 0);
    assert!(rt.state.state.is_editing());
    assert!(shows_mark(&rt, &["ends_early"]), "{:#?}", texts(&rt));
    assert!(shows(&rt, "#Typed"));
}

/// `APE-023`: without a date the form stays open and says so.
#[test]
fn ape023_a_missing_date_is_said() {
    let mut rt = form_of(one());
    step(&mut rt, "start_date", &Key::Backspace);
    use_control(&mut rt, &["save"]);
    assert_eq!(rt.state.edits(), 0);
    assert!(rt.state.state.is_editing());
    assert!(shows_mark(&rt, &["no_date"]), "{:#?}", texts(&rt));
}

/// `APE-023`: a rule for Tuesdays does not fit another day, a month or a year later it is no Tuesday
/// either: the form stays open and says so.
#[test]
fn ape023_a_rule_that_does_not_fit_the_date_is_said() {
    let tuesdays = Rule::new(Repeats::Weekly(vec![Weekday::Tuesday]));
    let mut rt = form_of_all(repeating(one(), tuesdays));
    step(&mut rt, "start_date", &Key::Up);
    use_control(&mut rt, &["save"]);
    assert_eq!(rt.state.edits(), 0);
    assert!(rt.state.state.is_editing());
    assert!(shows_mark(&rt, &["bad_rule"]), "{:#?}", texts(&rt));
}

/// `APE-024`, J3.3: the form gives an appointment a rule and changes the one of all dates; for a
/// single date of one that repeats it has none to set.
#[test]
fn ape024_the_form_sets_the_rule() {
    let mut rt = form_of(one());
    if control(&rt, "daily").is_none() {
        use_control(&mut rt, &["repeat", "never"]);
    }
    use_control(&mut rt, &["daily"]);
    let after = saved(&mut rt);
    let rule = after.repeat().expect("no rule").rule().clone();
    assert_eq!(*rule.repeats(), Repeats::Daily);

    let mut rt = form_of_all(repeating(one(), daily().ends(Ends::After(3))));
    if control(&rt, "weekly").is_none() {
        use_control(&mut rt, &["repeat", "daily"]);
    }
    use_control(&mut rt, &["weekly"]);
    let after = saved(&mut rt);
    let rule = after.repeat().expect("no rule").rule().clone();
    assert_eq!(*rule.repeats(), Repeats::Weekly(vec![Weekday::Tuesday]));

    let mut rt = open(desk(vec![repeating(one(), daily().ends(Ends::After(3)))]));
    let first = cards(&rt, "#One")[0].clone();
    press_on(&mut rt, &first);
    press(&mut rt, Key::Enter);
    use_control(&mut rt, &["this_date"]);
    assert!(rt.state.state.is_editing());
    if can_use(&rt, "repeat") {
        use_control(&mut rt, &["repeat"]);
    }
    for field in ["daily", "weekly", "monthly", "yearly"] {
        assert!(!can_use(&rt, field), "{field}");
    }
}

/// `APE-012`, `APE-024`, J3.3: from Thursday on another title; the dates before stay as they were.
#[test]
fn ape024_a_change_from_a_date_on_leaves_the_dates_before() {
    let mut rt = open(desk(vec![repeating(one(), daily().ends(Ends::After(4)))]));
    let third = cards(&rt, "#One")
        .into_iter()
        .find(|c| name(c).contains(THURSDAY))
        .unwrap();
    press_on(&mut rt, &third);
    press(&mut rt, Key::Enter);
    use_control(&mut rt, &["following"]);
    fill(&mut rt, "title", "#Late");
    use_control(&mut rt, &["save"]);
    assert_eq!(
        (cards(&rt, "#One").len(), cards(&rt, "#Late").len()),
        (2, 2)
    );
}

/// `APE-025`: names between commas, each once; who was there keeps the answer, who is new has none.
#[test]
fn ape025_guests_are_taken_once_and_keep_their_answers() {
    let before = one().guests([guest("Ann").answered(Answer::Accepted), guest("Bob")]);
    let mut rt = form_of(before);
    fill(&mut rt, "guests", "Ann,  Cleo , Ann,, Cleo");
    let guests = [guest("Ann").answered(Answer::Accepted), guest("Cleo")];
    assert_eq!(saved(&mut rt).guest_list(), guests);
}

/// `APE-026`: the form and the menu close when their appointment goes, and the view says that it
/// changed.
#[test]
fn ape026_form_and_menu_close_when_the_appointment_goes() {
    let mut rt = form_of(one());
    rt.state.state.set_schedule(Schedule::new(vec![]).unwrap());
    settle(&mut rt);
    assert!(!rt.state.state.is_editing());
    assert!(control(&rt, "save").is_none());
    assert!(shows_mark(&rt, &["changed"]), "{:#?}", texts(&rt));

    let mut rt = open(desk(vec![one()]));
    let place = crate::bench::middle(card(&rt, "#One").visible);
    crate::bench::secondary(&mut rt, place);
    assert!(control(&rt, "duplicate").is_some());
    rt.state.state.set_schedule(Schedule::new(vec![]).unwrap());
    settle(&mut rt);
    assert!(control(&rt, "duplicate").is_none());
    assert!(shows_mark(&rt, &["changed"]), "{:#?}", texts(&rt));
}

/// `APE-027`: a press beside the form leaves it open; Escape and Cancel close it without an edit.
#[test]
fn ape027_only_escape_and_cancel_close_the_form() {
    let mut rt = form_of(one());
    fill(&mut rt, "title", "#Typed");
    press_at(&mut rt, (3.0, 897.0));
    assert!(rt.state.state.is_editing());
    assert!(shows(&rt, "#Typed"));
    press(&mut rt, Key::Escape);
    assert!(!rt.state.state.is_editing());
    let mut other = form_of(one());
    fill(&mut other, "title", "#Typed");
    use_control(&mut other, &["cancel"]);
    assert!(!other.state.state.is_editing());
    for rt in [&rt, &other] {
        assert_eq!(rt.state.edits(), 0);
        assert_eq!(rt.state.state.schedule().appointments()[0], one());
    }
}

/// `APE-028`, J3.4: someone else changes place and time while the title is typed; both stay.
#[test]
fn ape028_what_others_changed_meanwhile_stays() {
    let mut rt = form_of(one());
    fill(&mut rt, "title", "#Mine");
    let theirs = one().place("Hall").at(times(WEDNESDAY, 600, 660));
    rt.state
        .state
        .set_schedule(Schedule::new(vec![theirs.clone()]).unwrap());
    settle(&mut rt);
    assert!(rt.state.state.is_editing());
    assert_eq!(saved(&mut rt), theirs.titled("#Mine"));
}

/// `APE-029`, J3.5: of a very long note the form shows only the beginning and says so. The note can
/// not be changed here, and it stays whole when the place changes.
#[test]
fn ape029_a_very_long_text_stays_as_it_is() {
    let note = format!("{}THE END", "All about the trip. ".repeat(50_000));
    let before = one().note(note);
    let mut rt = form_of(before.clone());
    assert!(!shows(&rt, "THE END"));
    assert!(
        shows_mark(&rt, &["too_much", "short", "cut_out"]),
        "{:?}",
        texts(&rt).len()
    );
    fill(&mut rt, "place", "Harbor");
    if let Some(field) = control(&rt, "note") {
        press_on(&mut rt, &field);
        type_text(&mut rt, "x");
    }
    assert_eq!(saved(&mut rt), before.place("Harbor"));
}

/// `APE-029`: a text that makes the form take too long is taken back: the note stays as it was before
/// this change, and the form can still be saved.
#[test]
fn ape029_a_change_that_is_too_long_is_taken_back() {
    let before = one().note("Bring cake");
    let mut rt = form_of(before.clone());
    let note = control(&rt, "note").unwrap();
    press_on(&mut rt, &note);
    // As long as the note that `ape029_a_very_long_text_stays_as_it_is` takes, in one piece as a
    // paste gives it.
    press(&mut rt, Key::Text("All about the trip. ".repeat(50_000)));
    fill(&mut rt, "place", "Harbor");
    assert_eq!(saved(&mut rt), before.place("Harbor"));
}

/// `APE-009`: a form that is refused after the user has made another change does not open again; the
/// reason is shown.
#[test]
fn ape009_a_refused_form_stays_closed_after_a_later_change() {
    let mut rt = form_of(one());
    rt.state.obeys = false;
    fill(&mut rt, "title", "#Typed");
    use_control(&mut rt, &["save"]);
    assert_eq!(rt.state.edits(), 1);
    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["private"]);
    assert_eq!(rt.state.edits(), 1, "the later change is reported");
    rt.state.state.refuse("The hall is closed");
    settle(&mut rt);
    assert!(!rt.state.state.is_editing());
    assert!(shows(&rt, "The hall is closed"), "{:#?}", texts(&rt));
    assert_eq!(rt.state.state.schedule().appointments()[0], one());
}

/// `APE-009`, J1.4: a refused form opens again with the reason and what was typed, but not when its
/// appointment is gone.
#[test]
fn ape009_a_refused_form_opens_again() {
    let begin = || {
        let mut rt = form_of(one());
        rt.state.obeys = false;
        fill(&mut rt, "title", "#Typed");
        fill(&mut rt, "place", "Hall");
        use_control(&mut rt, &["save"]);
        assert_eq!(rt.state.edits(), 1);
        rt
    };
    let mut rt = begin();
    rt.state.state.refuse("The hall is closed");
    settle(&mut rt);
    assert!(rt.state.state.is_editing());
    for words in ["The hall is closed", "#Typed", "Hall"] {
        assert!(shows(&rt, words), "{words}");
    }
    let mut rt = begin();
    rt.state.state.set_schedule(Schedule::new(vec![]).unwrap());
    rt.state.state.refuse("The hall is closed");
    settle(&mut rt);
    assert!(!rt.state.state.is_editing());
    assert!(shows(&rt, "The hall is closed"));
}

/// `[view_schedule] begin_new`, `APE-006`: the host opens the form for a new appointment, and its
/// identity is one that the schedule does not have.
#[test]
fn ape015_a_new_appointment_of_the_form_gets_an_identity_of_its_own() {
    let mut rt = open(desk(vec![one()]));
    rt.state.state.set_new_ids("a");
    for title in ["#Two", "#Three"] {
        rt.state
            .state
            .begin_new(&timed("a", title, WEDNESDAY, 600, 660));
        settle(&mut rt);
        assert!(rt.state.state.is_editing());
        use_control(&mut rt, &["save"]);
    }
    let all = rt.state.state.schedule().appointments();
    let mut ids: Vec<_> = all.iter().map(|a| a.id().to_string()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3, "{all:?}");
}
