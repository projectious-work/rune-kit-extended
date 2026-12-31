//! The calendar (`calendar-hours@v2`, `recurrence@v1`).

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::schedule::{
    Appointment, OccurrenceId, Schedule, ScheduleChange, When,
};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::view::schedule::{
    ScheduleEvent, ScheduleMode, ScheduleProposal, ScheduleState, ScheduleView,
};

use super::support::*;

/// The host: the state of the view, what it locks and what it heard.
pub struct App {
    pub calendar: ScheduleState,
    pub events: Vec<ScheduleEvent>,
    pub locked: Vec<Id>,
    pub editable: bool,
    pub look: Look,
    /// Whether another page stands in the place of the view.
    pub away: bool,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = app.look.kit();
    if app.away {
        return col();
    }
    let view = ScheduleView::new("Team", |a: &App| &a.calendar, |a| &mut a.calendar)
        .editable(app.editable)
        .locked(app.locked.clone())
        .now(at((3, 10, 40)))
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    col()
        .size(app.look.size.0, app.look.size.1)
        .fill(kit.c.page)
        .padding(12.0)
        .child(view)
}

fn app(look: Look) -> App {
    let mut calendar = ScheduleState::new("cal", schedule(), berlin());
    calendar.set_calendar(Some(office()));
    calendar.set_zone_label(Some("CET".into()));
    calendar.show(date(3));
    App {
        calendar,
        events: Vec::new(),
        locked: Vec::new(),
        editable: true,
        look,
        away: false,
    }
}

fn run(app: App) -> Runtime<App> {
    let size = app.look.size;
    let mut rt = Runtime::new(app, page, size, Env::new(false, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn events(rt: &mut Runtime<App>) -> Vec<ScheduleEvent> {
    std::mem::take(&mut rt.state.events)
}

/// The one proposal among the events.
fn proposal(rt: &mut Runtime<App>) -> ScheduleProposal {
    let all = events(rt).into_iter().filter_map(|e| match e {
        ScheduleEvent::Proposed(proposal) => Some(proposal),
        _ => None,
    });
    let all: Vec<_> = all.collect();
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].clone()
}

fn standup(day: i8) -> OccurrenceId {
    OccurrenceId::repeated("standup", date(day))
}

const GRID: &str = "cal/grid";

#[test]
fn chr010_a_day_shows_appointments_at_their_time_and_overlaps_beside_each_other() {
    let rt = run(app(WIDE));
    let [x, y, w, h] = place(&rt, "cal/item/review");
    let call = place(&rt, "cal/item/call");
    let plan = place(&rt, "cal/item/plan");
    let hour = place(&rt, "cal/slot/20514/600")[1] - place(&rt, "cal/slot/20514/540")[1];
    // An hour and a half, from ten.
    assert!((h - 1.5 * hour).abs() < 3.0, "{h} {hour}");
    assert!((y - place(&rt, "cal/slot/20514/600")[1]).abs() < 1.0);
    // The call overlaps it and stands to its right.
    assert!(call[0] >= x + w && call[1] > y, "{call:?}");
    assert!(plan[0] > call[0] + call[2]);
}

#[test]
fn chr011_the_view_begins_with_the_hours_of_work() {
    let rt = run(app(WIDE));
    let head = place(&rt, "cal/head/20514");
    let first = place(&rt, "cal/slot/20514/480");
    assert!(
        first[1] > head[1] && first[1] < head[1] + 120.0,
        "{first:?}"
    );
    assert!(spoken(&rt).contains("outside working hours"));
}

#[test]
fn chr012_an_appointment_over_midnight_stands_on_both_days() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.go_to(&OccurrenceId::single("release"));
    focus(&mut rt, GRID);
    press(&mut rt, Key::End);
    let evening = place(&rt, "cal/item/release");
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Right);
    (0..48).for_each(|_| press(&mut rt, Key::Up));
    let night = place(&rt, &format!("cal/item/release/{}", date(6).day_number()));
    assert!(night[0] > evening[0]);
}

