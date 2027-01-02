//! `resource-scheduler@v1`: bookings of rooms and people (J1 to J4).

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::schedule::{Appointment, Bookable, OccurrenceId, Schedule};
use rune_kit_extended::model::time::{Date, Instant, Zone};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Runtime, Tx, col};
use rune_kit_extended::view::schedule::{
    BookingEvent, BookingState, BookingView, BookingZoom, ScheduleProposal,
};

use crate::bench::{
    assert_fingers_fit, berlin, day, day_text, drag, is_seen, letter, look_without_color, middle,
    name, named, press_at, said, shows, shows_mark, texts, time_text, use_control, wall,
};
use crate::desk::{MONDAY, TUESDAY, WEDNESDAY, days, kit, office, timed, times};
use crate::planning_desk::has_numbers;
use crate::support::{press, settle, swipe, tap};

struct House {
    state: BookingState,
    events: Vec<BookingEvent>,
    editable: bool,
    locked: Vec<Id>,
    now: Option<Instant>,
    plain: bool,
}

fn house(bookings: Vec<Appointment>, resources: Vec<Bookable>) -> House {
    let schedule = Schedule::new(bookings).unwrap();
    let mut state = BookingState::new("house", schedule, resources, berlin());
    state.show(day(TUESDAY));
    House {
        state,
        events: Vec::new(),
        editable: true,
        locked: Vec::new(),
        now: None,
        plain: false,
    }
}

fn rooms() -> Vec<Bookable> {
    vec![
        Bookable::new("a", "%Aula").detail("200 seats"),
        Bookable::new("b", "%Bistro").detail("20 seats"),
        Bookable::new("c", "%Cellar"),
    ]
}

/// A booking in the aula from 10:00 to 12:00, one in the bistro from 14:00 to 15:00.
fn two() -> House {
    house(
        vec![
            timed("x", "#Talk", TUESDAY, 600, 720).resources(["a"]),
            timed("y", "#Lunch", TUESDAY, 840, 900).resources(["b"]),
        ],
        rooms(),
    )
}

fn view(house: &House, _: &mut Cx<House>) -> El {
    let hear = |h: &mut House, event: BookingEvent, _: &mut Tx| h.events.push(event);
    let mut view = BookingView::new("Rooms", |h: &House| &h.state, |h| &mut h.state)
        .editable(house.editable)
        .locked(house.locked.clone())
        .format_date(day_text)
        .format_time(time_text)
        .on_event(hear);
    if let Some(now) = house.now {
        view = view.now(now);
    }
    col()
        .w_full()
        .h_full()
        .child(view.build(house, &kit(house.plain)))
}

