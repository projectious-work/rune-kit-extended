//! `touch-input@v1` (`TCH`).

use rune_kit_extended::model::chart::Mark;
use rune_kit_extended::model::plan::{Assignment, CapacityRules, Plan, PlanChange, Resource, Task};
use rune_kit_extended::model::plot::Window;
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{
    Cx, El, Env, GesturePhase, Haptic, Key, MagnifyEvent, Runtime, TouchPhase, WheelEvent, col,
};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::charts::ChartEvent;
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::planning::{
    CapacityState, CapacityView, GanttEvent, GanttState, GanttView, NetworkState, NetworkView,
    ResourceState, ResourceView, RoadmapState, RoadmapView, Zoom,
};

use crate::desk::{
    Desk, all, chart, chart_mut, has_current, id, in_window, key, near, numbered, reach, series,
    small, tooltip, x_at, y_at,
};
use crate::support::{has, press, rect, settle, swipe, tap};

const WIDE: f32 = 390.0;

// --- A chart on a phone ---

/// 101 values, of which the chart shows those from 40 to 60, with touch controls.
fn phone(page: bool) -> Runtime<Desk> {
    let values: Vec<_> = (0_u8..=100).map(|x| f64::from(x) + 100.0).collect();
    let mut desk = Desk::spec(numbered().series(series("load", Mark::Line, all(&values))))
        .sized(WIDE, 400.0)
        .touched();
    desk.page = page;
    let mut rt = desk.open();
    chart_mut(&mut rt.state)
        .plot_mut()
        .set_x_window(Window::new(40.0, 60.0).unwrap());
    settle(&mut rt);
    rt.state.core.clear();
    let _ = rt.take_haptics();
    rt
}

fn seen(rt: &Runtime<Desk>) -> (f64, f64) {
    let x = chart(&rt.state).plot().viewport().x;
    (x.start(), x.end())
}

/// The place in the window of a value of x, in the middle of the height.
fn spot(rt: &Runtime<Desk>, x: f64) -> (f32, f32) {
    let plot = chart(&rt.state).plot();
    in_window(rt, [small(x_at(plot, x)), plot.scene().size().1 / 2.0])
}

/// What of the x axis stands at this place of the window.
fn value_at(rt: &Runtime<Desk>, place: f32) -> f64 {
    let (left, right) = (f64::from(spot(rt, 45.0).0), f64::from(spot(rt, 55.0).0));
    45.0 + (f64::from(place) - left) / (right - left) * 10.0
}

/// A gesture of two fingers on a trackpad: each number is how much they spread in one step.
fn spread<S: 'static>(rt: &mut Runtime<S>, (x, y): (f32, f32), steps: &[f32]) {
    rt.magnify_event(MagnifyEvent::new(0.0).at(x, y).phase(GesturePhase::Began));
    rt.frame(1.0 / 60.0);
    for by in steps {
        rt.magnify_event(MagnifyEvent::new(*by).at(x, y).phase(GesturePhase::Moved));
        rt.frame(1.0 / 60.0);
    }
    rt.magnify_event(MagnifyEvent::new(0.0).at(x, y).phase(GesturePhase::Ended));
    settle(rt);
}

/// Two fingers on the screen go from one pair of places to another.
fn two_fingers<S: 'static>(rt: &mut Runtime<S>, from: [(f32, f32); 2], to: [(f32, f32); 2]) {
    let all = |rt: &mut Runtime<S>, phase: TouchPhase, part: f32, time: f64| {
        for ((finger, a), b) in (1..).zip(from).zip(to) {
            rt.touch(
                finger,
                phase,
                a.0 + (b.0 - a.0) * part,
                a.1 + (b.1 - a.1) * part,
                time,
            );
        }
        rt.frame(1.0 / 60.0);
    };
    all(rt, TouchPhase::Started, 0.0, 10.0);
    for step in 1..=20_u8 {
        all(
            rt,
            TouchPhase::Moved,
            f32::from(step) / 20.0,
            10.0 + f64::from(step) / 60.0,
        );
    }
    all(rt, TouchPhase::Ended, 1.0, 10.4);
    settle(rt);
}