#[test]
fn chr013_a_narrow_week_shows_as_many_days_as_have_room() {
    let mut rt = run(app(PHONE));
    let shown = |rt: &Runtime<App>| rt.state.calendar.shown().unwrap();
    assert_eq!(shown(&rt), [date(2), date(5)]);
    click(&mut rt, "cal/toolbar/next");
    assert_eq!(shown(&rt), [date(5), date(8)]);
    for key in [
        "cal/toolbar/previous",
        "cal/toolbar/next",
        "cal/toolbar/today",
    ] {
        let [_, _, w, h] = place(&rt, key);
        assert!(w >= 44.0 && h >= 44.0, "{key} {w} {h}");
    }
}

#[test]
fn chr014_a_crowded_time_says_how_many_more_and_leads_to_them() {
    let mut app = app(WIDE);
    let many = (0..9)
        .map(|at| Appointment::new(format!("m{at}"), "Meeting", times((3, 9, 0), (3, 10, 0))));
    let many = Schedule::new(many.collect()).unwrap();
    app.calendar.set_schedule(many);
    let mut rt = run(app);
    assert!(spoken(&rt).contains("more on Tue 3 Mar 2026, show the day"));
    click(&mut rt, &format!("cal/more/{}/540", date(3).day_number()));
    assert_eq!(rt.state.calendar.mode(), ScheduleMode::Day);
    // A day has room for all of them.
    (0..9).for_each(|at| assert!(exists(&rt, &format!("cal/item/m{at}"))));
}

#[test]
fn chr016_the_same_appointment_in_another_time_zone() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.set_zone(Zone::new("Asia/Tokyo").unwrap());
    rt.state
        .calendar
        .set_second_zone(Some((berlin(), "Berlin".into())));
    settle(&mut rt);
    let said = spoken(&rt);
    assert!(
        said.contains("Design review, Mon 2 Mar 2026, 18:00 to 19:30"),
        "{said}"
    );
    assert!(said.contains("Release night, Fri 6 Mar 2026, 06:00 to 09:30"));
}

#[test]
fn chr020_the_keys_go_through_days_times_and_appointments() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    let moved = |date, minute| ScheduleEvent::CursorMoved { date, minute };
    assert_eq!(events(&mut rt), [moved(date(3), 510), moved(date(4), 510)]);
    assert!(said(&mut rt).contains("Wed 4 Mar 2026, 08:30"));
    letter(&mut rt, "n");
    assert_eq!(
        events(&mut rt),
        [ScheduleEvent::Selected(Some(OccurrenceId::single("fair")))]
    );
    letter(&mut rt, "n");
    assert_eq!(events(&mut rt), [ScheduleEvent::Selected(Some(standup(4)))]);
    assert!(said(&mut rt).contains("Stand-up, Wed 4 Mar 2026, 09:00 to 09:15, repeats"));
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), [ScheduleEvent::Activated(standup(4))]);
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.calendar.date(), Some(date(11)));
    letter(&mut rt, "t");
    assert_eq!(rt.state.calendar.date(), Some(date(3)));
    assert_eq!(rt.state.calendar.minute(), 630);
}

#[test]
fn chr021_a_slot_in_the_change_of_the_clocks_is_as_long_as_the_others() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.show(date(29));
    settle(&mut rt);
    focus(&mut rt, GRID);
    while rt.state.calendar.minute() > 150 {
        press(&mut rt, Key::Up);
    }
    events(&mut rt);
    press(&mut rt, Key::Enter);
    // The clocks go from 2:00 to 3:00.
    let expected = times((29, 3, 30), (29, 4, 0));
    assert_eq!(events(&mut rt), [ScheduleEvent::Requested(expected)]);
}

#[test]
fn chr021_enter_and_a_second_press_on_a_free_slot_ask_for_an_appointment() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    let wanted = ScheduleEvent::Requested(times((3, 8, 0), (3, 8, 30)));
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), std::slice::from_ref(&wanted));
    click(&mut rt, "cal/slot/20515/480");
    assert_eq!(events(&mut rt), [wanted]);
    let day = date(3).day_number();
    click(&mut rt, &format!("cal/allday/{day}"));
    let whole = When::day(date(3)).unwrap();
    assert_eq!(events(&mut rt), [ScheduleEvent::Requested(whole)]);
    rt.state.editable = false;
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), []);
}

