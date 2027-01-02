//! The bookings of people, rooms and machines (`resource-scheduler@v1`).

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::schedule::{Appointment, Bookable, OccurrenceId, Schedule};
use rune_kit_extended::rune::render::cpu_boot::attach_text;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, TouchPhase, col};
use rune_kit_extended::view::schedule::{
    BookingEvent, BookingState, BookingView, BookingZoom, ScheduleProposal,
};

use super::support::*;

/// The host: the state of the view, what it locks and what it heard.
pub struct App {
    pub plan: BookingState,
    pub events: Vec<BookingEvent>,
    pub locked: Vec<Id>,
    pub editable: bool,
    pub look: Look,
}

fn page(app: &App, _: &mut Cx<App>) -> El {
    let kit = app.look.kit();
    let view = BookingView::new("Rooms and people", |a: &App| &a.plan, |a| &mut a.plan)
        .editable(app.editable)
        .locked(app.locked.clone())
        .now(at((2, 10, 40)))
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    col()
        .size(app.look.size.0, app.look.size.1)
        .fill(kit.c.page)
        .padding(12.0)
        .child(view)
}

fn app(look: Look) -> App {
    App {
        plan: BookingState::new("plan", schedule(), bookables(), berlin()),
        events: Vec::new(),
        locked: Vec::new(),
        editable: true,
        look,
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

const GRID: &str = "plan/grid";
const REVIEW: &str = "plan/item/elbe/review";

fn events(rt: &mut Runtime<App>) -> Vec<BookingEvent> {
    std::mem::take(&mut rt.state.events)
}

fn proposals(rt: &mut Runtime<App>) -> Vec<ScheduleProposal> {
    let all = events(rt).into_iter().filter_map(|e| match e {
        BookingEvent::Proposed(proposal) => Some(proposal),
        _ => None,
    });
    all.collect()
}

/// The width of an hour and the height of a row.
fn steps(rt: &Runtime<App>) -> [f32; 2] {
    let day = date(2).day_number();
    let slot = |row: &str, minute: i32| place(rt, &format!("plan/slot/{row}/{day}/{minute}"));
    let [x, y, ..] = slot("elbe", 600);
    [slot("elbe", 660)[0] - x, slot("alster", 600)[1] - y]
}

#[test]
fn rsc010_each_resource_has_a_row_with_its_bookings_at_their_time() {
    let rt = run(app(WIDE));
    let [hour, _] = steps(&rt);
    let [x, y, w, _] = place(&rt, REVIEW);
    let ten = place(&rt, &format!("plan/slot/elbe/{}/600", date(2).day_number()));
    assert!((x - ten[0]).abs() < 3.0 && (w - 1.5 * hour).abs() < 4.0);
    // It takes the room and the person: it stands in both rows.
    let other = place(&rt, "plan/item/mira/review");
    assert!(other[1] > y && (other[0] - x).abs() < 1.0);
    let said = spoken(&rt);
    assert!(said.contains("Room Elbe") && said.contains("12 seats"));
}

#[test]
fn rsc011_the_names_and_hours_stay_while_the_plan_scrolls() {
    let mut rt = run(app(PHONE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::End);
    let slot = place(
        &rt,
        &format!("plan/slot/elbe/{}/1380", date(2).day_number()),
    );
    // Behind the name of the row, not below it.
    let [name, _, wide, _] = place(&rt, "plan/name/elbe");
    assert!(name >= 0.0 && slot[0] >= name + wide - 1.0 && slot[0] + slot[2] <= 391.0);
}

#[test]
fn rsc012_only_the_rows_in_view_are_built() {
    let mut app = app(WIDE);
    let many = (0..3_000).map(|at| Bookable::new(format!("r{at}"), format!("Room {at}")));
    app.plan.set_bookables(many.collect());
    let mut rt = run(app);
    assert!(exists(&rt, "plan/row/r3"));
    assert!(!exists(&rt, "plan/row/r200"));
    assert!(rt.elements().len() < 4_000, "{}", rt.elements().len());
    focus(&mut rt, GRID);
    (0..40).for_each(|_| press(&mut rt, Key::Down));
    let [_, y, _, h] = place(&rt, "plan/row/r40");
    assert!(y > 0.0 && y + h <= WIDE.size.1);
}

#[test]
fn rsc013_overlapping_bookings_of_a_resource_are_marked() {
    let mut app = app(WIDE);
    let mut all = appointments();
    all.push(
        Appointment::new("talk", "Interview", times((2, 11, 0), (2, 12, 0))).resources(["elbe"]),
    );
    app.plan.set_schedule(Schedule::new(all).unwrap());
    let rt = run(app);
    let said = spoken(&rt);
    let overlap = "Design review, Mon 2 Mar 2026, 10:00 to 11:30";
    let at = said.find(overlap).unwrap();
    assert!(
        said[at..at + 160].contains("taken by Interview"),
        "{}",
        &said[at..at + 160]
    );
    let [a, b] = [REVIEW, "plan/item/elbe/talk"].map(|key| place(&rt, key));
    assert!(b[1] >= a[1] + a[3] || a[1] >= b[1] + b[3], "{a:?} {b:?}");
}

#[test]
fn rsc014_closed_hours_are_said() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::Left);
    assert!(said(&mut rt).contains("Room Elbe, Mon 2 Mar 2026, 07:30, outside working hours"));
}

#[test]
fn rsc015_the_keys_go_through_resources_times_and_bookings() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    let moved = |resource: &str, minute| BookingEvent::CursorMoved {
        resource: id(resource),
        date: date(2),
        minute,
    };
    assert_eq!(
        events(&mut rt),
        [moved("alster", 480), moved("alster", 510)]
    );
    letter(&mut rt, "n");
    let review = OccurrenceId::single("review");
    assert_eq!(
        events(&mut rt),
        [BookingEvent::Selected(Some(review.clone()))]
    );
    assert_eq!(rt.state.plan.resource(), Some(&id("mira")));
    assert!(said(&mut rt).contains("Mira Vale, Design review"));
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), [BookingEvent::Activated(review)]);
    letter(&mut rt, "2");
    assert_eq!(
        events(&mut rt),
        [BookingEvent::ZoomChanged(BookingZoom::Week)]
    );
    press(&mut rt, Key::PageDown);
    assert_eq!(rt.state.plan.date(), Some(date(9)));
}

