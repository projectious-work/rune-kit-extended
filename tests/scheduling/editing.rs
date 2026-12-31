//! The menu, the form and what stands beside the calendar (`appointment-editing@v1`,
//! `calendar-hours@v2`). The host takes each edit over.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::schedule::{
    Answer, Appointment, Busy, Guest, OccurrenceId, Schedule, ScheduleEdit, Scope,
};
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, row};
use rune_kit_extended::rune_kit;
use rune_kit_extended::view::schedule::{
    ScheduleEvent, ScheduleMode, ScheduleSide, ScheduleState, ScheduleView,
};

use super::support::*;

struct App {
    calendar: ScheduleState,
    events: Vec<ScheduleEvent>,
    locked: Vec<Id>,
    editable: bool,
    refuse: bool,
    look: Look,
}

fn on_event(app: &mut App, event: ScheduleEvent) {
    if let ScheduleEvent::Edited(edit) = &event {
        if app.refuse {
            app.calendar.refuse("The server is away");
        } else {
            let next = app.calendar.schedule().edited(edit).unwrap();
            app.calendar.set_schedule(next);
        }
    }
    app.events.push(event);
}

fn page(app: &App, cx: &mut Cx<App>) -> El {
    let kit = app.look.kit();
    let mut layers = Vec::new();
    let names = ["Team", "Customers", "Private"];
    let view = ScheduleView::new("Team", |a: &App| &a.calendar, |a| &mut a.calendar)
        .editable(app.editable)
        .locked(app.locked.clone())
        .categories(names)
        .entry("send", "Send by mail")
        .now(at((3, 10, 40)))
        .on_event(|a: &mut App, event, _| on_event(a, event))
        .build_in(app, &kit, &mut layers);
    let side = ScheduleSide::new(|a: &App| &a.calendar, |a| &mut a.calendar)
        .categories(names)
        .now(at((3, 10, 40)))
        .on_event(|a: &mut App, event, _| on_event(a, event))
        .build(app, &kit);
    let (width, height) = cx.window_size();
    let page = row()
        .size(width, height)
        .fill(kit.c.page)
        .padding(12.0)
        .gap(12.0)
        .child(view)
        .children((width > 800.0).then_some(side));
    rune_kit::root(page, layers)
}

fn run(look: Look, change: impl FnOnce(&mut App)) -> Runtime<App> {
    let mut calendar = ScheduleState::new("cal", schedule(), berlin());
    calendar.set_calendar(Some(office()));
    calendar.show(date(3));
    let size = look.size;
    let mut app = App {
        calendar,
        events: Vec::new(),
        locked: Vec::new(),
        editable: true,
        refuse: false,
        look,
    };
    change(&mut app);
    let mut rt = Runtime::new(app, page, size, Env::new(false, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

/// Opens the menu of an element as the second button of the mouse does.
fn menu(rt: &mut Runtime<App>, key: &str) {
    let [x, y] = middle(rt, key);
    rt.pointer_move(x, y);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    settle(rt);
}

fn control(rt: &mut Runtime<App>, letter: &str) {
    let mods = Mods {
        ctrl: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Text(letter.into()),
        mods,
    });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, key: &str, words: &str) {
    click(rt, key);
    press(rt, Key::End);
    words
        .chars()
        .for_each(|c| letter(rt, c.to_string().as_str()));
}

/// The edits that the host heard since the last call.
fn edits(rt: &mut Runtime<App>) -> Vec<ScheduleEdit> {
    let all = std::mem::take(&mut rt.state.events).into_iter();
    all.filter_map(|e| match e {
        ScheduleEvent::Edited(edit) => Some(edit),
        _ => None,
    })
    .collect()
}

fn item<'a>(rt: &'a Runtime<App>, id: &str) -> &'a Appointment {
    let found = rt.state.calendar.schedule().appointment(&Id::new(id));
    found.unwrap_or_else(|| panic!("no {id}"))
}