fn open(house: House) -> Runtime<House> {
    let mut rt = Runtime::new(house, view, (1500.0, 800.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn open_phone(mut house: House) -> Runtime<House> {
    house.plain = true;
    let mut rt = Runtime::new(house, view, (390.0, 800.0), Env::new(false, 1.0));
    rt.set_touch_controls(true);
    settle(&mut rt);
    rt
}

/// The name of a resource at the left of its row.
fn head(rt: &Runtime<House>, resource: &str) -> ElementInfo {
    let all = rt.elements().into_iter().filter(is_seen);
    let mut all = all.filter(|e| e.text.as_deref().is_some_and(|t| t.contains(resource)));
    all.next()
        .unwrap_or_else(|| panic!("no {resource} in {:#?}", texts(rt)))
}

/// The bookings with this title, one part for each row in which it stands, from top to bottom.
fn cards(rt: &Runtime<House>, title: &str) -> Vec<ElementInfo> {
    let mut all: Vec<_> = named(rt, &[title, "["])
        .into_iter()
        .filter(|e| e.rect[2] > 0.0)
        .collect();
    all.sort_by(|a, b| (b.rect[2] * b.rect[3]).total_cmp(&(a.rect[2] * a.rect[3])));
    let mut kept: Vec<ElementInfo> = Vec::new();
    for one in all {
        let (x, y) = middle(one.rect);
        let inside = |k: &ElementInfo| {
            let [left, top, w, h] = k.rect;
            x >= left && x <= left + w && y >= top && y <= top + h
        };
        if !kept.iter().any(inside) {
            kept.push(one);
        }
    }
    kept.sort_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
    kept
}

fn card(rt: &Runtime<House>, title: &str) -> ElementInfo {
    let mut all = cards(rt, title);
    assert!(!all.is_empty(), "no {title} in {:#?}", texts(rt));
    all.remove(0)
}

/// The slot of a resource that begins at this minute: it stands in the row of the name.
fn slot(rt: &Runtime<House>, resource: &str, minute: u16) -> ElementInfo {
    let y = middle(head(rt, resource).rect).1;
    let time = time_text(minute);
    let begins = |e: &ElementInfo| {
        let words = name(e);
        !words.contains('#')
            && words
                .find('[')
                .is_some_and(|at| words[at..].starts_with(&time))
    };
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| e.role != "text" && begins(e));
    let mut all = all.filter(|e| e.rect[1] <= y && y <= e.rect[1] + e.rect[3]);
    all.next()
        .unwrap_or_else(|| panic!("no slot {resource} {time} in {:#?}", texts(rt)))
}

fn proposals(rt: &Runtime<House>) -> Vec<ScheduleProposal> {
    let all = rt.state.events.iter();
    all.filter_map(|e| match e {
        BookingEvent::Proposed(p) => Some(p.clone()),
        _ => None,
    })
    .collect()
}

fn only(rt: &Runtime<House>) -> ScheduleProposal {
    let mut all = proposals(rt);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

fn choose(rt: &mut Runtime<House>, title: &str) {
    let place = middle(card(rt, title).visible);
    press_at(rt, place);
    rt.state.events.clear();
    rt.take_announcements();
}

fn stand_at(rt: &mut Runtime<House>, resource: &str, minute: u16) {
    let place = middle(slot(rt, resource, minute).rect);
    press_at(rt, place);
    rt.state.events.clear();
    rt.take_announcements();
}

/// From the middle of a booking by so many minutes, and into the row of a resource.
fn drag_to(rt: &mut Runtime<House>, title: &str, minutes: f32, resource: &str) {
    let hour = slot(rt, resource, 600).rect[0] - slot(rt, resource, 540).rect[0];
    let (x, y) = middle(card(rt, title).rect);
    let to = (x + minutes / 60.0 * hour, middle(head(rt, resource).rect).1);
    drag(rt, (x, y), to);
}

/// `RSC-001`: bookings that share time conflict, those that touch do not; whole days take the days
/// in the zone of the view: 23:30 UTC on Monday is half past midnight on Tuesday in Berlin.
#[test]
fn rsc001_bookings_conflict_if_they_share_time() {
    let schedule = Schedule::new(vec![
        timed("x", "#X", TUESDAY, 600, 660).resources(["a"]),
        Appointment::new("d", "#D", days(TUESDAY, WEDNESDAY)).resources(["b"]),
    ])
    .unwrap();
    let count = |resource: &str, when, zone: &Zone| {
        schedule
            .conflicts(&Id::new(resource), &when, None, zone)
            .len()
    };
    let here = berlin();
    assert_eq!(count("a", times(TUESDAY, 659, 700), &here), 1);
    assert_eq!(count("a", times(TUESDAY, 660, 700), &here), 0);
    assert_eq!(count("a", times(TUESDAY, 500, 600), &here), 0);
    assert_eq!(count("b", times(TUESDAY, 30, 40), &here), 1);
    assert_eq!(count("b", times(TUESDAY, 30, 40), &Zone::utc()), 0);
}

/// `RSC-010`, J1.1: the rows stand in the order of the host, with name and detail; a booking stands
/// at its time in each row that it needs.
#[test]
fn rsc010_rows_and_bookings() {
    let both = timed("x", "#Talk", TUESDAY, 600, 720).resources(["a", "c"]);
    let mut resources = rooms();
    resources.swap(0, 1);
    let rt = open(house(vec![both], resources));
    let tops = ["%Bistro", "%Aula", "%Cellar"].map(|r| head(&rt, r).rect[1]);
    assert!(tops.is_sorted_by(|a, b| a < b), "{tops:?}");
    assert!(shows(&rt, "200 seats") && shows(&rt, "20 seats"));
    let parts = cards(&rt, "#Talk");
    assert_eq!(parts.len(), 2);
    let (from, to) = (
        slot(&rt, "%Aula", 600).rect[0],
        slot(&rt, "%Aula", 720).rect[0],
    );
    for (part, resource) in parts.iter().zip(["%Aula", "%Cellar"]) {
        let [x, y, w, h] = part.rect;
        assert!(
            (x - from).abs() < 4.0 && (x + w - to).abs() < 4.0,
            "{:?}",
            part.rect
        );
        let row = middle(head(&rt, resource).rect).1;
        let row_part = slot(&rt, resource, 600).rect;
        assert!(
            y >= row_part[1] - 1.0 && y + h <= row_part[1] + row_part[3] + 1.0,
            "{row}"
        );
    }
}

fn many(count: usize) -> House {
    let all = (0..count).map(|n| Bookable::new(format!("r{n}"), format!("%Room {n}!")));
    house(vec![], all.collect())
}

/// `RSC-011`: after scrolling to the right the names are still there, after scrolling down the hours.
#[test]
fn rsc011_names_and_hours_stay_in_view() {
    let mut rt = open(many(100));
    let (x, y) = middle(slot(&rt, "%Room 3!", 600).visible);
    let hours = |rt: &Runtime<House>| {
        let all = rt.elements().into_iter().filter(is_seen);
        let all = all.filter(|e| e.text.as_deref().is_some_and(|t| t.contains('[')));
        all.map(|e| e.rect[1]).fold(f32::MAX, f32::min)
    };
    let (left, top) = (head(&rt, "%Room 3!").rect[0], hours(&rt));
    rt.wheel_xy(x, y, -200.0, 0.0);
    settle(&mut rt);
    assert!((head(&rt, "%Room 3!").rect[0] - left).abs() < 1.0);
    rt.wheel_xy(x, y, 0.0, -400.0);
    settle(&mut rt);
    assert!(!shows(&rt, "%Room 0!"), "it did not scroll");
    assert!((hours(&rt) - top).abs() < 1.0);
}

/// `RSC-012`, J1.3: 3,000 resources need no more parts than 300, and fewer than 4,000.
#[test]
fn rsc012_only_the_rows_in_view_are_built() {
    let few = open(many(300)).elements().len();
    let rt = open(many(3000));
    let all = rt.elements().len();
    assert!(all < 4000, "{all}");
    assert!(all <= few + 50, "{all} instead of {few}");
    assert!(shows(&rt, "%Room 0!"));
}

/// `RSC-013`, J1.2: overlapping bookings of one room stand below each other, are marked, counted and
/// name each other.
#[test]
fn rsc013_overlaps_are_marked_and_counted() {
    let of = |second: i64| {
        open(house(
            vec![
                timed("x", "#Talk", TUESDAY, 600, 720).resources(["a"]),
                timed("y", "#Lunch", TUESDAY, second, second + 60).resources(["a"]),
            ],
            rooms(),
        ))
    };
    let (rt, free) = (of(660), of(780));
    let (talk, lunch) = (card(&rt, "#Talk"), card(&rt, "#Lunch"));
    let apart = talk.rect[1] + talk.rect[3] <= lunch.rect[1] + 0.5
        || lunch.rect[1] + lunch.rect[3] <= talk.rect[1] + 0.5;
    assert!(apart, "{:?} {:?}", talk.rect, lunch.rect);
    assert!(name(&talk).contains("#Lunch") && name(&lunch).contains("#Talk"));
    assert!(!name(&card(&free, "#Talk")).contains("#Lunch"));
    assert_ne!(
        look_without_color(&rt, talk.rect),
        look_without_color(&free, card(&free, "#Talk").rect)
    );
    let counts = ["conflicts", "overlaps", "times_over", "count"];
    let says = |rt: &Runtime<House>| {
        let all = texts(rt).into_iter().filter(|t| !t.contains('#'));
        all.into_iter().any(|t| {
            counts.iter().any(|c| t.contains(&format!("~{c}~"))) && has_numbers(&t, &["2"])
        })
    };
    assert!(says(&rt), "{:#?}", texts(&rt));
    assert!(!says(&free), "nothing overlaps: {:#?}", texts(&free));
}

/// `RSC-014`: outside its hours a resource has another ground, and its slot says so.
#[test]
fn rsc014_closed_hours_are_another_ground_and_said() {
    let hours = office(540, 660);
    let mut resources = rooms();
    resources[0] = Bookable::new("a", "%Aula").hours(hours);
    let rt = open(house(vec![], resources));
    let (open_slot, closed) = (slot(&rt, "%Aula", 540), slot(&rt, "%Aula", 660));
    let says = |e: &ElementInfo| name(e).contains("~outside~") || name(e).contains("~not_now~");
    assert!(says(&closed) && !says(&open_slot), "{}", name(&closed));
    assert!(!says(&slot(&rt, "%Bistro", 660)));
    let ground = |x: f32, y: f32| {
        let all = rt.elements().into_iter().filter(is_seen);
        let all = all.filter(|e| {
            let [left, top, w, h] = e.rect;
            x > left && x < left + w && y > top && y < top + h
        });
        all.filter_map(|e| e.effective_fill).next_back()
    };
    let (a, b) = (middle(closed.rect), middle(open_slot.rect));
    assert_ne!(ground(a.0, a.1), ground(b.0, b.1));
}

/// `RSC-015`, J2.3: the keys go through slots, resources and bookings, and each place is said with
/// its resource.
#[test]
fn rsc015_the_keys_go_through_times_resources_and_bookings() {
    let mut rt = open(two());
    stand_at(&mut rt, "%Aula", 540);
    press(&mut rt, Key::Down);
    let moved = BookingEvent::CursorMoved {
        resource: Id::new("b"),
        date: day(TUESDAY),
        minute: 540,
    };
    assert_eq!(rt.state.events.last(), Some(&moved));
    assert_eq!(rt.state.state.resource(), Some(&Id::new("b")));
    assert!(said(&mut rt).contains("%Bistro"));
    press(&mut rt, Key::Right);
    let next = slot_after(&rt);
    assert!(next > 540);
    let words = said(&mut rt);
    assert!(
        words.contains("%Bistro") && words.contains(&time_text(next)),
        "{words:?}"
    );
    press(&mut rt, Key::Left);
    assert_eq!(slot_after(&rt), 540);
    letter(&mut rt, "n");
    assert!(said(&mut rt).contains('#'));
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.selected().is_some());
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    let opened = |e: &BookingEvent| matches!(e, BookingEvent::Activated(_));
    assert_eq!(rt.state.events.iter().filter(|e| opened(e)).count(), 1);
}

/// `RSC-015`: Home goes to the start of work, End to the last slot of the day, and N and P to the next
/// and the previous booking.
#[test]
fn rsc015_home_end_and_the_booking_before() {
    let resources = rooms().into_iter().map(|r| r.hours(office(540, 1020)));
    let mut rt = open(house(
        vec![
            timed("x", "#Talk", TUESDAY, 600, 720).resources(["a"]),
            timed("y", "#Late", TUESDAY, 840, 900).resources(["a"]),
        ],
        resources.collect(),
    ));
    stand_at(&mut rt, "%Aula", 720);
    press(&mut rt, Key::Right);
    let step = slot_after(&rt) - 720;
    press(&mut rt, Key::Home);
    assert_eq!(slot_after(&rt), 540);
    assert!(said(&mut rt).contains(&time_text(540)));
    press(&mut rt, Key::End);
    assert_eq!(slot_after(&rt), 24 * 60 - step);
    let words = said(&mut rt);
    assert!(
        words.contains("%Aula") && words.contains(&time_text(24 * 60 - step)),
        "{words:?}"
    );
    press(&mut rt, Key::Home);
    for (sign, title) in [("n", "#Talk"), ("n", "#Late"), ("p", "#Talk")] {
        rt.take_announcements();
        letter(&mut rt, sign);
        let words = said(&mut rt);
        assert!(words.contains(title), "{sign}: {words:?}");
    }
}

/// The minute of the last move of the cursor.
fn slot_after(rt: &Runtime<House>) -> u16 {
    let all = rt.state.events.iter().rev();
    let mut all = all.filter_map(|e| match e {
        BookingEvent::CursorMoved { minute, .. } => Some(*minute),
        _ => None,
    });
    all.next().unwrap()
}

fn requested(rt: &Runtime<House>) -> Vec<(Id, i64)> {
    let zone = berlin();
    let all = rt.state.events.iter();
    all.filter_map(|e| match e {
        BookingEvent::Requested { resource, when } => {
            Some((resource.clone(), when.absolute(&zone)[0]))
        }
        _ => None,
    })
    .collect()
}

/// `RSC-016`, J2.1: Enter on a free slot and a second press on it ask for a booking of this resource
/// at this time; without editing nothing is asked.
#[test]
fn rsc016_a_free_slot_asks_for_a_booking() {
    let mut rt = open(two());
    let at_nine = wall(&berlin(), TUESDAY, 540).millis();
    stand_at(&mut rt, "%Cellar", 540);
    press(&mut rt, Key::Enter);
    assert_eq!(requested(&rt), [(Id::new("c"), at_nine)]);
    rt.state.events.clear();
    let place = middle(slot(&rt, "%Cellar", 540).rect);
    press_at(&mut rt, place);
    assert_eq!(requested(&rt), [(Id::new("c"), at_nine)]);
    rt.state.editable = false;
    settle(&mut rt);
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    press_at(&mut rt, place);
    assert!(requested(&rt).is_empty());
}

/// `RSC-017`: without a resource the view says that nothing can be booked.
#[test]
fn rsc017_without_resources_the_view_says_so() {
    let empty = open(house(vec![], vec![]));
    assert!(
        shows_mark(&empty, &["no_resources"]),
        "{:#?}",
        texts(&empty)
    );
    assert!(!shows_mark(&open(two()), &["no_resources"]));
}

fn date_of(rt: &Runtime<House>) -> Date {
    rt.state.state.date().unwrap()
}

/// `RSC-018`, J4.2: day and week, pages and today, by buttons and by keys.
#[test]
fn rsc018_zoom_pages_and_today() {
    let now = Some(wall(&berlin(), "2026-04-20", 600));
    let mut rt = open(House { now, ..two() });
    assert_eq!(rt.state.state.zoom(), BookingZoom::Day);
    use_control(&mut rt, &["next"]);
    assert_eq!(date_of(&rt), day(WEDNESDAY));
    use_control(&mut rt, &["previous"]);
    assert_eq!(date_of(&rt), day(TUESDAY));
    use_control(&mut rt, &["week"]);
    assert_eq!(rt.state.state.zoom(), BookingZoom::Week);
    let changes = |rt: &Runtime<House>| {
        let all = rt.state.events.iter();
        all.filter(|e| **e == BookingEvent::ZoomChanged(BookingZoom::Week))
            .count()
    };
    assert_eq!(changes(&rt), 1);
    use_control(&mut rt, &["next"]);
    assert_eq!(date_of(&rt), day("2026-03-10"));
    use_control(&mut rt, &["now"]);
    assert_eq!(date_of(&rt), day("2026-04-20"));

    let mut rt = open(House { now, ..two() });
    stand_at(&mut rt, "%Cellar", 540);
    press(&mut rt, Key::PageDown);
    assert_eq!(date_of(&rt), day(WEDNESDAY));
    press(&mut rt, Key::PageUp);
    press(&mut rt, Key::PageUp);
    assert_eq!(date_of(&rt), day(MONDAY));
    letter(&mut rt, "2");
    assert_eq!(rt.state.state.zoom(), BookingZoom::Week);
    letter(&mut rt, "1");
    assert_eq!(rt.state.state.zoom(), BookingZoom::Day);
    letter(&mut rt, "t");
    assert_eq!(date_of(&rt), day("2026-04-20"));
}

/// `RSC-020`, J2.2: a drag by an hour into the row of the cellar gives one proposal with the old and
/// the new room; after the yes of the host the booking stands there.
#[test]
fn rsc020_a_drag_goes_to_another_time_and_resource() {
    let mut rt = open(two());
    drag_to(&mut rt, "#Talk", 60.0, "%Cellar");
    let proposal = only(&rt);
    let change = &proposal.change;
    assert_eq!(change.occurrence, OccurrenceId::single("x"));
    assert_eq!(
        (change.before, change.after),
        (times(TUESDAY, 600, 720), times(TUESDAY, 660, 780))
    );
    assert_eq!(
        (&change.from, &change.to),
        (&Some(Id::new("a")), &Some(Id::new("c")))
    );
    assert_eq!(
        rt.state.state.schedule().appointments()[0].resource_ids(),
        [Id::new("a")]
    );

    let next = rt.state.state.schedule().applied(change).unwrap();
    rt.state.state.set_schedule(next);
    assert_eq!(rt.state.state.accept(proposal.number), Applied::Accepted);
    settle(&mut rt);
    let y = middle(card(&rt, "#Talk").rect).1;
    let row = slot(&rt, "%Cellar", 660).rect;
    assert!(y > row[1] && y < row[1] + row[3]);
    assert_eq!(rt.state.state.accept(proposal.number), Applied::Stale);
}

/// `RSC-020`: the other resources of a booking stay when one is exchanged.
#[test]
fn rsc020_the_other_resources_stay() {
    let both = timed("x", "#Talk", TUESDAY, 600, 720).resources(["a", "ann"]);
    let mut resources = rooms();
    resources.push(Bookable::new("ann", "%Ann"));
    let mut rt = open(house(vec![both], resources));
    drag_to(&mut rt, "#Talk", 0.0, "%Cellar");
    let next = rt
        .state
        .state
        .schedule()
        .applied(&only(&rt).change)
        .unwrap();
    let mut ids: Vec<_> = next.appointments()[0].resource_ids().to_vec();
    ids.sort();
    assert_eq!(ids, [Id::new("ann"), Id::new("c")]);
}

/// `RSC-021`, J3.1: a drag onto another booking is refused, the reason names the room and the
/// booking, and nothing moved.
#[test]
fn rsc021_a_drag_onto_a_taken_time_is_refused() {
    let mut rt = open(two());
    let before = card(&rt, "#Talk").rect;
    // 10:00 to 12:00 and three and a half hours: 13:30 to 15:30, where lunch is from 14:00 on.
    drag_to(&mut rt, "#Talk", 210.0, "%Bistro");
    assert!(proposals(&rt).is_empty());
    let why = texts(&rt).into_iter().filter(|t| t.contains("~taken~"));
    assert!(
        why.into_iter()
            .any(|t| t.contains("%Bistro") && t.contains("#Lunch")),
        "{:#?}",
        texts(&rt)
    );
    assert_eq!(card(&rt, "#Talk").rect, before);
    assert!(!rt.state.state.is_changing());
}

/// `RSC-021`, J3.2: by keys the change goes on after the refusal, to a time that is free.
#[test]
fn rsc021_by_keys_the_user_goes_on_to_a_free_time() {
    let mut rt = open(two());
    choose(&mut rt, "#Talk");
    letter(&mut rt, "m");
    press(&mut rt, Key::Down);
    // 12 steps of a quarter of an hour: 13:00 to 15:00.
    for _ in 0..12 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    assert!(proposals(&rt).is_empty());
    assert!(shows_mark(&rt, &["taken"]), "{:#?}", texts(&rt));
    assert!(rt.state.state.is_changing());
    for _ in 0..8 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    let change = only(&rt).change;
    assert_eq!(change.after, times(TUESDAY, 900, 1020));
    assert_eq!(change.to, Some(Id::new("b")));
}

/// `RSC-022`, J3.3: a talk with a room and a person moves only where both are free, and not to the
/// row of a resource that it has already.
#[test]
fn rsc022_all_resources_of_a_booking_have_to_be_free() {
    let both = timed("x", "#Talk", TUESDAY, 600, 660).resources(["a", "b"]);
    let begin = || {
        let busy = timed("y", "#Busy", TUESDAY, 720, 780).resources(["b"]);
        let mut rt = open(house(vec![both.clone(), busy], rooms()));
        choose(&mut rt, "#Talk");
        letter(&mut rt, "m");
        rt
    };
    let mut rt = begin();
    for _ in 0..8 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    assert!(
        proposals(&rt).is_empty(),
        "the aula is free at 12:00, the bistro is not"
    );
    for _ in 0..4 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 780, 840));

    let mut rt = open(house(vec![both.clone()], rooms()));
    drag_to(&mut rt, "#Talk", 0.0, "%Bistro");
    for proposal in proposals(&rt) {
        assert_ne!(proposal.change.to, Some(Id::new("b")));
    }
}

