//! `calendar-hours@v2`: going through the calendar, choosing, and the column beside it (J2, J5, J6).

use rune_kit_extended::model::schedule::{Answer, OccurrenceId, When};
use rune_kit_extended::rune::{ElementInfo, Key, Mods, Runtime};
use rune_kit_extended::view::schedule::{ScheduleEvent, ScheduleMode};

use crate::bench::{
    berlin, control, count, day, day_text, drag, hold, is_seen, later, letter, look_without_color,
    mark, middle, name, named, part, press_at, press_on, said, shows_mark, texts, use_control,
    wall,
};
use crate::desk::{
    Desk, MONDAY, THURSDAY, TUESDAY, WEDNESDAY, card, cards, choose, days_seen, guest, office,
    open, open_at, slot, slots, stand_at, timed, times,
};
use crate::support::{press, press_with, settle, swipe, type_text};

fn in_mode(mode: ScheduleMode, mut desk: Desk) -> Desk {
    desk.state.set_mode(mode);
    desk
}

fn week(desk: Desk) -> Desk {
    in_mode(ScheduleMode::Week, desk)
}

fn with_command(rt: &mut Runtime<Desk>, sign: char) {
    let mods = Mods {
        cmd: true,
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::Command(sign), mods);
}

/// `CHR-020`, J2.1: the arrows go by a day and by a slot, Home to the start of work, End to the last
/// slot, and each new place is said.
#[test]
fn chr020_the_arrows_go_by_day_and_slot_and_each_place_is_said() {
    let mut desk = week(Desk::new(vec![]));
    desk.state.set_calendar(Some(office(9 * 60, 17 * 60)));
    let mut rt = open(desk);
    stand_at(&mut rt, TUESDAY, 600);
    let steps = [
        (Key::Right, WEDNESDAY, 600),
        (Key::Down, WEDNESDAY, 630),
        (Key::Left, TUESDAY, 630),
        (Key::Up, TUESDAY, 600),
        (Key::Home, TUESDAY, 540),
        (Key::End, TUESDAY, 1410),
    ];
    for (key, date, minute) in steps {
        let pressed = format!("{key:?}");
        press(&mut rt, key);
        assert_eq!(rt.state.cursor(), Some((day(date), minute)), "{pressed}");
        assert_eq!(
            (rt.state.state.date(), rt.state.state.minute()),
            (Some(day(date)), minute)
        );
        let words = said(&mut rt);
        assert!(
            words.contains(&day_text(day(date))),
            "{pressed} says {words:?}"
        );
        assert!(
            words.contains(&crate::bench::time_text(minute)),
            "{pressed} says {words:?}"
        );
    }
}

/// `CHR-020`: Page Down and Page Up go by what is shown, T goes to the time of the host.
#[test]
fn chr020_pages_and_today() {
    let mut desk = week(Desk::new(vec![]));
    desk.now = Some(wall(&berlin(), THURSDAY, 620));
    let mut rt = open(desk);
    stand_at(&mut rt, TUESDAY, 600);
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.cursor(), Some((day("2026-03-10"), 600)));
    press(&mut rt, Key::PageUp);
    assert_eq!(rt.state.cursor(), Some((day(TUESDAY), 600)));
    letter(&mut rt, "t");
    let (date, minute) = rt.state.cursor().unwrap();
    assert_eq!(date, day(THURSDAY));
    assert!(
        (591..=620).contains(&minute),
        "10:20 lies in the slot of {minute}"
    );
}

/// `CHR-020`: in a month the arrows go by a day and a week, Home and End to the ends of the week.
#[test]
fn chr020_the_keys_of_a_month() {
    let mut rt = open(in_mode(ScheduleMode::Month, Desk::new(vec![])));
    let words = day_text(day("2026-03-17"));
    let all = named(&rt, &[&words]).into_iter().filter(is_seen);
    let cell = all.max_by(|a, b| a.rect[3].total_cmp(&b.rect[3])).unwrap();
    // The lower part: the number of the day opens it (`CHR-023`).
    press_at(
        &mut rt,
        (
            cell.rect[0] + cell.rect[2] * 0.5,
            cell.rect[1] + cell.rect[3] * 0.8,
        ),
    );
    let steps = [
        (Key::Right, "2026-03-18"),
        (Key::Down, "2026-03-25"),
        (Key::Left, "2026-03-24"),
        (Key::Up, "2026-03-17"),
        (Key::Home, "2026-03-16"),
        (Key::End, "2026-03-22"),
    ];
    for (key, date) in steps {
        press(&mut rt, key);
        assert_eq!(rt.state.state.date(), Some(day(date)));
    }
}