#[test]
fn chr030_a_drag_moves_an_appointment_by_quarters_and_days() {
    let mut rt = run(app(WIDE));
    let hour = place(&rt, "cal/slot/20514/600")[1] - place(&rt, "cal/slot/20514/540")[1];
    let day = place(&rt, "cal/head/20515")[0] - place(&rt, "cal/head/20514")[0];
    hold(&mut rt, "cal/item/lunch", [day * 1.1, hour * 1.3]);
    assert!(spoken(&rt).contains("Lunch"));
    assert_eq!(
        events(&mut rt),
        [ScheduleEvent::Selected(Some(OccurrenceId::single("lunch")))]
    );
    let [x, y] = middle(&rt, "cal/item/lunch");
    rt.pointer_up(x + day * 1.1, y + hour * 1.3);
    settle(&mut rt);
    let proposal = proposal(&mut rt);
    let expected = ScheduleChange {
        occurrence: OccurrenceId::single("lunch"),
        before: times((3, 12, 0), (3, 13, 0)),
        after: times((4, 13, 15), (4, 14, 15)),
        from: None,
        to: None,
    };
    assert_eq!(proposal.change, expected);
    // The host has the last word: until then it stays where it was and says that it waits.
    assert_eq!(rt.state.calendar.schedule(), &schedule());
    assert!(spoken(&rt).contains("13:00, waiting for an answer"));
    assert_eq!(
        rt.state.calendar.reject(proposal.number, "Noor is away"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(spoken(&rt).contains("Not changed, Lunch with Noor: Noor is away"));
    assert_eq!(
        rt.state.calendar.reject(proposal.number, "late"),
        Applied::Stale
    );
}

#[test]
fn chr031_the_end_goes_by_its_handle_and_not_below_a_quarter() {
    let mut rt = run(app(WIDE));
    click(&mut rt, "cal/item/lunch");
    assert!(!exists(&rt, "cal/end/plan"));
    events(&mut rt);
    drag(&mut rt, "cal/end/lunch", [0.0, -200.0]);
    assert_eq!(
        proposal(&mut rt).change.after,
        times((3, 12, 0), (3, 12, 15))
    );
}

#[test]
fn chr032_a_finger_scrolls_with_an_appointment_that_is_not_chosen() {
    let mut rt = run(app(PHONE));
    drag(&mut rt, "cal/item/lunch", [0.0, 90.0]);
    assert!(
        !events(&mut rt)
            .iter()
            .any(|e| matches!(e, ScheduleEvent::Proposed(_)))
    );
    click(&mut rt, "cal/item/lunch");
    assert!(rt.state.calendar.selected().is_some());
    events(&mut rt);
    drag(&mut rt, "cal/item/lunch", [0.0, 60.0]);
    assert_eq!(
        proposal(&mut rt).change.after,
        times((3, 13, 0), (3, 14, 0))
    );
}

#[test]
fn chr033_the_keys_and_buttons_change_as_a_drag_does() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    rt.state.calendar.go_to(&OccurrenceId::single("lunch"));
    settle(&mut rt);
    letter(&mut rt, "m");
    assert!(said(&mut rt).contains("Enter applies, Escape cancels"));
    for key in [Key::Down, Key::Right, Key::Enter] {
        press(&mut rt, key);
    }
    let first = proposal(&mut rt);
    assert_eq!(first.change.after, times((4, 12, 15), (4, 13, 15)));
    assert!(said(&mut rt).contains("Proposed, waiting for an answer"));
    // It waits: no second change on top of it.
    letter(&mut rt, "m");
    assert!(!rt.state.calendar.is_changing());
    assert_eq!(rt.state.calendar.accept(first.number), Applied::Accepted);
    settle(&mut rt);
    click(&mut rt, "cal/edit/end");
    click(&mut rt, "cal/edit/down");
    click(&mut rt, "cal/edit/down");
    click(&mut rt, "cal/edit/up");
    click(&mut rt, "cal/edit/apply");
    assert_eq!(
        proposal(&mut rt).change.after,
        times((3, 12, 0), (3, 13, 15))
    );
}

#[test]
fn chr022_one_press_chooses_and_the_next_one_opens() {
    for look in [WIDE, PHONE] {
        let mut rt = run(app(look));
        let id = OccurrenceId::single("lunch");
        for wanted in [
            ScheduleEvent::Selected(Some(id.clone())),
            ScheduleEvent::Activated(id),
        ] {
            let [x, y] = middle(&rt, "cal/item/lunch");
            rt.pointer_move(x, y);
            rt.pointer_down(x, y);
            settle(&mut rt);
            rt.pointer_up(x, y);
            settle(&mut rt);
            assert_eq!(events(&mut rt), [wanted]);
        }
        // A screen reader presses without a pointer.
        rt.state.calendar.clear_selection();
        settle(&mut rt);
        click(&mut rt, "cal/item/lunch");
        assert_eq!(events(&mut rt).len(), 1);
    }
}

#[test]
fn chr030_a_drag_is_no_press_as_well() {
    for by in [5.0, 8.0, 30.0, 60.0] {
        let mut rt = run(app(WIDE));
        click(&mut rt, "cal/item/plan");
        events(&mut rt);
        drag(&mut rt, "cal/item/plan", [0.0, by]);
        let all = events(&mut rt);
        assert!(all.len() <= 1, "{by} {all:?}");
        assert!(
            !matches!(all.first(), Some(ScheduleEvent::Activated(_))),
            "{by}"
        );
    }
}

#[test]
fn chr011_a_view_that_was_away_stands_where_the_user_left_it() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::End);
    let slot = format!("cal/slot/{}/1410", date(3).day_number());
    let before = place(&rt, &slot);
    rt.state.away = true;
    settle(&mut rt);
    assert!(!exists(&rt, &slot));
    rt.state.away = false;
    settle(&mut rt);
    assert_eq!(place(&rt, &slot), before);
}