#[test]
fn rsc016_enter_on_a_free_slot_asks_for_a_booking() {
    let mut rt = run(app(WIDE));
    focus(&mut rt, GRID);
    press(&mut rt, Key::Enter);
    let expected = BookingEvent::Requested {
        resource: id("elbe"),
        when: times((2, 8, 0), (2, 8, 30)),
    };
    assert_eq!(events(&mut rt), [expected]);
}

#[test]
fn rsc016_a_slot_in_the_change_of_the_clocks_is_as_long_as_the_others() {
    let mut rt = run(app(WIDE));
    rt.state.plan.show(date(29));
    settle(&mut rt);
    focus(&mut rt, GRID);
    for _ in 0..11 {
        press(&mut rt, Key::Left);
    }
    events(&mut rt);
    press(&mut rt, Key::Enter);
    // From 8:00 back to 2:30, which the clocks leave out.
    let expected = BookingEvent::Requested {
        resource: id("elbe"),
        when: times((29, 3, 30), (29, 4, 0)),
    };
    assert_eq!(events(&mut rt), [expected]);
}

#[test]
fn rsc020_a_drag_moves_a_booking_to_another_time_and_resource() {
    let mut rt = run(app(WIDE));
    let [hour, row] = steps(&rt);
    drag(&mut rt, REVIEW, [hour * 2.05, row]);
    let [proposal] = proposals(&mut rt).try_into().unwrap();
    assert_eq!(proposal.change.after, times((2, 12, 0), (2, 13, 30)));
    assert_eq!(proposal.change.from, Some(id("elbe")));
    assert_eq!(proposal.change.to, Some(id("alster")));
    let after = rt.state.plan.schedule().applied(&proposal.change).unwrap();
    let review = after.occurrence(&OccurrenceId::single("review")).unwrap();
    assert_eq!(after.resources_of(&review), [id("alster"), id("mira")]);
    rt.state.plan.set_schedule(after);
    assert_eq!(rt.state.plan.accept(proposal.number), Applied::Accepted);
    settle(&mut rt);
    assert!(exists(&rt, "plan/item/alster/review") && !exists(&rt, REVIEW));
}