/// `TCH-001`, J1: two fingers on a trackpad zoom by their factor around the place below them.
#[test]
fn tch001_a_trackpad_zooms_by_the_same_factor() {
    let mut rt = phone(false);
    let at = spot(&rt, 55.0);
    spread(&mut rt, at, &[0.25, 0.25]);
    // 20 / 1.25 / 1.25 = 12.8.
    near(seen(&rt).1 - seen(&rt).0, 12.8, 0.1);
    near(value_at(&rt, at.0), 55.0, 0.15);
    let events = rt
        .state
        .core
        .iter()
        .filter(|(_, e)| matches!(e, ChartEvent::ViewportChanged(_)))
        .count();
    assert!(
        events >= 1 && events == rt.state.core.len(),
        "{:?}",
        rt.state.core
    );
    // Together again by the same factor: 1.5625 * 0.8 * 0.8 = 1.
    spread(&mut rt, at, &[-0.2, -0.2]);
    near(seen(&rt).1 - seen(&rt).0, 20.0, 0.2);
}

/// `TCH-001`, J1: two fingers on the screen zoom around the place between them.
#[test]
fn tch001_two_fingers_zoom_around_their_middle() {
    let mut rt = phone(false);
    let (x, y) = spot(&rt, 50.0);
    two_fingers(
        &mut rt,
        [(x - 40.0, y), (x + 40.0, y)],
        [(x - 80.0, y), (x + 80.0, y)],
    );
    let width = seen(&rt).1 - seen(&rt).0;
    // Twice as far apart is half of 20; the first points of the way can be lost until it is clear.
    assert!((9.5..12.5).contains(&width), "{width}");
    near(value_at(&rt, x), 50.0, 0.4);
}

/// `TCH-002`, J1: two fingers move a chart sideways without the focus.
#[test]
fn tch002_two_fingers_move_a_chart() {
    let mut rt = phone(false);
    let (x, y) = spot(&rt, 50.0);
    let unit = spot(&rt, 51.0).0 - x;
    assert!(!rt.elements().iter().any(|e| e.focused));
    two_fingers(
        &mut rt,
        [(x + 30.0, y - 30.0), (x + 30.0, y + 30.0)],
        [(x - 60.0, y - 30.0), (x - 60.0, y + 30.0)],
    );
    let moved = seen(&rt).0 - 40.0;
    near(moved, f64::from(90.0 / unit), 1.5);
    near(seen(&rt).1 - seen(&rt).0, 20.0, 0.5);

    let mut rt = phone(false);
    for phase in [
        GesturePhase::Began,
        GesturePhase::Moved,
        GesturePhase::Ended,
    ] {
        let by = if phase == GesturePhase::Moved {
            60.0
        } else {
            0.0
        };
        rt.wheel_event(WheelEvent::new(by, 0.0).at(x, y).phase(phase).touch(true));
        rt.frame(1.0 / 60.0);
    }
    settle(&mut rt);
    assert!(
        (seen(&rt).0 - 40.0).abs() > 1.0,
        "a trackpad does not move the chart: {:?}",
        seen(&rt)
    );
}

/// Puts a finger on a place and waits longer than a long press takes.
fn hold(rt: &mut Runtime<Desk>, (x, y): (f32, f32)) {
    rt.touch(1, TouchPhase::Started, x, y, 20.0);
    for _ in 0..42 {
        rt.frame(1.0 / 60.0);
    }
}

/// How far down the page is scrolled.
fn page_offset(rt: &Runtime<Desk>) -> f64 {
    rt.scroll_offset_f64("page").map_or(0.0, |(_, y)| y.abs())
}

fn shows(rt: &Runtime<Desk>) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some("c/tooltip"))
}

