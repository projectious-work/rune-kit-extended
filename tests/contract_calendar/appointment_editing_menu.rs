//! `appointment-editing@v2`: the menu, the keys and the questions (J1, J2).

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Answer, Appointment, Busy, Ends, OccurrenceId, ScheduleEdit, Scope, When,
};
use rune_kit_extended::rune::{Key, Mods, Runtime, TouchPhase};
use rune_kit_extended::view::schedule::{ScheduleEvent, ScheduleMode};

use crate::bench::{
    can_use, control, day, mark, middle, name, press_on, secondary, shows, shows_mark, texts,
    use_control, wall,
};
use crate::desk::{
    Desk, THURSDAY, TUESDAY, WEDNESDAY, card, cards, choose, daily, days, guest, open, open_phone,
    repeating, slot, stand_at, timed, times,
};
use crate::support::{press, press_with, settle};

pub fn desk(appointments: Vec<Appointment>) -> Desk {
    let mut desk = Desk::with_layer(appointments);
    desk.state.set_mode(ScheduleMode::Week);
    desk.categories = vec!["Office", "Family"];
    desk
}

fn one() -> Appointment {
    timed("a", "#One", TUESDAY, 540, 660)
}

fn standup() -> Appointment {
    repeating(
        timed("s", "#Standup", TUESDAY, 540, 600),
        daily().ends(Ends::After(4)),
    )
}

pub fn menu_of(rt: &mut Runtime<Desk>, title: &str) {
    let place = middle(card(rt, title).visible);
    secondary(rt, place);
    rt.state.events.clear();
}

/// Chooses an entry, which may stand in a menu behind another one.
fn entry(rt: &mut Runtime<Desk>, behind: &str, field: &str) {
    if control(rt, field).is_none() {
        use_control(rt, &[behind]);
    }
    use_control(rt, &[field]);
}

fn command(rt: &mut Runtime<Desk>, sign: char) {
    let mods = Mods {
        cmd: true,
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::Command(sign), mods);
}

fn held(rt: &Runtime<Desk>, id: &str) -> Appointment {
    rt.state.appointment(id).unwrap().clone()
}

/// The dates in the week at which appointments with this title begin, and their lengths.
fn all_of(rt: &Runtime<Desk>, title: &str) -> Vec<When> {
    let schedule = rt.state.state.schedule();
    let first = day("2026-03-02").day_number();
    let found = schedule.within([first, first + 7], rt.state.state.zone());
    let all = found.occurrences.into_iter();
    let all = all.filter(|o| schedule.appointment(&o.id.appointment).unwrap().title() == title);
    let mut all: Vec<_> = all.map(|o| o.when).collect();
    all.sort_by_key(|w| w.absolute(rt.state.state.zone())[0]);
    all
}

/// `APE-001`, J1.1: the second button, the menu key, Shift+F10 and "More actions" open the menu and
/// choose the appointment.
#[test]
fn ape001_four_ways_to_the_menu() {
    let is_open =
        |rt: &Runtime<Desk>| control(rt, "delete").is_some() && control(rt, "duplicate").is_some();
    let mut rt = open(desk(vec![one()]));
    assert!(!is_open(&rt));
    menu_of(&mut rt, "#One");
    assert!(is_open(&rt), "the second button: {:#?}", texts(&rt));
    assert!(rt.state.is_selected(&OccurrenceId::single("a")));
    press(&mut rt, Key::Escape);
    assert!(!is_open(&rt));

    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    for (key, mods) in [
        (Key::ContextMenu, Mods::default()),
        (Key::Function(10), shift),
    ] {
        let mut rt = open(desk(vec![one()]));
        choose(&mut rt, "#One");
        press_with(&mut rt, key, mods);
        assert!(is_open(&rt), "a key");
    }
    let mut rt = open(desk(vec![one()]));
    choose(&mut rt, "#One");
    use_control(&mut rt, &["more_actions"]);
    assert!(is_open(&rt), "the button");
}

/// `APE-001`: a finger that stays for a second on an appointment opens its menu.
#[test]
fn ape001_a_long_press_opens_the_menu() {
    let mut rt = open_phone(desk(vec![one()]));
    rt.state.plain = false;
    settle(&mut rt);
    let (x, y) = middle(card(&rt, "#One").visible);
    rt.touch(1, TouchPhase::Started, x, y, 1.0);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Ended, x, y, 2.0);
    settle(&mut rt);
    assert!(control(&rt, "duplicate").is_some(), "{:#?}", texts(&rt));
    assert!(rt.state.is_selected(&OccurrenceId::single("a")));
}