/// `CHR-020`, `CHR-022`, J2.2: N and P go to the next and the previous appointment and say it;
/// Enter chooses it, the next Enter opens it.
#[test]
fn chr020_n_and_p_go_from_appointment_to_appointment() {
    let mut rt = open(week(Desk::new(vec![
        timed("a", "#One", TUESDAY, 540, 600),
        timed("b", "#Two", THURSDAY, 660, 720),
        timed("c", "#Three", "2026-04-20", 660, 720),
    ])));
    stand_at(&mut rt, TUESDAY, 720);
    letter(&mut rt, "n");
    assert!(said(&mut rt).contains("#Two"));
    assert_eq!(rt.state.state.date(), Some(day(THURSDAY)));
    press(&mut rt, Key::Enter);
    assert!(rt.state.is_selected(&OccurrenceId::single("b")));
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    let opened = ScheduleEvent::Activated(OccurrenceId::single("b"));
    assert_eq!(rt.state.events, [opened]);
    letter(&mut rt, "n");
    assert!(
        said(&mut rt).contains("#Three"),
        "also beyond the days shown"
    );
    letter(&mut rt, "p");
    letter(&mut rt, "p");
    assert!(said(&mut rt).contains("#One"));
    assert_eq!(rt.state.state.date(), Some(day(TUESDAY)));
}

/// `CHR-021`, J2.2: Enter on a free slot, and a second press on it, ask for an appointment of this
/// slot; without editing nothing is asked.
#[test]
fn chr021_a_free_slot_asks_for_an_appointment() {
    let mut rt = open(week(Desk::new(vec![])));
    stand_at(&mut rt, WEDNESDAY, 600);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.requested(), [times(WEDNESDAY, 600, 630)]);
    stand_at(&mut rt, THURSDAY, 660);
    assert!(rt.state.requested().is_empty());
    let there = slot(&rt, THURSDAY, 660);
    press_at(&mut rt, middle(there.rect));
    assert_eq!(rt.state.requested(), [times(THURSDAY, 660, 690)]);

    rt.state.editable = false;
    settle(&mut rt);
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    press_at(&mut rt, middle(there.rect));
    assert!(rt.state.requested().is_empty());
}

/// `CHR-022`: a press chooses, a press on the chosen one opens; each press reports one of them.
/// Escape chooses nothing.
#[test]
fn chr022_a_press_chooses_and_the_next_one_opens() {
    let mut rt = open(week(Desk::new(vec![timed("a", "#One", TUESDAY, 540, 600)])));
    let id = OccurrenceId::single("a");
    let of_choice = |rt: &Runtime<Desk>| -> Vec<ScheduleEvent> {
        let all = rt.state.events.iter().cloned();
        all.filter(|e| !matches!(e, ScheduleEvent::CursorMoved { .. }))
            .collect()
    };
    let one = card(&rt, "#One");
    press_at(&mut rt, middle(one.visible));
    assert_eq!(of_choice(&rt), [ScheduleEvent::Selected(Some(id.clone()))]);
    assert!(rt.state.is_selected(&id));
    rt.state.events.clear();
    press_at(&mut rt, middle(one.visible));
    assert_eq!(of_choice(&rt), [ScheduleEvent::Activated(id)]);
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    assert_eq!(of_choice(&rt), [ScheduleEvent::Selected(None)]);
    assert!(rt.state.state.selected().is_none());
}

/// `CHR-023`: a press on the name of a day opens this day.
#[test]
fn chr023_the_name_of_a_day_opens_it() {
    let mut rt = open(week(Desk::new(vec![])));
    let words = day_text(day(THURSDAY));
    let all = named(&rt, &[&words]).into_iter().filter(is_seen);
    let heads = all.filter(|e| !name(e).contains('['));
    let head = heads
        .min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]))
        .unwrap();
    press_on(&mut rt, &head);
    assert_eq!(rt.state.state.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.state.date(), Some(day(THURSDAY)));
    assert!(
        rt.state
            .events
            .contains(&ScheduleEvent::ModeChanged(ScheduleMode::Day))
    );
}