#[test]
fn ape001_the_second_button_and_the_menu_key_open_the_menu_and_choose() {
    let mut rt = run(WIDE, |_| {});
    menu(&mut rt, "cal/item/lunch");
    assert!(exists(&rt, "cal/menu/open"));
    let chosen = rt.state.calendar.selected().cloned();
    assert_eq!(chosen, Some(OccurrenceId::single("lunch")));
    press(&mut rt, Key::Escape);
    assert!(!exists(&rt, "cal/menu/open"));
    click(&mut rt, "cal/edit/more");
    assert!(exists(&rt, "cal/menu/open"));
    press(&mut rt, Key::Escape);
    focus(&mut rt, "cal/grid");
    press(&mut rt, Key::ContextMenu);
    assert!(exists(&rt, "cal/menu/open"));
}

#[test]
fn ape002_the_menu_changes_one_thing_at_once() {
    let mut rt = run(WIDE, |_| {});
    for (part, choice) in [
        ("busy", "busy/2"),
        ("category", "category/1"),
        ("reminder", "reminder/15"),
    ] {
        menu(&mut rt, "cal/item/lunch");
        click(&mut rt, &format!("cal/menu/{part}"));
        click(&mut rt, &format!("cal/menu/{choice}"));
        assert_eq!(edits(&mut rt).len(), 1, "{part}");
    }
    menu(&mut rt, "cal/item/lunch");
    click(&mut rt, "cal/menu/private");
    let lunch = item(&rt, "lunch");
    assert_eq!(lunch.busy_kind(), Busy::Tentative);
    assert_eq!(lunch.color_number(), 1);
    assert_eq!(lunch.reminder_minutes(), Some(15));
    assert!(lunch.is_private());
    assert!(spoken(&rt).contains("Tentative, Private"));
    edits(&mut rt);
    // What holds already is no edit.
    menu(&mut rt, "cal/item/lunch");
    click(&mut rt, "cal/menu/busy");
    click(&mut rt, "cal/menu/busy/2");
    assert_eq!(edits(&mut rt), []);
}

#[test]
fn ape003_what_cannot_be_changed_offers_only_to_open_and_copy() {
    let mut locked = run(WIDE, |a| a.locked = vec![Id::new("lunch")]);
    let mut fixed = run(WIDE, |a| a.editable = false);
    for rt in [&mut locked, &mut fixed] {
        menu(rt, "cal/item/lunch");
        for part in ["open", "copy", "own/send"] {
            assert!(exists(rt, &format!("cal/menu/{part}")), "{part}");
        }
        for part in ["cut", "busy", "private", "delete"] {
            assert!(!exists(rt, &format!("cal/menu/{part}")), "{part}");
        }
        click(rt, "cal/menu/open");
        assert!(!rt.state.calendar.is_editing());
        press(rt, Key::Delete);
        assert_eq!(edits(rt), []);
    }
    menu(&mut fixed, "cal/slot/20515/480");
    assert!(!exists(&fixed, "cal/menu/new"));
    assert!(exists(&fixed, "cal/menu/go-to"));
}

#[test]
fn ape004_a_change_of_one_that_repeats_asks_for_the_dates() {
    let mut rt = run(WIDE, |_| {});
    let private = |rt: &mut Runtime<App>| {
        menu(rt, "cal/item/standup@2026-03-04");
        click(rt, "cal/menu/private");
    };
    private(&mut rt);
    click(&mut rt, "cal/ask/cancel");
    assert_eq!(edits(&mut rt), []);
    private(&mut rt);
    click(&mut rt, "cal/ask/this");
    let all = edits(&mut rt);
    let [ScheduleEdit::Replace { scope, .. }] = &all[..] else {
        panic!("{all:?}")
    };
    assert_eq!(*scope, Scope::This);
    assert!(!item(&rt, "standup").is_private());
    menu(&mut rt, "cal/item/standup@2026-03-05");
    click(&mut rt, "cal/menu/private");
    click(&mut rt, "cal/ask/all");
    assert!(item(&rt, "standup").is_private());
}