/// `RSC-023`, J2.3: keys and buttons move a booking in time and to another resource, and change its
/// end.
#[test]
fn rsc023_keys_and_buttons_do_all_that_a_drag_does() {
    let begin = || {
        let mut rt = open(two());
        choose(&mut rt, "#Talk");
        rt
    };
    let mut rt = begin();
    letter(&mut rt, "e");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 600, 735));

    let mut rt = begin();
    use_control(&mut rt, &["move_it"]);
    use_control(&mut rt, &["later"]);
    use_control(&mut rt, &["row_after"]);
    use_control(&mut rt, &["apply"]);
    let change = only(&rt).change;
    assert_eq!(
        (change.after, change.to),
        (times(TUESDAY, 615, 735), Some(Id::new("b")))
    );

    let mut rt = begin();
    use_control(&mut rt, &["change_end"]);
    use_control(&mut rt, &["longer", "later"]);
    use_control(&mut rt, &["apply"]);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 600, 735));

    let mut rt = begin();
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    assert!(!rt.state.state.is_changing() && proposals(&rt).is_empty());
}

/// `[limits] step_minutes_week = 60`: in a week a step is an hour.
#[test]
fn rsc023_in_a_week_a_step_is_an_hour() {
    let mut house = two();
    house.state.set_zoom(BookingZoom::Week);
    assert!(house.state.go_to(&OccurrenceId::single("x")));
    let mut rt = open(house);
    choose(&mut rt, "#Talk");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 660, 780));
}