/// `CHR-024`: 1 to 6 and the buttons choose the mode, each with one event.
#[test]
fn chr024_keys_and_buttons_change_the_mode() {
    let modes = [
        ("1", "day", ScheduleMode::Day),
        ("2", "work_week", ScheduleMode::WorkWeek),
        ("3", "week", ScheduleMode::Week),
        ("4", "month", ScheduleMode::Month),
        ("5", "agenda", ScheduleMode::Agenda),
        ("6", "year", ScheduleMode::Year),
    ];
    let mut rt = open(in_mode(ScheduleMode::Year, Desk::new(vec![])));
    for (_, field, mode) in modes {
        rt.state.events.clear();
        use_control(&mut rt, &[field]);
        assert_eq!(rt.state.state.mode(), mode);
        let changes = rt
            .state
            .events
            .iter()
            .filter(|e| matches!(e, ScheduleEvent::ModeChanged(_)));
        assert_eq!(
            changes.collect::<Vec<_>>(),
            [&ScheduleEvent::ModeChanged(mode)]
        );
    }
    let mut rt = open(week(Desk::new(vec![])));
    stand_at(&mut rt, TUESDAY, 600);
    for (key, _, mode) in modes {
        letter(&mut rt, key);
        assert_eq!(rt.state.state.mode(), mode, "the key {key}");
    }
}

/// `CHR-053`, J6.1: a drag over three free slots shows the time and asks for an appointment of it.
#[test]
fn chr053_a_drag_over_free_slots_asks_for_this_time() {
    let mut rt = open(week(Desk::new(vec![])));
    let (from, to) = (
        slot(&rt, WEDNESDAY, 600).rect,
        slot(&rt, WEDNESDAY, 660).rect,
    );
    let both = |rt: &Runtime<Desk>| {
        let all = texts(rt).into_iter();
        all.filter(|t| t.contains("[10:00]") && t.contains("[11:30]"))
            .count()
    };
    let before = both(&rt);
    hold(&mut rt, middle(from), middle(to));
    assert!(both(&rt) > before, "the time is not shown");
    assert!(rt.state.requested().is_empty());
    let end = middle(to);
    rt.pointer_up(end.0, end.1);
    settle(&mut rt);
    assert_eq!(rt.state.requested(), [times(WEDNESDAY, 600, 690)]);
}

/// `CHR-053`: not without editing, and with touch controls a drag scrolls.
#[test]
fn chr053_without_editing_or_by_finger_nothing_is_asked() {
    let mut desk = week(Desk::new(vec![]));
    desk.editable = false;
    let mut rt = open(desk);
    let (from, to) = (
        slot(&rt, WEDNESDAY, 600).rect,
        slot(&rt, WEDNESDAY, 660).rect,
    );
    drag(&mut rt, middle(from), middle(to));
    assert!(rt.state.requested().is_empty());

    let mut rt = open(week(Desk::new(vec![])));
    rt.set_touch_controls(true);
    settle(&mut rt);
    let from = slot(&rt, WEDNESDAY, 660).rect;
    let before = slot(&rt, WEDNESDAY, 600).rect[1];
    let (x, y) = middle(from);
    swipe(&mut rt, (x, y), (x, y - 120.0), 1.0);
    assert!(rt.state.requested().is_empty());
    assert!(
        slot(&rt, WEDNESDAY, 600).rect[1] < before - 30.0,
        "it scrolls"
    );
}

fn beside(mut desk: Desk) -> Runtime<Desk> {
    desk.side = true;
    open(desk)
}

/// The number of a day in the small month of the column, which is 240 points wide. The first of a
/// number is in the month itself where it is above 7.
fn small_day(rt: &Runtime<Desk>, number: &str) -> ElementInfo {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| is_seen(e) && e.rect[0] < 240.0);
    let mut all = all.filter(|e| e.text.as_deref() == Some(number));
    all.next()
        .unwrap_or_else(|| panic!("no {number} in {:#?}", texts(rt)))
}

/// `CHR-060`, J5.3: a press on a day of the small month goes there in the same mode.
#[test]
fn chr060_the_small_month_goes_to_a_day() {
    let mut rt = beside(week(Desk::new(vec![])));
    let there = small_day(&rt, "18");
    press_on(&mut rt, &there);
    assert_eq!(rt.state.state.date(), Some(day("2026-03-18")));
    assert_eq!(rt.state.state.mode(), ScheduleMode::Week);
    assert!(days_seen(&rt).contains(&"<2026-03-18>".to_owned()));
}