/// `TCH-010`, `TCH-011`, J1: a resting finger shows the values, which follow it and stay.
#[test]
fn tch010_a_resting_finger_shows_values() {
    let mut rt = phone(true);
    let (first, second) = (spot(&rt, 45.0), spot(&rt, 55.0));
    hold(&mut rt, first);
    assert!(
        shows(&rt) && tooltip(&rt).contains("145"),
        "no values at the finger"
    );
    assert!(
        rt.take_haptics()
            .iter()
            .any(|h| matches!(h, Haptic::Impact(_) | Haptic::Selection)),
        "no tick"
    );
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        let at = (first.0 + (second.0 - first.0) * part, first.1 + 60.0 * part);
        rt.touch(
            1,
            TouchPhase::Moved,
            at.0,
            at.1,
            20.7 + f64::from(step) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    assert!(
        tooltip(&rt).contains("155"),
        "the values do not follow the finger: {}",
        tooltip(&rt)
    );
    assert!(
        page_offset(&rt).abs() < 0.01 && seen(&rt) == (40.0, 60.0),
        "something scrolls"
    );
    rt.touch(1, TouchPhase::Ended, second.0, second.1 + 60.0, 21.0);
    settle(&mut rt);
    assert!(
        shows(&rt) && tooltip(&rt).contains("155"),
        "the values do not stay"
    );
    assert!(chart(&rt.state).plot().selection().is_none());
    assert!(rt.state.core.is_empty(), "{:?}", rt.state.core);
}

/// `TCH-010`: a short touch is no hold.
#[test]
fn tch010_a_short_touch_has_no_tick() {
    let mut rt = phone(true);
    let (x, y) = spot(&rt, 45.0);
    rt.touch(1, TouchPhase::Started, x, y, 20.0);
    for _ in 0..15 {
        rt.frame(1.0 / 60.0);
    }
    assert!(!shows(&rt) && rt.take_haptics().is_empty());
    rt.touch(1, TouchPhase::Cancelled, x, y, 20.3);
    settle(&mut rt);
}

/// `TCH-020`, J1: up and down scrolls the page, sideways moves the chart.
#[test]
fn tch020_one_finger_scrolls_the_page_or_moves_the_chart() {
    let mut rt = phone(true);
    let (x, y) = spot(&rt, 50.0);
    swipe(&mut rt, (x, y + 60.0), (x + 4.0, y - 60.0), 30.0);
    assert!(page_offset(&rt) > 60.0, "the page does not scroll");
    assert_eq!(seen(&rt), (40.0, 60.0));

    let mut rt = phone(true);
    swipe(&mut rt, (x + 60.0, y), (x - 60.0, y + 4.0), 30.0);
    assert!(
        seen(&rt).0 > 43.0,
        "the chart does not move: {:?}",
        seen(&rt)
    );
    assert!(page_offset(&rt).abs() < 0.01, "the page scrolls");
}

// --- A plan on a phone ---

/// One of the views of a plan, with what it reported.
struct Phone {
    shown: Shown,
    events: Vec<String>,
}

enum Shown {
    Gantt(Box<GanttState>),
    Network(Box<NetworkState>),
    Roadmap(Box<RoadmapState>),
    Resources(Box<ResourceState>),
    Capacity(Box<CapacityState>),
}

macro_rules! plans {
    ($($get:ident $get_mut:ident $kind:ident $state:ty;)*) => {$(
        fn $get(s: &Phone) -> &$state {
            let Shown::$kind(state) = &s.shown else { panic!("another view") };
            state
        }
        fn $get_mut(s: &mut Phone) -> &mut $state {
            let Shown::$kind(state) = &mut s.shown else { panic!("another view") };
            state
        }
    )*};
}

plans! {
    gantt gantt_mut Gantt GanttState;
    network network_mut Network NetworkState;
    roadmap roadmap_mut Roadmap RoadmapState;
    resources resources_mut Resources ResourceState;
    capacity capacity_mut Capacity CapacityState;
}

fn plan_view(s: &Phone, _: &mut Cx<Phone>) -> El {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let view = match &s.shown {
        Shown::Gantt(_) => GanttView::new("Plan", gantt, gantt_mut)
            .editable(true)
            .on_event(|s: &mut Phone, e, _| s.events.push(format!("{e:?}")))
            .build(s, &kit),
        Shown::Network(_) => NetworkView::new("Plan", network, network_mut)
            .on_event(|s: &mut Phone, e, _| s.events.push(format!("{e:?}")))
            .build(s, &kit),
        Shown::Roadmap(_) => RoadmapView::new("Plan", roadmap, roadmap_mut)
            .on_event(|s: &mut Phone, e, _| s.events.push(format!("{e:?}")))
            .build(s, &kit),
        Shown::Resources(_) => ResourceView::new("Plan", resources, resources_mut)
            .on_event(|s: &mut Phone, e, _| s.events.push(format!("{e:?}")))
            .build(s, &kit),
        Shown::Capacity(_) => CapacityView::new("Plan", capacity, capacity_mut)
            .on_event(|s: &mut Phone, e, _| s.events.push(format!("{e:?}")))
            .build(s, &kit),
    };
    root(col().key("frame").w(WIDE).h(600.0).child(view), Vec::new())
}

fn day(number: i64) -> Date {
    // 1 June 2026 and the days after it.
    Date::from_day_number(Date::new(2026, 6, 1).unwrap().day_number() + number).unwrap()
}

/// Forty tasks of five days, each three days after the one before, in four groups, for ten people.
fn plan() -> Plan {
    let groups = (0_i64..4).map(|g| Task::group(id(&format!("g{g}")), format!("Group {g}")));
    let task = |at: i64| {
        let start = day(at * 3);
        Task::days(
            id(&format!("t{at}")),
            format!("Task {at}"),
            start,
            day(at * 3 + 5),
        )
        .parent(id(&format!("g{}", at / 10)))
    };
    let people = (0_u8..30)
        .map(|p| Resource::new(id(&format!("p{p}")), format!("Person {p}"), 480))
        .collect();
    let work = (0_i64..40)
        .map(|at| {
            Assignment::work(
                id(&format!("a{at}")),
                id(&format!("t{at}")),
                id(&format!("p{}", at % 30)),
                2400,
            )
        })
        .collect();
    let tasks = groups.chain((0..40).map(task)).collect();
    Plan::new(tasks, Vec::new())
        .unwrap()
        .with_resources(people, work)
        .unwrap()
}

fn open(shown: Shown) -> Runtime<Phone> {
    let phone = Phone {
        shown,
        events: Vec::new(),
    };
    let mut rt = Runtime::new(phone, plan_view, (WIDE, 600.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt.state.events.clear();
    rt
}

fn a_gantt() -> Runtime<Phone> {
    open(Shown::Gantt(Box::new(GanttState::new(
        "p",
        plan(),
        Zone::utc(),
    ))))
}

fn a_network() -> Runtime<Phone> {
    open(Shown::Network(Box::new(
        NetworkState::new("p", plan(), Zone::utc()).unwrap(),
    )))
}

fn others() -> Vec<(&'static str, Runtime<Phone>)> {
    let capacity = CapacityState::new("p", plan(), Zone::utc(), CapacityRules::default()).unwrap();
    vec![
        (
            "roadmap",
            open(Shown::Roadmap(Box::new(RoadmapState::new(
                "p",
                plan(),
                Zone::utc(),
            )))),
        ),
        (
            "resources",
            open(Shown::Resources(Box::new(ResourceState::new(
                "p",
                plan(),
                Zone::utc(),
            )))),
        ),
        ("capacity", open(Shown::Capacity(Box::new(capacity)))),
    ]
}

fn zoomed(rt: &Runtime<Phone>) -> usize {
    rt.state
        .events
        .iter()
        .filter(|e| e.starts_with("Zoomed"))
        .count()
}

/// `TCH-003`, J2: a plan takes one step for each 1.4 of the fingers, and reports it as its buttons do.
#[test]
fn tch003_a_plan_takes_steps() {
    let mut rt = a_gantt();
    assert_eq!(gantt(&rt.state).zoom(), Zoom::Week);
    let at = (280.0, 350.0);
    spread(&mut rt, at, &[0.2, 0.19]);
    // 1.2 * 1.19 = 1.428 is more than 1.4.
    assert_eq!((gantt(&rt.state).zoom(), zoomed(&rt)), (Zoom::Day, 1));
    let by_fingers: Vec<_> = rt
        .state
        .events
        .iter()
        .filter(|e| e.starts_with("Zoomed"))
        .cloned()
        .collect();
    spread(&mut rt, at, &[-0.2, -0.13]);
    // 0.8 * 0.87 = 0.696 is less than 1 / 1.4 = 0.714.
    assert_eq!((gantt(&rt.state).zoom(), zoomed(&rt)), (Zoom::Week, 2));

    let mut by_button = a_gantt();
    crate::support::click(&mut by_button, "p/toolbar/day");
    let button: Vec<_> = by_button
        .state
        .events
        .iter()
        .filter(|e| e.starts_with("Zoomed"))
        .cloned()
        .collect();
    assert_eq!(by_fingers, button);
    let _: fn(Zoom) -> GanttEvent = GanttEvent::Zoomed;
}

/// `TCH-003`: two steps in one gesture, none below 1.4, and nothing is left for the next gesture.
#[test]
fn tch003_steps_are_counted_in_one_gesture() {
    let at = (280.0, 350.0);
    let mut rt = a_gantt();
    spread(&mut rt, at, &[0.38]);
    assert_eq!(
        (gantt(&rt.state).zoom(), zoomed(&rt)),
        (Zoom::Week, 0),
        "1.38 is no step"
    );
    spread(&mut rt, at, &[0.38]);
    assert_eq!(
        (gantt(&rt.state).zoom(), zoomed(&rt)),
        (Zoom::Week, 0),
        "a new gesture starts anew"
    );

    gantt_mut(&mut rt.state).set_zoom(Zoom::Month);
    settle(&mut rt);
    rt.state.events.clear();
    // 1.41 * 1.41 is two steps: to weeks, then to days.
    spread(&mut rt, at, &[0.41, 0.41]);
    assert_eq!(
        (gantt(&rt.state).zoom(), zoomed(&rt)),
        (Zoom::Day, 2),
        "{:?}",
        rt.state.events
    );
}

/// `TCH-003`, J2: a network gets larger by one of its steps.
#[test]
fn tch003_a_network_takes_steps() {
    const STEPS: [f32; 7] = [0.25, 0.4, 0.6, 0.8, 1.0, 1.25, 1.5];
    let mut rt = a_network();
    let place = |zoom: f32| STEPS.iter().position(|s| (s - zoom).abs() < 1e-4).unwrap();
    let before = place(network(&rt.state).zoom());
    let (by, step) = if before + 1 < STEPS.len() {
        (0.45, 1)
    } else {
        (-0.3, -1)
    };
    spread(&mut rt, (200.0, 350.0), &[by]);
    let after = place(network(&rt.state).zoom());
    assert_eq!(
        i32::try_from(after).unwrap() - i32::try_from(before).unwrap(),
        step
    );
    assert_eq!(
        rt.state
            .events
            .iter()
            .filter(|e| e.starts_with("ViewChanged"))
            .count(),
        1,
        "{:?}",
        rt.state.events
    );
}

/// Where the texts of a view stand.
fn places(rt: &Runtime<Phone>) -> Vec<(String, f32, f32)> {
    rt.elements()
        .into_iter()
        .filter_map(|e| Some((e.text?, e.rect[0], e.rect[1])))
        .collect()
}

/// By how much the texts went that stand in both pictures, sideways and down: the largest of each.
fn went(before: &[(String, f32, f32)], after: &[(String, f32, f32)]) -> (f32, f32) {
    let once =
        |all: &[(String, f32, f32)], text: &str| all.iter().filter(|p| p.0 == text).count() == 1;
    let pairs = before
        .iter()
        .filter(|p| once(before, &p.0) && once(after, &p.0));
    let all = pairs.filter_map(|p| {
        after
            .iter()
            .find(|q| q.0 == p.0)
            .map(|q| (q.1 - p.1, q.2 - p.2))
    });
    all.fold((0.0, 0.0), |(x, y): (f32, f32), (a, b)| {
        (
            if a.abs() > x.abs() { a } else { x },
            if b.abs() > y.abs() { b } else { y },
        )
    })
}

/// `TCH-002`: two fingers move a plan and a network in both directions, without the focus.
#[test]
fn tch002_two_fingers_move_a_plan_and_a_network() {
    for (name, mut rt) in [("plan", a_gantt()), ("network", a_network())] {
        // The start of both is at the upper left, so the fingers go there.
        let before = (
            places(&rt),
            format!(
                "{:?}",
                if name == "plan" {
                    Some(gantt(&rt.state).viewport())
                } else {
                    None
                }
            ),
        );
        let (from, to) = (
            [(300.0, 420.0), (360.0, 420.0)],
            [(220.0, 330.0), (280.0, 330.0)],
        );
        two_fingers(&mut rt, from, to);
        let way = went(&before.0, &places(&rt));
        assert!(way.1 < -40.0, "the {name} does not move up: {way:?}");
        if name == "plan" {
            assert_ne!(
                format!("{:?}", Some(gantt(&rt.state).viewport())),
                before.1,
                "the plan does not move sideways"
            );
        } else {
            assert!(way.0 < -40.0, "the {name} does not move sideways: {way:?}");
        }
    }
}

/// `TCH-021`, J2: one finger scrolls roadmap, resources and capacity, also from a control in them.
#[test]
fn tch021_one_finger_scrolls_the_views() {
    for (name, mut rt) in others() {
        let before = places(&rt);
        swipe(&mut rt, (330.0, 400.0), (210.0, 404.0), 40.0);
        let sideways = rt.state.events.iter().any(|e| e.starts_with("Scrolled"));
        let way = went(&before, &places(&rt));
        assert!(
            sideways || way.0 < -40.0,
            "{name} does not scroll sideways: {way:?}, {:?}",
            rt.state.events
        );
    }
    for (name, mut rt) in others() {
        let before = places(&rt);
        swipe(&mut rt, (200.0, 480.0), (204.0, 330.0), 40.0);
        let way = went(&before, &places(&rt));
        // Ten or thirty rows with a height for a finger have no room in 600 points, groups of a roadmap do.
        assert!(
            name == "roadmap" || way.1 < -40.0,
            "{name} does not scroll up: {way:?}"
        );
    }
    for (name, rt) in others() {
        let controls: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| {
                e.focusable
                    && e.rect[1] > 200.0
                    && e.rect[1] + e.rect[3] < 560.0
                    && e.rect[0] >= 0.0
                    && e.rect[0] < 330.0
            })
            .map(|e| e.rect)
            .take(3)
            .collect();
        drop(rt);
        assert!(!controls.is_empty(), "{name} has no control to start on");
        for control in controls {
            let (_, mut rt) = others()
                .into_iter()
                .find(|(other, _)| *other == name)
                .unwrap();
            let from = (
                control[0] + (control[2] / 2.0).min(20.0),
                control[1] + control[3] / 2.0,
            );
            let before = places(&rt);
            swipe(&mut rt, from, (from.0 + 4.0, from.1 - 120.0), 50.0);
            let way = went(&before, &places(&rt));
            assert!(
                name == "roadmap" || way.1 < -40.0,
                "{name} does not scroll from a control at {from:?}: {way:?}"
            );
            assert!(
                rt.state.events.iter().all(|e| e.starts_with("Scrolled")),
                "a control of {name} is pressed by a drag: {:?}",
                rt.state.events
            );
        }
    }
}

/// `TCH-021`: one finger scrolls the tree beside a plan, also from the sign that folds a group.
#[test]
fn tch021_one_finger_scrolls_the_tree() {
    let mut rt = a_gantt();
    let fold = rect(&rt, "p/fold/g0");
    let from = (fold[0] + fold[2] / 2.0, fold[1] + fold[3] / 2.0 + 200.0);
    let before = places(&rt);
    swipe(&mut rt, from, (from.0, from.1 - 160.0), 40.0);
    assert!(
        went(&before, &places(&rt)).1 < -60.0,
        "the tree does not scroll"
    );

    let mut rt = a_gantt();
    let before = places(&rt);
    let from = (fold[0] + fold[2] / 2.0, fold[1] + fold[3] / 2.0);
    swipe(&mut rt, from, (from.0, from.1 - 120.0), 40.0);
    assert!(
        went(&before, &places(&rt)).1 < -40.0,
        "the tree does not scroll from a control"
    );
    assert!(
        !gantt(&rt.state).is_folded(&id("g0")),
        "the sign is pressed by a drag"
    );
}

// --- Handles ---

/// `TCH-030`: rows of a plan and its controls are at least 44 points high, the controls also wide.
#[test]
fn tch030_rows_and_controls_have_room_for_a_finger() {
    let size = 44.0_f32;
    let mut rt = a_gantt();
    for task in ["g0", "t0", "t1", "t2"] {
        let row = rect(&rt, &format!("p/row/{task}"));
        assert!(row[3] >= size - 0.1, "the row {task} is {} high", row[3]);
    }
    tap_row(&mut rt, "t1");
    let controls: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.role == "button" && e.key.as_deref().is_some_and(|k| k.starts_with("p/edit/"))
        })
        .map(|e| (e.key, e.rect))
        .collect();
    assert!(!controls.is_empty(), "a chosen task has no controls");
    let small_ones: Vec<_> = controls
        .iter()
        .filter(|(_, r)| r[2] < size - 0.1 || r[3] < size - 0.1)
        .collect();
    assert!(small_ones.is_empty(), "{small_ones:?}");
    assert!(has(&mut rt, "Plan"));
}