#[test]
fn ape005_the_delete_key_and_the_menu_delete() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Delete);
    assert!(!exists(&rt, "cal/item/lunch"));
    click(&mut rt, "cal/item/standup@2026-03-04");
    press(&mut rt, Key::Backspace);
    click(&mut rt, "cal/ask/this");
    assert!(!exists(&rt, "cal/item/standup@2026-03-04"));
    assert!(exists(&rt, "cal/item/standup@2026-03-05"));
    menu(&mut rt, "cal/item/standup@2026-03-05");
    click(&mut rt, "cal/menu/delete");
    click(&mut rt, "cal/menu/delete/all");
    assert!(!exists(&rt, "cal/item/standup@2026-03-02"));
    assert_eq!(edits(&mut rt).len(), 3);
}

#[test]
fn ape006_a_free_time_offers_new_ones_and_other_views() {
    let mut rt = run(WIDE, |_| {});
    menu(&mut rt, "cal/slot/20518/600");
    click(&mut rt, "cal/menu/new-repeating");
    write(&mut rt, "cal/form/title", "Yoga");
    click(&mut rt, "cal/form/save");
    let yoga = item(&rt, "cal-1");
    assert_eq!(yoga.title(), "Yoga");
    assert_eq!(yoga.when(), times((6, 10, 0), (6, 10, 30)));
    assert!(yoga.repeat().is_some());
    assert_eq!(
        rt.state.calendar.selected(),
        Some(&OccurrenceId::repeated("cal-1", date(6)))
    );
    menu(&mut rt, "cal/slot/20517/600");
    click(&mut rt, "cal/menu/mode");
    click(&mut rt, "cal/menu/mode/month");
    assert_eq!(rt.state.calendar.mode(), ScheduleMode::Month);
    menu(&mut rt, "cal/day/20519");
    click(&mut rt, "cal/menu/new");
    click(&mut rt, "cal/form/save");
    assert!(item(&rt, "cal-2").when().is_days());
    assert_eq!(item(&rt, "cal-2").title(), "No title");
}

#[test]
fn ape007_copies_go_by_keys_to_another_time() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    control(&mut rt, "c");
    assert!(said(&mut rt).contains("Copied: Lunch with Noor"));
    click(&mut rt, "cal/slot/20517/600");
    control(&mut rt, "v");
    assert_eq!(item(&rt, "cal-1").when(), times((5, 10, 0), (5, 11, 0)));
    control(&mut rt, "x");
    click(&mut rt, "cal/slot/20518/600");
    control(&mut rt, "v");
    let found = rt.state.calendar.schedule().appointment(&Id::new("cal-1"));
    assert!(found.is_none_or(|a| a.when() == times((6, 10, 0), (6, 11, 0))));
    click(&mut rt, "cal/item/lunch");
    control(&mut rt, "d");
    assert!(rt.state.calendar.is_editing());
    edits(&mut rt);
    click(&mut rt, "cal/form/save");
    let all = edits(&mut rt);
    assert!(
        matches!(&all[..], [ScheduleEdit::Add(new)] if new.title() == "Lunch with Noor"),
        "{all:?}"
    );
}

#[test]
fn ape008_the_host_adds_entries_and_hears_them() {
    let mut rt = run(WIDE, |_| {});
    menu(&mut rt, "cal/item/lunch");
    click(&mut rt, "cal/menu/own/send");
    let entry = ScheduleEvent::Chosen {
        entry: "send".into(),
        occurrence: OccurrenceId::single("lunch"),
    };
    assert!(rt.state.events.contains(&entry));
}

#[test]
fn ape009_a_refused_edit_changes_nothing_and_says_why() {
    let mut rt = run(WIDE, |a| a.refuse = true);
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Delete);
    assert!(exists(&rt, "cal/item/lunch"));
    assert!(spoken(&rt).contains("Not changed: The server is away"));
    click(&mut rt, "cal/notice/dismiss");
    assert!(!exists(&rt, "cal/notice"));
}