/// `CHR-060`: two buttons show other months without going there; 15 April is then to be had.
#[test]
fn chr060_two_buttons_show_other_months() {
    let mut rt = beside(week(Desk::new(vec![])));
    use_control(&mut rt, &["month_after"]);
    assert_eq!(rt.state.state.date(), Some(day(TUESDAY)));
    let there = small_day(&rt, "15");
    press_on(&mut rt, &there);
    assert_eq!(rt.state.state.date(), Some(day("2026-04-15")));
    use_control(&mut rt, &["month_before"]);
    let there = small_day(&rt, "15");
    press_on(&mut rt, &there);
    assert_eq!(rt.state.state.date(), Some(day("2026-03-15")));
}

/// `CHR-060`, `CHR-041`: the days shown are marked, and not by color alone: with the week from
/// 9 to 15 March shown, the 11th looks or is called unlike the 18th; a week later it is the other
/// way round.
#[test]
fn chr060_the_days_shown_are_marked() {
    let look = |date: &str, number: &str| {
        let mut desk = week(Desk::new(vec![]));
        desk.state.show(day(date));
        let rt = beside(desk);
        let text = small_day(&rt, number).rect;
        let (x, y) = middle(text);
        let all = look_without_color(&rt, [x - 15.0, y - 14.0, 30.0, 28.0]);
        all.into_iter()
            .map(|l| l.replace(number, "N"))
            .collect::<Vec<_>>()
    };
    assert_ne!(look("2026-03-10", "11"), look("2026-03-17", "11"));
    assert_ne!(look("2026-03-10", "18"), look("2026-03-17", "18"));
}

/// Two categories; the number of a color is the place of its name.
fn two_kinds() -> Desk {
    let mut desk = week(Desk::new(vec![
        timed("a", "#Work", TUESDAY, 540, 600).color(0),
        timed("b", "#Home", TUESDAY, 660, 720).color(1),
    ]));
    desk.categories = vec!["Office", "Family"];
    desk
}

/// `CHR-061`, J5.3: the box of a category hides its appointments in every mode and shows them again,
/// and a hidden one is not chosen any more.
#[test]
fn chr061_a_category_is_hidden_in_every_mode() {
    let mut rt = beside(two_kinds());
    choose(&mut rt, "#Work");
    assert!(rt.state.is_selected(&OccurrenceId::single("a")));
    let boxes = named(&rt, &["Office"])
        .into_iter()
        .filter(|e| e.rect[0] < 240.0);
    let office = boxes
        .min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]))
        .unwrap();
    press_on(&mut rt, &office);
    assert!(!rt.state.state.is_shown(0) && rt.state.state.is_shown(1));
    assert!(rt.state.state.selected().is_none());
    for mode in [
        ScheduleMode::Day,
        ScheduleMode::WorkWeek,
        ScheduleMode::Week,
        ScheduleMode::Month,
        ScheduleMode::Agenda,
    ] {
        rt.state.state.set_mode(mode);
        settle(&mut rt);
        assert!(cards(&rt, "#Work").is_empty(), "{mode:?}");
        assert!(!cards(&rt, "#Home").is_empty(), "{mode:?}");
    }
    press_on(&mut rt, &office);
    assert!(rt.state.state.is_shown(0));
    assert!(!cards(&rt, "#Work").is_empty());
}

/// Words are found in the title, the place, the note and the guests.
fn four_places() -> Desk {
    week(Desk::new(vec![
        timed("title", "#Budget", MONDAY, 540, 600),
        timed("place", "#Talk", TUESDAY, 540, 600).place("Budget room"),
        timed("note", "#Call", WEDNESDAY, 540, 600).note("about the budget"),
        timed("guest", "#Visit", THURSDAY, 540, 600)
            .guests([guest("Ann BUDGET").answered(Answer::Open)]),
        timed("other", "#Other", TUESDAY, 660, 720),
    ]))
}