/// `APE-002`, J1.2: the menu sets how the time is shown, the category, the reminder and private, each
/// with one edit; the value that holds already changes nothing.
#[test]
fn ape002_the_menu_sets_four_contents() {
    let mut rt = open(desk(vec![one()]));
    menu_of(&mut rt, "#One");
    entry(&mut rt, "show_as", "tentative");
    assert_eq!(
        (held(&rt, "a").busy_kind(), rt.state.edits()),
        (Busy::Tentative, 1)
    );

    menu_of(&mut rt, "#One");
    entry(&mut rt, "show_as", "tentative");
    assert_eq!(rt.state.edits(), 0, "it held already");

    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["private"]);
    assert_eq!((held(&rt, "a").is_private(), rt.state.edits()), (true, 1));

    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["category"]);
    let family = crate::bench::named(&rt, &["Family"]);
    press_on(&mut rt, family.last().unwrap());
    assert_eq!((held(&rt, "a").color_number(), rt.state.edits()), (1, 1));

    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["reminder"]);
    let all = crate::bench::named(&rt, &["~minutes_before~"]).into_iter();
    let ten = all
        .filter(|e| name(e).contains("10"))
        .min_by(|a, b| a.rect[3].total_cmp(&b.rect[3]));
    press_on(&mut rt, &ten.unwrap());
    assert_eq!(
        (held(&rt, "a").reminder_minutes(), rt.state.edits()),
        (Some(10), 1)
    );
    menu_of(&mut rt, "#One");
    entry(&mut rt, "reminder", "no_reminder");
    assert_eq!(held(&rt, "a").reminder_minutes(), None);
}

/// `APE-002`: the value that holds is marked: its entry is drawn or called unlike after another
/// choice.
#[test]
fn ape002_the_menu_marks_what_holds() {
    let entry_of = |busy: Busy| {
        let mut rt = open(desk(vec![one().busy(busy)]));
        menu_of(&mut rt, "#One");
        if control(&rt, "tentative").is_none() {
            use_control(&mut rt, &["show_as"]);
        }
        let found = control(&rt, "tentative").unwrap();
        crate::bench::look_without_color(&rt, found.rect)
    };
    assert_ne!(entry_of(Busy::Tentative), entry_of(Busy::Away));
}

const CHANGES: [&str; 5] = ["delete", "cut", "show_as", "private", "category"];

/// `APE-003`: without editing, and for an appointment that is locked or waits, the menu has nothing
/// that changes it; to duplicate it needs editing.
#[test]
fn ape003_the_menu_of_what_cannot_change() {
    let offers = |rt: &mut Runtime<Desk>, duplicate: bool, why: &str| {
        menu_of(rt, "#One");
        assert!(
            can_use(rt, "open") && can_use(rt, "copy"),
            "{why}: {:#?}",
            texts(rt)
        );
        for field in CHANGES {
            assert!(!can_use(rt, field), "{why}: {field}");
        }
        assert_eq!(can_use(rt, "duplicate"), duplicate, "{why}");
        assert!(shows(rt, "Write a bill"), "{why}");
    };
    let with_entry = || {
        let mut desk = desk(vec![one()]);
        desk.entry = true;
        desk
    };
    let mut reading = with_entry();
    reading.editable = false;
    offers(&mut open(reading), false, "not editable");
    let mut locked = with_entry();
    locked.locked = vec![Id::new("a")];
    offers(&mut open(locked), true, "locked");
    let mut rt = open(with_entry());
    choose(&mut rt, "#One");
    for key in [Key::Text("m".into()), Key::Right, Key::Enter] {
        press(&mut rt, key);
    }
    assert_eq!(rt.state.proposals().len(), 1);
    offers(&mut rt, true, "waiting");
}

/// `APE-003`: an appointment that gets locked while its form is open is not saved, and the form says
/// why.
#[test]
fn ape003_a_form_of_a_locked_appointment_is_not_saved() {
    let mut rt = open(desk(vec![one()]));
    choose(&mut rt, "#One");
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_editing());
    crate::appointment_editing_form::fill(&mut rt, "title", "#Two");
    rt.state.locked = vec![Id::new("a")];
    settle(&mut rt);
    if can_use(&rt, "save") {
        use_control(&mut rt, &["save"]);
    }
    assert_eq!(rt.state.edits(), 0);
    assert!(
        shows_mark(&rt, &["is_locked", "locked"]),
        "{:#?}",
        texts(&rt)
    );
    assert_eq!(held(&rt, "a").title(), "#One");
}