#[test]
fn rsc021_a_time_that_is_taken_is_refused_and_nothing_is_proposed() {
    let mut app = app(WIDE);
    let mut all = appointments();
    all.push(
        Appointment::new("talk", "Interview", times((2, 13, 0), (2, 14, 0))).resources(["elbe"]),
    );
    app.plan.set_schedule(Schedule::new(all).unwrap());
    let mut rt = run(app);
    let [hour, _] = steps(&rt);
    drag(&mut rt, REVIEW, [hour * 2.0, 0.0]);
    assert_eq!(proposals(&mut rt), []);
    let said = spoken(&rt);
    assert!(
        said.contains("Room Elbe") && said.contains("Interview"),
        "{said}"
    );
    assert!(exists(&rt, "plan/notice"));
    // By keys the booking stays in the hand, so that the user can go on to a free time.
    letter(&mut rt, "m");
    (0..8).for_each(|_| press(&mut rt, Key::Right));
    press(&mut rt, Key::Enter);
    assert_eq!(proposals(&mut rt), []);
    assert!(rt.state.plan.is_changing());
    // Right behind it is free.
    (0..8).for_each(|_| press(&mut rt, Key::Right));
    press(&mut rt, Key::Enter);
    let [proposal] = proposals(&mut rt).try_into().unwrap();
    assert_eq!(proposal.change.after, times((2, 14, 0), (2, 15, 30)));
    assert_eq!(proposal.conflicts, []);
}

#[test]
fn rsc022_a_booking_of_several_needs_all_of_them_free() {
    let mut app = app(WIDE);
    let mut all = appointments();
    all.push(
        Appointment::new("dentist", "Away", times((2, 14, 0), (2, 15, 0))).resources(["mira"]),
    );
    app.plan.set_schedule(Schedule::new(all).unwrap());
    let mut rt = run(app);
    let [hour, _] = steps(&rt);
    drag(&mut rt, REVIEW, [hour * 4.0, 0.0]);
    assert_eq!(proposals(&mut rt), []);
    assert!(spoken(&rt).contains("Mira Vale"));
    // The row of someone who has it already takes it no second time.
    let [_, row] = steps(&rt);
    drag(&mut rt, REVIEW, [0.0, 2.0 * row]);
    assert_eq!(proposals(&mut rt), []);
}

#[test]
fn rsc023_the_keys_and_buttons_move_a_booking() {
    let mut rt = run(app(WIDE));
    click(&mut rt, REVIEW);
    for act in ["move", "down", "right", "right", "left", "apply"] {
        click(&mut rt, &format!("plan/edit/{act}"));
    }
    let [proposal] = proposals(&mut rt).try_into().unwrap();
    assert_eq!(proposal.change.after, times((2, 10, 15), (2, 11, 45)));
    assert_eq!(proposal.change.to, Some(id("alster")));
    let _ = rt.state.plan.reject(proposal.number, "too small");
    letter(&mut rt, "e");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let [proposal] = proposals(&mut rt).try_into().unwrap();
    assert_eq!(proposal.change.after, times((2, 10, 0), (2, 11, 45)));
}