/// `RSC-024`, J4.1: a finger pans in both directions until a booking is chosen, then it moves it;
/// the buttons have 44 points.
#[test]
fn rsc024_a_finger_pans_until_a_booking_is_chosen() {
    let talk = timed("x", "#Talk", TUESDAY, 540, 660).resources(["r2"]);
    let mut state = many(40);
    state.state.set_schedule(Schedule::new(vec![talk]).unwrap());
    let mut rt = open_phone(state);
    assert_fingers_fit(&rt);
    let (x, y) = middle(card(&rt, "#Talk").visible);
    swipe(&mut rt, (x, y), (x - 60.0, y), 1.0);
    let after = middle(card(&rt, "#Talk").rect).0;
    assert!(after < x - 20.0, "{after} {x}: it pans sideways");
    swipe(&mut rt, (x, y), (x + 60.0, y), 3.0);
    let (x, y) = middle(card(&rt, "#Talk").visible);
    swipe(&mut rt, (x, y), (x, y - 40.0), 5.0);
    assert!(middle(card(&rt, "#Talk").rect).1 < y - 10.0, "it pans down");
    assert!(proposals(&rt).is_empty());

    let place = card(&rt, "#Talk").visible;
    tap(&mut rt, place, 7.0);
    assert_eq!(rt.state.state.selected(), Some(&OccurrenceId::single("x")));
    let (x, y) = middle(card(&rt, "#Talk").visible);
    swipe(&mut rt, (x, y), (x + 50.0, y), 9.0);
    assert_eq!(proposals(&rt).len(), 1);
    assert_fingers_fit(&rt);
}