#[test]
fn ape020_the_form_changes_what_was_typed_and_keeps_the_rest() {
    let mut rt = run(WIDE, |_| {});
    let before = item(&rt, "review").clone();
    click(&mut rt, "cal/item/review");
    press(&mut rt, Key::Enter);
    assert!(rt.state.calendar.is_editing());
    write(&mut rt, "cal/form/title", " 2");
    write(&mut rt, "cal/form/place", "Elbe");
    write(&mut rt, "cal/form/guests", "Noor, Mira; Noor");
    press(&mut rt, Key::Enter);
    let after = item(&rt, "review");
    assert_eq!(after.title(), "Design review 2");
    assert_eq!(after.place_text(), Some("Elbe"));
    let guests: Vec<_> = after.guest_list().iter().map(|g| g.name.as_str()).collect();
    assert_eq!(guests, ["Noor", "Mira"]);
    assert_eq!(after.when(), before.when());
    assert_eq!(after.resource_ids(), before.resource_ids());
    assert_eq!(after.note_text(), before.note_text());
    // Without a change there is no edit.
    edits(&mut rt);
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/form/save");
    assert_eq!(edits(&mut rt), []);
}

#[test]
fn ape021_a_whole_day_and_back() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/form/whole-day");
    click(&mut rt, "cal/form/save");
    assert_eq!(item(&rt, "lunch").when(), days(3, 3));
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/form/whole-day");
    click(&mut rt, "cal/form/save");
    assert_eq!(item(&rt, "lunch").when(), times((3, 9, 0), (3, 10, 0)));
}

#[test]
fn ape021_the_end_goes_along_with_the_start() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/form/start/time-hour");
    (0..2).for_each(|_| press(&mut rt, Key::Up));
    click(&mut rt, "cal/form/save");
    assert_eq!(item(&rt, "lunch").when(), times((3, 14, 0), (3, 15, 0)));
}

#[test]
fn ape025_guests_keep_their_answers() {
    let mut rt = run(WIDE, |a| {
        let all = appointments().into_iter().map(|item| {
            let came = Guest::new("Noor").answered(Answer::Accepted);
            if *item.id() == Id::new("lunch") {
                item.guests([came])
            } else {
                item
            }
        });
        let all = Schedule::new(all.collect()).unwrap();
        a.calendar.set_schedule(all);
    });
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    write(&mut rt, "cal/form/guests", ", Mira");
    click(&mut rt, "cal/form/save");
    let guests = item(&rt, "lunch").guest_list();
    let answers: Vec<_> = guests.iter().map(|g| (g.name.as_str(), g.answer)).collect();
    assert_eq!(
        answers,
        [("Noor", Answer::Accepted), ("Mira", Answer::Open)]
    );
}

#[test]
fn chr041_on_a_phone_the_menu_and_the_form_have_room_for_a_finger() {
    let mut rt = run(PHONE, |_| {});
    click(&mut rt, "cal/item/lunch");
    click(&mut rt, "cal/edit/more");
    picture(&mut rt, PHONE.size, "phone-menu");
    let [_, _, _, high] = place(&rt, "cal/menu/open");
    // A second press on the button meets no entry of the menu.
    let [x, _, w, _] = place(&rt, "cal/edit/more");
    assert!(place(&rt, "cal/menu/delete")[0] >= x + w);
    assert!(high >= 44.0, "{high}");
    click(&mut rt, "cal/menu/open");
    picture(&mut rt, PHONE.size, "phone-form");
    for key in ["cal/form/save", "cal/form/cancel", "cal/form/delete"] {
        let [x, _, w, h] = place(&rt, key);
        assert!(h >= 44.0 && x + w <= PHONE.size.0, "{key} {h}");
    }
}

#[test]
fn ape023_an_end_before_the_start_stays_in_the_form() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    // The hour of the end one after another down, below the start.
    click(&mut rt, "cal/form/end/time-hour");
    (0..3).for_each(|_| press(&mut rt, Key::Down));
    click(&mut rt, "cal/form/save");
    assert!(rt.state.calendar.is_editing());
    assert!(spoken(&rt).contains("The end is before the start"));
    assert_eq!(edits(&mut rt), []);
    click(&mut rt, "cal/form/cancel");
    assert!(!rt.state.calendar.is_editing());
}