/// A finger that lands on an element, moves it so far to the side, rests and is lifted.
fn pan(rt: &mut Runtime<App>, key: &str, by: f32) {
    let [x, y] = middle(rt, key);
    let moved = (1..=10_u8).map(|step| (TouchPhase::Moved, f32::from(step) / 10.0));
    let all = std::iter::once((TouchPhase::Started, 0.0))
        .chain(moved)
        .chain([(TouchPhase::Moved, 1.0), (TouchPhase::Ended, 1.0)]);
    for ((phase, part), time) in all.zip([
        0.0, 0.02, 0.04, 0.06, 0.08, 0.1, 0.12, 0.14, 0.16, 0.18, 0.2, 0.6, 0.8,
    ]) {
        rt.touch(1, phase, x + by * part, y, time);
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

#[test]
fn rsc024_a_finger_pans_until_a_booking_is_chosen_and_has_room() {
    let mut rt = run(app(PHONE));
    // The view goes along with the finger and no further, also from the edge of the view.
    for by in [18.0, -40.0] {
        let before = place(&rt, REVIEW)[0];
        pan(&mut rt, REVIEW, by);
        assert_eq!(proposals(&mut rt), []);
        let moved = (place(&rt, REVIEW)[0] - before) / by;
        assert!((0.4..=1.05).contains(&moved), "{moved} of {by}");
    }
    click(&mut rt, REVIEW);
    for act in ["move", "end"] {
        let [x, _, w, h] = place(&rt, &format!("plan/edit/{act}"));
        assert!(w >= 44.0 && h >= 44.0 && x >= 0.0 && x + w <= 390.0);
    }
    drag(&mut rt, REVIEW, [64.0, 0.0]);
    assert_eq!(proposals(&mut rt).len(), 1);
}

#[test]
fn rsc025_a_locked_booking_and_a_view_without_changes_stay() {
    let mut app = app(WIDE);
    app.locked = vec![id("review")];
    let mut rt = run(app);
    drag(&mut rt, REVIEW, [90.0, 0.0]);
    assert!(spoken(&rt).contains("Design review is locked"));
    rt.state.locked.clear();
    rt.state.editable = false;
    settle(&mut rt);
    drag(&mut rt, REVIEW, [90.0, 0.0]);
    assert_eq!(proposals(&mut rt), []);
    assert!(!exists(&rt, "plan/edit/move"));
}

#[test]
fn rsc018_the_buttons_page_and_change_the_zoom() {
    let mut rt = run(app(PHONE));
    click(&mut rt, "plan/toolbar/next");
    assert_eq!(rt.state.plan.date(), Some(date(3)));
    click(&mut rt, "plan/toolbar/today");
    assert_eq!(rt.state.plan.date(), Some(date(2)));
    click(&mut rt, "plan/toolbar/week");
    assert_eq!(rt.state.plan.zoom(), BookingZoom::Week);
    let shown = rt.state.plan.shown().unwrap();
    assert_eq!(shown, [date(2), date(9)]);
}

#[test]
fn rsc017_nothing_to_book_is_said() {
    let mut app = app(WIDE);
    app.plan.set_bookables(Vec::new());
    assert!(exists(&run(app), "plan/empty"));
}

fn refused(look: Look, name: &str) {
    let mut app = app(look);
    let mut all = appointments();
    all.push(
        Appointment::new("talk", "Interview", times((2, 11, 0), (2, 12, 0))).resources(["elbe"]),
    );
    app.plan.set_schedule(Schedule::new(all).unwrap());
    let mut rt = run(app);
    click(&mut rt, "plan/item/elbe/talk");
    letter(&mut rt, "m");
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Enter);
    picture(&mut rt, look.size, &format!("bookings-refused-{name}"));
}

#[test]
fn pictures_of_a_refusal() {
    refused(WIDE, "light");
    refused(PHONE, "phone");
}

fn pictures(look: Look, name: &str) {
    let mut rt = run(app(look));
    for (zoom, of) in [(BookingZoom::Day, "day"), (BookingZoom::Week, "week")] {
        rt.state.plan.set_zoom(zoom);
        settle(&mut rt);
        picture(&mut rt, look.size, &format!("bookings-{of}-{name}"));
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