#[test]
fn chr034_escape_gives_a_change_up() {
    let mut rt = run(app(WIDE));
    click(&mut rt, "cal/item/lunch");
    letter(&mut rt, "e");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Escape);
    assert!(!rt.state.calendar.is_changing());
    assert!(said(&mut rt).contains("Cancelled"));
    hold(&mut rt, "cal/item/lunch", [0.0, 80.0]);
    press(&mut rt, Key::Escape);
    assert!(!rt.state.calendar.is_changing());
    rt.pointer_up(0.0, 0.0);
    settle(&mut rt);
    let all = events(&mut rt);
    assert!(
        !all.iter().any(|e| matches!(e, ScheduleEvent::Proposed(_))),
        "{all:?}"
    );
}

#[test]
fn chr035_a_locked_appointment_stays_and_says_why() {
    let mut app = app(WIDE);
    app.locked = vec![id("lunch")];
    let mut rt = run(app);
    drag(&mut rt, "cal/item/lunch", [0.0, 80.0]);
    assert!(spoken(&rt).contains("Lunch with Noor is locked"));
    assert_eq!(events(&mut rt), []);
    click(&mut rt, "cal/notice/dismiss");
    assert!(!exists(&rt, "cal/notice"));
}

#[test]
fn chr036_a_change_reports_what_it_overlaps() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.go_to(&OccurrenceId::single("review"));
    focus(&mut rt, GRID);
    letter(&mut rt, "m");
    // Two days later the planning has the room from 13:00.
    for key in [Key::Right, Key::Right] {
        press(&mut rt, key);
    }
    (0..12).for_each(|_| press(&mut rt, Key::Down));
    assert!(said(&mut rt).contains("taken by Planning"));
    press(&mut rt, Key::Enter);
    assert_eq!(proposal(&mut rt).conflicts, [OccurrenceId::single("plan")]);
}

#[test]
fn chr037_a_schedule_that_changes_meanwhile_ends_the_change() {
    let mut rt = run(app(WIDE));
    click(&mut rt, "cal/item/lunch");
    letter(&mut rt, "m");
    let mut others = appointments();
    others.retain(|a| a.id() != &id("holiday"));
    rt.state
        .calendar
        .set_schedule(Schedule::new(others.clone()).unwrap());
    assert!(rt.state.calendar.is_changing());
    others.retain(|a| a.id() != &id("lunch"));
    rt.state
        .calendar
        .set_schedule(Schedule::new(others).unwrap());
    settle(&mut rt);
    assert!(!rt.state.calendar.is_changing());
    assert!(spoken(&rt).contains("the change was cancelled"));
}