#[test]
fn ape024_the_form_gives_a_rule_and_opens_all_dates() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/form/repeat/often/daily");
    click(&mut rt, "cal/form/save");
    assert!(exists(&rt, "cal/item/lunch@2026-03-05"));
    click(&mut rt, "cal/item/lunch@2026-03-05");
    press(&mut rt, Key::Enter);
    click(&mut rt, "cal/ask/following");
    write(&mut rt, "cal/form/title", "!");
    click(&mut rt, "cal/form/save");
    let spoken = spoken(&rt);
    assert!(spoken.contains("Lunch with Noor, Wed 4 Mar"));
    assert!(spoken.contains("Lunch with Noor!, Thu 5 Mar"));
    assert!(spoken.contains("Lunch with Noor!, Fri 6 Mar"));
}

#[test]
fn ape026_the_form_of_an_appointment_that_goes_closes() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/lunch");
    press(&mut rt, Key::Enter);
    let rest = appointments();
    let rest = rest.into_iter().filter(|a| *a.id() != Id::new("lunch"));
    let rest = Schedule::new(rest.collect()).unwrap();
    rt.state.calendar.set_schedule(rest);
    settle(&mut rt);
    assert!(!rt.state.calendar.is_editing());
    assert!(!exists(&rt, "cal/form/title"));
    assert!(exists(&rt, "cal/notice"));
}

#[test]
fn ape031_an_invitation_is_answered_in_the_menu() {
    let mut rt = run(WIDE, |a| {
        let all = appointments().into_iter().map(|item| {
            let answer = (*item.id() == Id::new("lunch")).then_some(Answer::Open);
            item.answer(answer)
        });
        a.calendar
            .set_schedule(Schedule::new(all.collect()).unwrap());
    });
    assert!(spoken(&rt).contains("not answered"));
    menu(&mut rt, "cal/item/lunch");
    click(&mut rt, "cal/menu/answer");
    click(&mut rt, "cal/menu/answer/accept");
    assert_eq!(item(&rt, "lunch").own_answer(), Some(Answer::Accepted));
    menu(&mut rt, "cal/item/review");
    assert!(!exists(&rt, "cal/menu/answer"));
}

#[test]
fn chr050_the_work_week_has_the_working_days() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/toolbar/work-week");
    assert_eq!(rt.state.calendar.shown(), Some([date(2), date(7)]));
    assert!(!exists(&rt, "cal/head/20519"));
    focus(&mut rt, "cal/grid");
    (0..4).for_each(|_| press(&mut rt, Key::Right));
    assert_eq!(rt.state.calendar.date(), Some(date(9)));
    click(&mut rt, "cal/toolbar/previous");
    assert_eq!(rt.state.calendar.shown(), Some([date(2), date(7)]));
}

#[test]
fn chr051_a_week_says_its_number() {
    let rt = run(WIDE, |_| {});
    assert!(spoken(&rt).contains("week 10"));
}

#[test]
fn chr052_a_finer_scale_gives_more_room_at_the_same_time_of_day() {
    let mut rt = run(WIDE, |_| {});
    let hour =
        |rt: &Runtime<App>| place(rt, "cal/slot/20514/600")[1] - place(rt, "cal/slot/20514/540")[1];
    let before = hour(&rt);
    menu(&mut rt, "cal/slot/20515/480");
    click(&mut rt, "cal/menu/scale");
    click(&mut rt, "cal/menu/scale/10");
    assert!(exists(&rt, "cal/slot/20514/550"));
    assert!(hour(&rt) > 2.0 * before);
    let [_, top, _, _] = place(&rt, "cal/scroll");
    let first = place(&rt, "cal/slot/20514/480")[1];
    assert!((first - top).abs() < hour(&rt), "{first} {top}");
}