/// `APE-004`, J1.3: for a stand-up the view asks which dates are meant. Cancel changes nothing.
#[test]
fn ape004_the_view_asks_which_dates_are_meant() {
    let begin = || {
        let mut rt = open(desk(vec![standup()]));
        let place = middle(cards(&rt, "#Standup")[1].visible);
        secondary(&mut rt, place);
        rt.state.events.clear();
        entry(&mut rt, "show_as", "tentative");
        for field in ["this_date", "following", "all_dates"] {
            assert!(
                control(&rt, field).is_some(),
                "{field} in {:#?}",
                texts(&rt)
            );
        }
        assert_eq!(rt.state.edits(), 0);
        rt
    };
    let mut rt = begin();
    use_control(&mut rt, &["cancel"]);
    assert_eq!(rt.state.edits(), 0);
    for (field, scope, tentative) in [
        ("this_date", Scope::This, 1),
        ("following", Scope::Following, 3),
        ("all_dates", Scope::All, 4),
    ] {
        let mut rt = begin();
        let asked = rt.state.state.selected().cloned().unwrap();
        assert_eq!(asked, OccurrenceId::repeated("s", day(WEDNESDAY)));
        use_control(&mut rt, &[field]);
        assert_eq!(rt.state.edits(), 1);
        let edit = rt
            .state
            .events
            .iter()
            .find(|e| matches!(e, ScheduleEvent::Edited(_)));
        let Some(ScheduleEvent::Edited(ScheduleEdit::Replace { scope: given, .. })) = edit else {
            panic!("{edit:?}");
        };
        assert_eq!(*given, scope);
        let schedule = rt.state.state.schedule();
        let first = day("2026-03-02").day_number();
        let found = schedule
            .within([first, first + 7], rt.state.state.zone())
            .occurrences;
        let busy = found.iter().filter(|o| {
            schedule.appointment(&o.id.appointment).unwrap().busy_kind() == Busy::Tentative
        });
        assert_eq!((busy.count(), found.len()), (tentative, 4), "{field}");
    }
}

/// `APE-004`: a date that becomes an appointment of its own stays chosen.
#[test]
fn ape004_a_date_of_its_own_stays_chosen() {
    let mut rt = open(desk(vec![standup()]));
    let place = middle(cards(&rt, "#Standup")[1].visible);
    secondary(&mut rt, place);
    use_control(&mut rt, &["private"]);
    use_control(&mut rt, &["this_date"]);
    let chosen = rt
        .state
        .state
        .selected()
        .cloned()
        .expect("nothing is chosen");
    let schedule = rt.state.state.schedule();
    let occurrence = schedule.occurrence(&chosen).unwrap();
    assert_eq!(occurrence.when, times(WEDNESDAY, 540, 600));
    assert!(
        schedule
            .appointment(&chosen.appointment)
            .unwrap()
            .is_private()
    );
}

/// `APE-005`, J2.3: Delete, Backspace and the menu delete; of a stand-up the dates that are named.
#[test]
fn ape005_an_appointment_is_deleted() {
    for key in [Key::Delete, Key::Backspace] {
        let mut rt = open(desk(vec![one()]));
        choose(&mut rt, "#One");
        press(&mut rt, key);
        assert!(rt.state.appointment("a").is_none());
        assert_eq!(rt.state.edits(), 1);
        assert!(cards(&rt, "#One").is_empty());
    }
    let mut rt = open(desk(vec![one()]));
    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["delete"]);
    assert!(rt.state.appointment("a").is_none());

    for (field, left) in [("this_date", 3), ("following", 1), ("all_dates", 0)] {
        let mut rt = open(desk(vec![standup()]));
        let place = cards(&rt, "#Standup")[1].clone();
        press_on(&mut rt, &place);
        press(&mut rt, Key::Delete);
        assert_eq!(all_of(&rt, "#Standup").len(), 4, "it asks first");
        use_control(&mut rt, &[field]);
        assert_eq!(all_of(&rt, "#Standup").len(), left, "{field}");
    }
}