fn tap_row(rt: &mut Runtime<Phone>, task: &str) {
    let row = rect(rt, &format!("p/row/{task}"));
    tap(rt, [row[0], row[1], row[2].min(120.0), row[3]], 60.0);
}

/// Where a time in milliseconds stands in the picture of the plan.
fn time_at(rt: &Runtime<Phone>, date: Date) -> f32 {
    let grid = rect(rt, "p/grid");
    let x = gantt(&rt.state).viewport().x;
    let days = i32::try_from(date.day_number()).unwrap();
    let part = (f64::from(days) * 86_400_000.0 - x.start()) / (x.end() - x.start());
    grid[0] + small(part) * grid[2]
}

/// `TCH-030`, J2: after a tap the end of a task is taken 40 points beside its bar.
#[test]
fn tch030_the_end_is_taken_beside_the_bar() {
    let mut rt = a_gantt();
    tap_row(&mut rt, "t1");
    assert_eq!(gantt(&rt.state).current(), Some(&id("t1")));
    // Task 1 begins after 3 days and ends after 8.
    let (end, week) = (
        time_at(&rt, day(8)),
        time_at(&rt, day(15)) - time_at(&rt, day(8)),
    );
    let row = rect(&rt, "p/row/t1");
    let y = row[1] + row[3] / 2.0;
    swipe(&mut rt, (end + 40.0, y), (end + 40.0 + week, y), 70.0);
    let proposals = gantt(&rt.state).proposals();
    assert_eq!(proposals.len(), 1, "{:?}", rt.state.events);
    let PlanChange::Time {
        task,
        before,
        after,
    } = &proposals[0].change
    else {
        panic!("{:?}", proposals[0])
    };
    assert_eq!(task.as_str(), "t1");
    let bounds = |timing| format!("{timing:?}");
    assert_ne!(bounds(before), bounds(after));
    let longer = plan().applied(&proposals[0].change).unwrap();
    assert!(
        longer
            .broken_by(&Zone::utc(), &proposals[0].change)
            .is_empty()
    );
}