/// `RSC-025`: without editing and for a locked booking nothing changes, by drag or by key.
#[test]
fn rsc025_nothing_changes_without_editing_or_when_locked() {
    for locked in [true, false] {
        let mut house = two();
        if locked {
            house.locked = vec![Id::new("x")];
        } else {
            house.editable = false;
        }
        let mut rt = open(house);
        drag_to(&mut rt, "#Talk", 60.0, "%Cellar");
        choose(&mut rt, "#Talk");
        for key in ["m", "e"] {
            letter(&mut rt, key);
            press(&mut rt, Key::Right);
            press(&mut rt, Key::Enter);
        }
        assert!(proposals(&rt).is_empty(), "locked: {locked}");
        assert!(
            !locked || shows_mark(&rt, &["is_locked", "locked"]),
            "{:#?}",
            texts(&rt)
        );
    }
}

/// `CHR-030`, `CHR-037` as they hold here: a refusal shows its reason; a schedule without the held
/// booking ends the change.
#[test]
fn rsc020_answers_and_new_schedules_as_in_the_calendar() {
    let mut rt = open(two());
    drag_to(&mut rt, "#Talk", 60.0, "%Cellar");
    let number = only(&rt).number;
    assert_eq!(
        rt.state.state.reject(number, "The cellar is wet"),
        Applied::Accepted
    );
    settle(&mut rt);
    assert!(shows(&rt, "The cellar is wet"));
    assert!(rt.state.state.proposals().is_empty());

    let mut rt = open(two());
    choose(&mut rt, "#Talk");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    let lunch = rt.state.state.schedule().appointments()[1].clone();
    rt.state
        .state
        .set_schedule(Schedule::new(vec![lunch]).unwrap());
    settle(&mut rt);
    assert!(!rt.state.state.is_changing());
    assert!(shows_mark(&rt, &["changed"]), "{:#?}", texts(&rt));
}