/// `APE-006`, J2.1: the menu of a free time offers what can be done there, and a new appointment
/// opens the form, which adds one at this time.
#[test]
fn ape006_the_menu_of_a_free_time() {
    let mut rt = open(desk(vec![one()]));
    rt.state.now = Some(wall(rt.state.state.zone(), THURSDAY, 600));
    settle(&mut rt);
    choose(&mut rt, "#One");
    command(&mut rt, 'c');
    let free = middle(slot(&rt, WEDNESDAY, 600).rect);
    secondary(&mut rt, free);
    for field in ["new", "new_all_day", "new_repeating", "paste", "go_to"] {
        assert!(can_use(&rt, field), "{field} in {:#?}", texts(&rt));
    }
    use_control(&mut rt, &["new"]);
    assert!(rt.state.state.is_editing());
    crate::appointment_editing_form::fill(&mut rt, "title", "#New");
    use_control(&mut rt, &["save"]);
    assert_eq!(all_of(&rt, "#New"), [times(WEDNESDAY, 600, 630)]);

    let here = free_at(&rt, THURSDAY);
    secondary(&mut rt, here);
    use_control(&mut rt, &["new_all_day"]);
    crate::appointment_editing_form::fill(&mut rt, "title", "#Day");
    use_control(&mut rt, &["save"]);
    assert_eq!(all_of(&rt, "#Day"), [days(THURSDAY, "2026-03-06")]);

    let here = free_at(&rt, THURSDAY);
    secondary(&mut rt, here);
    use_control(&mut rt, &["new_repeating"]);
    crate::appointment_editing_form::fill(&mut rt, "title", "#Often");
    use_control(&mut rt, &["save"]);
    let all = rt.state.state.schedule().appointments();
    assert!(
        all.iter()
            .any(|a| a.title() == "#Often" && a.repeat().is_some())
    );
}

fn free_at(rt: &Runtime<Desk>, date: &str) -> (f32, f32) {
    middle(slot(rt, date, 720).rect)
}

/// `APE-006`: today, the modes and the time scales stand in this menu too.
#[test]
fn ape006_today_modes_and_scales() {
    let mut rt = open(desk(vec![]));
    rt.state.now = Some(wall(rt.state.state.zone(), "2026-04-20", 600));
    settle(&mut rt);
    let here = free_at(&rt, THURSDAY);
    secondary(&mut rt, here);
    if control(&rt, "scale_minutes").is_none() {
        use_control(&mut rt, &["scale"]);
    }
    let all = crate::bench::named(&rt, &["~scale_minutes~"]).into_iter();
    let quarter = all
        .filter(|e| name(e).contains("15"))
        .min_by(|a, b| a.rect[3].total_cmp(&b.rect[3]));
    press_on(&mut rt, &quarter.expect("no scale of 15 minutes"));
    slot(&rt, THURSDAY, 735);

    let here = free_at(&rt, THURSDAY);
    secondary(&mut rt, here);
    let low = |rt: &Runtime<Desk>, field: &str| {
        let mut all = crate::bench::named(rt, &[&mark(field)]).into_iter();
        all.rfind(|e| e.role.contains("menu") && e.role != "menu")
    };
    let today = low(&rt, "now").expect("no entry for today");
    press_on(&mut rt, &today);
    assert_eq!(rt.state.state.date(), Some(day("2026-04-20")));

    let (_, _, part) = crate::desk::slots(&rt)
        .into_iter()
        .find(|(_, t, _)| t == "[12:00]")
        .unwrap();
    secondary(&mut rt, middle(part.rect));
    let day_mode = low(&rt, "day").expect("no entry for the day");
    press_on(&mut rt, &day_mode);
    assert_eq!(rt.state.state.mode(), ScheduleMode::Day);
}

/// `APE-007`, J2.2: Ctrl+C, a press on another day and Ctrl+V give a copy there, of the same length
/// and contents and with an identity of its own.
#[test]
fn ape007_copy_and_paste() {
    let full = one()
        .place("Room 1")
        .note("Bring cake")
        .guests([guest("Ann")])
        .busy(Busy::Away)
        .color(1)
        .reminder(Some(30));
    let mut rt = open(desk(vec![full.clone()]));
    choose(&mut rt, "#One");
    command(&mut rt, 'c');
    stand_at(&mut rt, THURSDAY, 720);
    for count in 1..=2 {
        command(&mut rt, 'v');
        assert_eq!(rt.state.edits(), count);
    }
    let all = rt.state.state.schedule().appointments().to_vec();
    assert_eq!(all.len(), 3);
    assert_ne!(all[1].id(), all[2].id());
    for copy in all.iter().filter(|a| a.id().as_str() != "a") {
        let expected = full
            .clone()
            .named(copy.id().as_str())
            .at(times(THURSDAY, 720, 840));
        assert_eq!(*copy, expected);
    }
}