/// J1: with the values of a place shown, the next input takes them away.
#[test]
fn tch_j1_values_stay_until_the_next_input() {
    let mut rt = phone(true);
    let (x, y) = spot(&rt, 45.0);
    hold(&mut rt, (x, y));
    rt.touch(1, TouchPhase::Ended, x, y, 21.0);
    settle(&mut rt);
    assert!(shows(&rt));
    swipe(&mut rt, (x + 100.0, y), (x, y), 30.0);
    assert!(
        !shows(&rt) || !tooltip(&rt).contains("145"),
        "the values of an earlier place stay after a drag"
    );
    let plot = chart(&rt.state).plot();
    assert!(y_at(plot, 145.0).is_finite());
}

/// `TCH-031`: keys and buttons have the same result as the gestures of a chart.
#[test]
fn tch031_a_chart_has_another_way_for_each_gesture() {
    let mut rt = phone(false);
    reach(&mut rt, has_current);
    chart_mut(&mut rt.state)
        .plot_mut()
        .set_x_window(Window::new(40.0, 60.0).unwrap());
    settle(&mut rt);
    let width = |rt: &Runtime<Desk>| seen(rt).1 - seen(rt).0;
    press(&mut rt, key("+"));
    near(width(&rt), 10.0, 1e-6);
    press(&mut rt, key("-"));
    near(width(&rt), 20.0, 1e-6);
    // Moving and reading: the arrows go through the values, and the window follows them.
    let before = seen(&rt);
    press(&mut rt, Key::End);
    assert!(seen(&rt).1 > before.1, "the keys do not move the chart");
    assert!(
        shows(&rt) && tooltip(&rt).contains("200"),
        "{}",
        tooltip(&rt)
    );
    press(&mut rt, Key::Left);
    assert!(tooltip(&rt).contains("199"), "{}", tooltip(&rt));
}

/// `TCH-031`: a plan has buttons for its steps, a network too, in both directions.
#[test]
fn tch031_a_plan_and_a_network_have_buttons() {
    let mut rt = a_gantt();
    for (level, zoom) in [
        ("day", Zoom::Day),
        ("week", Zoom::Week),
        ("month", Zoom::Month),
    ] {
        crate::support::click(&mut rt, &format!("p/toolbar/{level}"));
        assert_eq!(gantt(&rt.state).zoom(), zoom);
    }
    let mut rt = a_network();
    let words = Messages::default();
    let first = network(&rt.state).zoom();
    rt.click_by_role("button", &words.network_zoom_out);
    settle(&mut rt);
    let smaller = network(&rt.state).zoom();
    assert!(smaller < first, "{smaller} after {first}");
    rt.click_by_role("button", &words.network_zoom_in);
    settle(&mut rt);
    assert!((network(&rt.state).zoom() - first).abs() < 1e-4);
}