#[test]
fn rec010_one_time_of_a_repeated_appointment_changes_alone_or_all_do() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.go_to(&standup(4));
    focus(&mut rt, GRID);
    letter(&mut rt, "m");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    let change = proposal(&mut rt).change;
    assert_eq!(change.occurrence, standup(4));
    let when = |schedule: &Schedule, day| schedule.occurrence(&standup(day)).unwrap().when;
    let one = schedule().applied(&change).unwrap();
    assert_eq!(when(&one, 4), times((4, 9, 15), (4, 9, 30)));
    assert_eq!(when(&one, 5), times((5, 9, 0), (5, 9, 15)));
    let all = schedule().applied_to_all(&change).unwrap();
    assert_eq!(when(&all, 5), times((5, 9, 15), (5, 9, 30)));
}

#[test]
fn rec020_the_agenda_lists_what_comes_and_goes_by_keys() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.set_mode(ScheduleMode::Agenda);
    settle(&mut rt);
    let shown = named(&rt, "listboxoption");
    assert!(
        shown[0].starts_with("Stand-up, Tue 3 Mar 2026"),
        "{shown:?}"
    );
    assert!(shown[2].starts_with("Trade fair, Wed 4 Mar 2026 to Fri 6 Mar 2026"));
    focus(&mut rt, GRID);
    (0..30).for_each(|_| press(&mut rt, Key::Down));
    let chosen = rt.state.calendar.selected().unwrap().clone();
    let key = format!("cal/item/{chosen}");
    let [_, y, _, h] = place(&rt, &key);
    assert!(y > 0.0 && y + h <= WIDE.size.1, "{key} {y}");
    press(&mut rt, Key::Enter);
    assert_eq!(
        events(&mut rt).last(),
        Some(&ScheduleEvent::Activated(chosen))
    );
}

#[test]
fn rec021_an_agenda_without_appointments_says_so() {
    let mut app = app(WIDE);
    app.calendar.set_schedule(Schedule::default());
    app.calendar.set_mode(ScheduleMode::Agenda);
    assert!(spoken(&run(app)).contains("Nothing planned"));
}

#[test]
fn rec023_a_year_says_how_much_each_day_has_and_opens_it() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.set_mode(ScheduleMode::Year);
    settle(&mut rt);
    let cells = named(&rt, "gridcell");
    assert_eq!(cells.len(), 365);
    assert!(
        cells.iter().any(|c| c == "Thu 5 Mar 2026, appointments: 4"),
        "{cells:?}"
    );
    click(&mut rt, &format!("cal/day/{}", date(12).day_number()));
    assert_eq!(rt.state.calendar.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.calendar.date(), Some(date(12)));
}

#[test]
fn chr017_a_month_shows_titles_or_dots_with_the_list_of_a_day() {
    let mut wide = run(app(WIDE));
    wide.state.calendar.set_mode(ScheduleMode::Month);
    settle(&mut wide);
    assert!(exists(&wide, "cal/item/review"));
    let mut rt = run(app(PHONE));
    rt.state.calendar.set_mode(ScheduleMode::Month);
    settle(&mut rt);
    click(&mut rt, &format!("cal/day/{}", date(2).day_number()));
    let list = named(&rt, "listitem");
    assert_eq!(list.len(), 4, "{list:?}");
    let [_, _, w, h] = place(&rt, &format!("cal/day/{}", date(2).day_number()));
    assert!(w >= 44.0 && h >= 44.0);
}

#[test]
fn chr018_too_many_appointments_are_cut_and_said() {
    let mut app = app(WIDE);
    let many = (0..6_000).map(|at| Appointment::new(format!("m{at}"), "Meeting", days(3, 3)));
    app.calendar
        .set_schedule(Schedule::new(many.collect()).unwrap());
    let rt = run(app);
    assert!(spoken(&rt).contains("There is more than can be shown here"));
}

#[test]
fn chr019_the_ends_of_the_calendar_stop_the_cursor() {
    for (year, key) in [(9999, Key::PageDown), (-9999, Key::PageUp)] {
        for mode in ScheduleMode::ALL {
            let mut app = app(WIDE);
            let month = if year > 0 { 12 } else { 1 };
            app.calendar.show(Date::new(year, month, 15).unwrap());
            app.calendar.set_mode(mode);
            let mut rt = run(app);
            focus(&mut rt, GRID);
            (0..6).for_each(|_| press(&mut rt, key.clone()));
            assert!(rt.state.calendar.date().is_some());
        }
    }
}