/// `CHR-062`: every mode shows only what has the words, without regard to case; what the search
/// hides is not chosen any more.
#[test]
fn chr062_the_search_leaves_only_what_has_the_words() {
    let mut rt = open(four_places());
    choose(&mut rt, "#Other");
    rt.state.state.set_search("bUdGeT");
    for mode in [
        ScheduleMode::Week,
        ScheduleMode::WorkWeek,
        ScheduleMode::Month,
        ScheduleMode::Agenda,
    ] {
        rt.state.state.set_mode(mode);
        settle(&mut rt);
        for title in ["#Budget", "#Talk", "#Call", "#Visit"] {
            assert!(!cards(&rt, title).is_empty(), "{title} in {mode:?}");
        }
        assert!(cards(&rt, "#Other").is_empty(), "{mode:?}");
    }
    assert!(rt.state.state.selected().is_none());
    rt.state.state.set_search("");
    settle(&mut rt);
    assert!(!cards(&rt, "#Other").is_empty());
}

fn search_for(rt: &mut Runtime<Desk>, words: &str) {
    let field = control(rt, "search").unwrap();
    press_on(rt, &field);
    type_text(rt, words);
    assert_eq!(rt.state.state.search(), words);
}

/// `CHR-062`, J5.3: Enter goes from match to match; one on a Saturday is shown in the week, because
/// the work week leaves it out.
#[test]
fn chr062_enter_goes_to_the_next_match() {
    let mut desk = Desk::new(vec![
        timed("a", "#Budget", WEDNESDAY, 540, 600),
        timed("b", "#Budget two", "2026-03-14", 540, 600),
    ]);
    desk.state.set_mode(ScheduleMode::WorkWeek);
    let mut rt = beside(desk);
    search_for(&mut rt, "budget");
    press(&mut rt, Key::Enter);
    assert!(rt.state.is_selected(&OccurrenceId::single("a")));
    assert_eq!(rt.state.state.mode(), ScheduleMode::WorkWeek);
    press(&mut rt, Key::Enter);
    assert!(rt.state.is_selected(&OccurrenceId::single("b")));
    assert_eq!(rt.state.state.mode(), ScheduleMode::Week);
    assert!(!cards(&rt, "#Budget two").is_empty());
}

/// `CHR-062`, `[limits] search_days = 400`: a match 390 days away is found, one 410 days away is not,
/// and the view says so.
#[test]
fn chr062_a_search_without_a_match_says_so() {
    for (far, found) in [(390, true), (410, false)] {
        let date = later(day(TUESDAY), far).to_string();
        let mut rt = beside(week(Desk::new(vec![timed(
            "a", "#Budget", &date, 540, 600,
        )])));
        search_for(&mut rt, "budget");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.state.selected().is_some(), found, "{far} days");
        assert_eq!(shows_mark(&rt, &["found_none"]), !found, "{far} days");
    }
}

/// `CHR-063`, J5.4: Ctrl+G asks for a date. What is typed follows the order of the date field, so
/// the test types a number for each part: 3 March becomes another day.
#[test]
fn chr063_ctrl_g_asks_for_a_date() {
    let mut desk = week(Desk::with_layer(vec![]));
    desk.obeys = false;
    let mut rt = open(desk);
    stand_at(&mut rt, TUESDAY, 600);
    let before = count(&rt, &mark("go_to"));
    with_command(&mut rt, 'g');
    assert!(
        count(&rt, &mark("go_to")) > before,
        "nothing asks: {:#?}",
        texts(&rt)
    );
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    let moved = rt.state.state.date() != Some(day(TUESDAY));
    assert!(moved, "the date that was entered is not shown");
}

/// `CHR-020`, `CHR-040`: a slot is called by the time of its cursor, in a narrow window too.
#[test]
fn chr020_the_cursor_works_in_a_narrow_window() {
    let mut rt = open_at(week(Desk::new(vec![])), (600.0, 800.0));
    let (_, _, first) = slots(&rt)
        .into_iter()
        .find(|(_, t, p)| t == "[10:00]" && is_seen(p))
        .unwrap();
    press_at(&mut rt, middle(first.rect));
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.state.minute(), 630);
    let words = ["[10:30]", &day_text(rt.state.state.date().unwrap())].map(str::to_owned);
    part(&rt, &[&words[0], &words[1]]);
}

/// `CHR-021`: an appointment that is asked for has the length of the slot, at any scale.
#[test]
fn chr021_the_time_is_that_of_the_slot() {
    let mut rt = open(week(Desk::new(vec![])));
    rt.state.state.set_scale(Some(15));
    settle(&mut rt);
    stand_at(&mut rt, WEDNESDAY, 540);
    press(&mut rt, Key::Enter);
    let asked = rt.state.requested();
    let [When::Times { start, .. }] = asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!(start, wall(&berlin(), WEDNESDAY, 540));
}