/// `APE-007`: cutting takes it away and pasting puts it elsewhere; duplicating gives a second one.
#[test]
fn ape007_cut_and_duplicate() {
    let mut rt = open(desk(vec![one()]));
    choose(&mut rt, "#One");
    command(&mut rt, 'x');
    assert!(all_of(&rt, "#One").is_empty());
    stand_at(&mut rt, WEDNESDAY, 600);
    command(&mut rt, 'v');
    assert_eq!(all_of(&rt, "#One"), [times(WEDNESDAY, 600, 720)]);

    let mut rt = open(desk(vec![one()]));
    choose(&mut rt, "#One");
    command(&mut rt, 'd');
    assert_eq!(all_of(&rt, "#One").len(), 2);
    menu_of(&mut rt, "#One");
    use_control(&mut rt, &["duplicate"]);
    let all = rt.state.state.schedule().appointments();
    assert_eq!(all.len(), 3);
    assert_ne!(all[1].id(), all[2].id());
}

/// `APE-008`: an entry of the host is reported with its name and the appointment.
#[test]
fn ape008_an_entry_of_the_host_is_reported() {
    let mut desk = desk(vec![one()]);
    desk.entry = true;
    let mut rt = open(desk);
    menu_of(&mut rt, "#One");
    let bill = crate::bench::part(&rt, &["Write a bill"]);
    press_on(&mut rt, &bill);
    let chosen = ScheduleEvent::Chosen {
        entry: "bill".into(),
        occurrence: OccurrenceId::single("a"),
    };
    assert_eq!(rt.state.events.iter().filter(|e| **e == chosen).count(), 1);
    assert_eq!(rt.state.edits(), 0);
}

/// `APE-009`, J1.4: one edit, and the view shows what the schedule of the host holds: nothing else
/// until it has the edit. A refusal stays until the user closes it.
#[test]
fn ape009_a_refused_edit_shows_its_reason_until_it_is_closed() {
    let mut desk = desk(vec![one()]);
    desk.obeys = false;
    let mut rt = open(desk);
    choose(&mut rt, "#One");
    press(&mut rt, Key::Delete);
    assert_eq!(rt.state.edits(), 1);
    assert!(
        !cards(&rt, "#One").is_empty(),
        "the host has not deleted it"
    );
    rt.state.state.refuse("Only Ann may delete this");
    settle(&mut rt);
    assert!(shows(&rt, "Only Ann may delete this"));
    stand_at(&mut rt, THURSDAY, 720);
    assert!(shows(&rt, "Only Ann may delete this"), "it stays");
    use_control(&mut rt, &["dismiss"]);
    assert!(!shows(&rt, "Only Ann may delete this"));
}

/// `APE-031`: an invitation can be accepted, accepted perhaps and declined; another appointment
/// offers none of it.
#[test]
fn ape031_an_invitation_is_answered() {
    for (fields, answer) in [
        (["accept", "answered_yes"], Answer::Accepted),
        (["perhaps", "answered_perhaps"], Answer::Tentative),
        (["decline", "answered_no"], Answer::Declined),
    ] {
        let mut rt = open(desk(vec![one().answer(Some(Answer::Open))]));
        menu_of(&mut rt, "#One");
        use_control(&mut rt, &fields);
        assert_eq!(held(&rt, "a").own_answer(), Some(answer));
        assert_eq!(rt.state.edits(), 1);
    }
    let mut rt = open(desk(vec![one()]));
    menu_of(&mut rt, "#One");
    for field in ["accept", "perhaps", "decline"] {
        assert!(!can_use(&rt, field), "{field}");
    }
}

/// `APE-040`, J1.2: place, how the time is shown, an answer and private are part of the name, and
/// are not shown by color alone.
#[test]
fn ape040_the_name_tells_place_busy_answer_and_private() {
    let plain = open(desk(vec![one()]));
    let without = crate::bench::look_without_color(&plain, card(&plain, "#One").rect);
    let calls = |appointment: Appointment| {
        let rt = open(desk(vec![appointment]));
        let card = card(&rt, "#One");
        assert_ne!(crate::bench::look_without_color(&rt, card.rect), without);
        name(&card).to_owned()
    };
    assert!(calls(one().place("Room 1")).contains("Room 1"));
    assert!(calls(one().private(true)).contains(&mark("private")));
    for (busy, field) in [
        (Busy::Free, "free"),
        (Busy::Elsewhere, "elsewhere"),
        (Busy::Tentative, "tentative"),
        (Busy::Away, "away"),
    ] {
        assert!(calls(one().busy(busy)).contains(&mark(field)), "{field}");
    }
    let open_answer = calls(one().answer(Some(Answer::Open)));
    let declined = calls(one().answer(Some(Answer::Declined)));
    assert_ne!(open_answer, declined);
    assert_ne!(open_answer, name(&card(&plain, "#One")));
}