#[test]
fn chr015_the_present_is_a_line_on_its_day_and_today_is_marked() {
    let rt = run(app(WIDE));
    let [x, y, w, _] = place(&rt, "cal/now");
    let head = place(&rt, "cal/head/20515");
    assert!((x - head[0]).abs() < 8.0 && w <= head[2] + 8.0);
    let [ten, eleven] = [600, 660].map(|m| place(&rt, &format!("cal/slot/20515/{m}"))[1]);
    assert!(y > ten && y < eleven);
    assert!(spoken(&rt).contains("Tue 3 Mar 2026, Today"));
}

#[test]
fn chr023_a_press_on_the_name_of_a_day_opens_the_day() {
    let mut rt = run(app(WIDE));
    click(&mut rt, "cal/head/20516");
    let wanted = [ScheduleEvent::ModeChanged(ScheduleMode::Day)];
    assert_eq!(rt.state.calendar.mode(), ScheduleMode::Day);
    assert_eq!(rt.state.calendar.date(), Some(date(4)));
    let all = events(&mut rt);
    assert!(all.contains(&wanted[0]), "{all:?}");
}

#[test]
fn chr024_the_modes_change_by_key_and_by_button() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    let modes = ScheduleMode::ALL;
    let names = ["day", "work-week", "week", "month", "agenda", "year"];
    for (at, name) in names.into_iter().enumerate() {
        letter(&mut rt, "1");
        letter(&mut rt, &(at + 1).to_string());
        assert_eq!(rt.state.calendar.mode(), modes[at]);
        letter(&mut rt, "1");
        click(&mut rt, &format!("cal/toolbar/{name}"));
        assert_eq!(rt.state.calendar.mode(), modes[at]);
        events(&mut rt);
        focus(&mut rt, GRID);
    }
}

#[test]
fn rec022_the_agenda_begins_at_a_day_and_goes_on_by_four_weeks() {
    let mut rt = run(app(WIDE));
    rt.state.calendar.set_mode(ScheduleMode::Agenda);
    settle(&mut rt);
    let first = rt.state.calendar.shown().unwrap();
    assert_eq!(first[1].day_number() - first[0].day_number(), 28);
    click(&mut rt, "cal/toolbar/next");
    assert_eq!(rt.state.calendar.shown().unwrap()[0], first[1]);
    assert!(!named(&rt, "listboxoption").is_empty());
}

/// A picture of a change in progress and of a refused one.
fn changes(look: Look, name: &str) {
    let mut rt = run(app(look));
    click(&mut rt, "cal/item/lunch");
    hold(&mut rt, "cal/item/lunch", [0.0, 70.0]);
    picture(&mut rt, look.size, &format!("drag-{name}"));
    rt.pointer_up(0.0, 0.0);
    settle(&mut rt);
    let number = rt.state.calendar.proposals()[0].number;
    let _ = rt.state.calendar.reject(number, "Noor is away that day");
    letter(&mut rt, "e");
    settle(&mut rt);
    let _ = rt.state.calendar.is_changing();
    picture(&mut rt, look.size, &format!("keys-{name}"));
}

#[test]
fn pictures_of_changes_light() {
    changes(WIDE, "light");
}

#[test]
fn pictures_of_changes_phone() {
    changes(PHONE, "phone");
}

/// Pictures of every mode in `target/scheduling/`.
fn pictures(look: Look, name: &str) {
    let mut rt = run(app(look));
    for (mode, of) in [
        (ScheduleMode::Day, "day"),
        (ScheduleMode::Week, "week"),
        (ScheduleMode::Month, "month"),
        (ScheduleMode::Agenda, "agenda"),
        (ScheduleMode::Year, "year"),
    ] {
        rt.state.calendar.set_mode(mode);
        settle(&mut rt);
        picture(&mut rt, look.size, &format!("{of}-{name}"));
    }
}

#[test]
fn pictures_light() {
    pictures(WIDE, "light");
}

#[test]
fn pictures_dark() {
    pictures(WIDE.dark(), "dark");
}

#[test]
fn pictures_phone() {
    pictures(PHONE, "phone");
}

#[test]
fn pictures_phone_dark() {
    pictures(PHONE.dark(), "phone-dark");
}