#[test]
fn chr053_a_drag_over_free_time_asks_for_an_appointment_of_that_length() {
    let mut rt = run(WIDE, |_| {});
    let [_, _, _, high] = place(&rt, "cal/slot/20518/600");
    hold(&mut rt, "cal/slot/20518/600", [0.0, 3.0 * high]);
    assert!(exists(&rt, "cal/drawn"));
    let [x, y] = middle(&rt, "cal/slot/20518/600");
    rt.pointer_up(x, y + 3.0 * high);
    settle(&mut rt);
    assert!(rt.state.calendar.is_editing());
    click(&mut rt, "cal/form/save");
    assert_eq!(item(&rt, "cal-1").when(), times((6, 10, 0), (6, 12, 0)));
}

#[test]
fn chr038_the_start_goes_by_its_handle_and_its_button() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/item/plan");
    let [_, _, _, high] = place(&rt, "cal/slot/20514/600");
    let by = [0.0, 2.0 * high];
    drag(&mut rt, "cal/start/plan", by);
    let moved = |rt: &Runtime<App>| {
        let proposals = rt.state.events.iter().filter_map(|e| match e {
            ScheduleEvent::Proposed(p) => Some(p.change.after),
            _ => None,
        });
        proposals.collect::<Vec<_>>().last().copied()
    };
    assert_eq!(moved(&rt), Some(times((4, 14, 0), (4, 16, 0))));
    click(&mut rt, "cal/item/lunch");
    for act in ["start", "up", "apply"] {
        click(&mut rt, &format!("cal/edit/{act}"));
    }
    assert_eq!(moved(&rt), Some(times((3, 11, 45), (3, 13, 0))));
}

#[test]
fn chr060_the_small_month_goes_to_a_day() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/side/after");
    click(
        &mut rt,
        &format!("cal/side/day/{}", date(2).day_number() + 45),
    );
    assert_eq!(rt.state.calendar.mode(), ScheduleMode::Week);
    assert_eq!(
        rt.state.calendar.date().map(|d| d.to_string()),
        Some("2026-04-16".into())
    );
}

#[test]
fn chr061_a_category_can_be_hidden() {
    let mut rt = run(WIDE, |_| {});
    click(&mut rt, "cal/side/category/2");
    assert!(!exists(&rt, "cal/item/lunch"));
    assert!(exists(&rt, "cal/item/review"));
    click(&mut rt, "cal/side/category/2");
    assert!(exists(&rt, "cal/item/lunch"));
}

#[test]
fn chr062_the_search_goes_from_match_to_match() {
    let mut rt = run(WIDE, |_| {});
    write(&mut rt, "cal/side/search", "COURSE");
    assert!(!exists(&rt, "cal/item/lunch"));
    press(&mut rt, Key::Enter);
    let chosen = |rt: &Runtime<App>| rt.state.calendar.selected().cloned();
    assert_eq!(
        chosen(&rt),
        Some(OccurrenceId::repeated("onlinecourse", date(5)))
    );
    click(&mut rt, "cal/side/next");
    assert_eq!(
        chosen(&rt),
        Some(OccurrenceId::repeated("onlinecourse", date(12)))
    );
    rt.state.calendar.set_search("nothing like it");
    settle(&mut rt);
    click(&mut rt, "cal/side/next");
    assert!(exists(&rt, "cal/side/none"));
}

#[test]
fn chr063_a_date_can_be_typed() {
    let mut rt = run(WIDE, |_| {});
    focus(&mut rt, "cal/grid");
    control(&mut rt, "g");
    assert!(exists(&rt, "cal/jump/show"));
    press(&mut rt, Key::Escape);
    assert!(!exists(&rt, "cal/jump/show"));
}
#[test]
fn chr022_an_appointment_of_another_day_is_chosen_where_it_stands() {
    let mut rt = run(WIDE, |_| {});
    let before = place(&rt, "cal/item/lunch");
    click(&mut rt, "cal/item/standup@2026-03-04");
    assert_eq!(place(&rt, "cal/item/lunch"), before);
}
