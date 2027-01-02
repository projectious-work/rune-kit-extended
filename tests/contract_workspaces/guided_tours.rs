//! `guided-tours@v1`: a tour through a window, and the first tasks of a user.

use rune_kit_extended::rune::{Cx, El, Key, LiveRegion, Runtime, Side, col, el};
use rune_kit_extended::view::messages::TourMessages;
use rune_kit_extended::view::notices::{
    QuickStart, QuickStartEvent, QuickStartTask, Tour, TourEvent, TourState, TourStep,
};

use crate::helpers::{
    self, contains, fits, id, inside, marked, middle, press_at, said, same_place, says, there,
    window,
};
use crate::support;

const SIZE: (f32, f32) = (900.0, 700.0);

struct Host {
    steps: Vec<TourStep>,
    tour: TourState,
    events: Vec<TourEvent>,
    messages: TourMessages,
    touch: bool,
    pressed: usize,
    /// The place and the size of the element `near`.
    near: [f32; 4],
    /// How much the page is enlarged.
    zoom: f32,
}

fn view(s: &Host, cx: &mut Cx<Host>) -> El {
    cx.zoom(s.zoom);
    let kit = helpers::kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone());
    let button = |key: &str, width: f32, height: f32| {
        el().key(key.to_owned())
            .role("button")
            .label(format!("Button {key}"))
            .size(width, height)
            .on_press(|s: &mut Host| s.pressed += 1)
    };
    let [left, top, width, height] = s.near;
    let page = col()
        .key("page")
        .w_full()
        .h_full()
        .scroll_xy()
        .child(el().w_full().h(top))
        .child(
            rune_kit_extended::rune::row()
                .child(el().w(left).h(10.0))
                .child(button("near", width, height)),
        )
        .child(el().w_full().h(1_500.0))
        .child(button("far", 100.0, 40.0))
        .child(el().w_full().h(600.0));
    let mut layer = Vec::new();
    Tour::new("t", &s.steps, |s: &mut Host| &mut s.tour)
        .on_event(|s, event, _| s.events.push(event))
        .build(&s.tour, &kit, &mut layer);
    col().w_full().h_full().child(page).children(layer)
}

fn three() -> Vec<TourStep> {
    vec![
        TourStep::new("Welcome", "This is the first step"),
        TourStep::new("Look here", "This is the second step").at("near"),
        TourStep::new("Down there", "This is the third step")
            .at("far")
            .side(Side::Top),
    ]
}

fn host(steps: Vec<TourStep>) -> Host {
    Host {
        steps,
        tour: TourState::default(),
        events: Vec::new(),
        messages: TourMessages::default(),
        touch: false,
        pressed: 0,
        near: [300.0, 200.0, 120.0, 40.0],
        zoom: 1.0,
    }
}

fn shown(steps: Vec<TourStep>) -> Runtime<Host> {
    window(host(steps), view, SIZE)
}

fn started(steps: Vec<TourStep>) -> Runtime<Host> {
    let mut rt = shown(steps);
    rt.state.tour.start();
    support::settle(&mut rt);
    rt
}

fn show(rt: &mut Runtime<Host>, step: usize) {
    rt.state.tour.show(Some(step));
    support::settle(rt);
}

/// Whether one rectangle lies in another one.
fn within(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.5
        && inner[1] >= outer[1] - 0.5
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.5
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.5
}

/// `GDT-001`, `GDT-005`, `GDT-007`, `GDT-008`, J1.1: with Enter through the tour, once back: each
/// step is reported once and its words are announced; the focus is where it was before.
#[test]
fn gdt007_through_the_tour_with_the_keyboard() {
    let mut rt = shown(three());
    assert!(!there(&rt, "t/card"));
    support::tab_to(&mut rt, "near");
    rt.state.tour.start();
    support::settle(&mut rt);
    assert_eq!(rt.state.tour.step(), Some(0));
    assert_eq!(support::focused(&rt), "t/next");
    assert!(rt.state.events.is_empty());
    let go = |rt: &mut Runtime<Host>, step: usize, title: &str, words: &str| {
        let _ = said(rt);
        support::press(rt, Key::Enter);
        assert_eq!(rt.state.tour.step(), Some(step));
        assert_eq!(rt.state.events.last(), Some(&TourEvent::StepShown(step)));
        assert!(says(rt, title) && says(rt, words));
        let heard = said(rt);
        let found = heard
            .iter()
            .any(|(text, live)| text.contains(words) && *live != LiveRegion::Off);
        assert!(found, "{words:?} is not in {heard:?}");
        assert_eq!(support::focused(rt), "t/next");
        let all = inside(rt, "t/card");
        let step = (step + 1).to_string();
        let place = TourMessages::default().step;
        let told = all
            .iter()
            .any(|text| fits(&place, text) && text.contains(&step) && text.contains('3'));
        assert!(told, "the step {step} of 3 is not in {all:?}");
    };
    go(&mut rt, 1, "Look here", "This is the second step");
    support::tab_to(&mut rt, "t/back");
    // The first card has no way back: the focus is on the button that leads on.
    support::press(&mut rt, Key::Text(" ".to_owned()));
    assert_eq!(rt.state.tour.step(), Some(0));
    if !there(&rt, "t/back") {
        assert_eq!(support::focused(&rt), "t/next");
    } else {
        support::tab_to(&mut rt, "t/next");
    }
    go(&mut rt, 1, "Look here", "This is the second step");
    go(&mut rt, 2, "Down there", "This is the third step");
    assert_eq!(
        helpers::name_of(&mut rt, "t/next"),
        TourMessages::default().done
    );
    support::press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tour.step(), None);
    assert!(!there(&rt, "t/card"));
    assert_eq!(support::focused(&rt), "near");
    assert_eq!(
        rt.state.events,
        [
            TourEvent::StepShown(1),
            TourEvent::StepShown(0),
            TourEvent::StepShown(1),
            TourEvent::StepShown(2),
            TourEvent::Finished
        ]
    );
    assert_eq!(rt.state.pressed, 0);
}

/// `GDT-001`: what the host starts, shows and ends is reported by no event.
#[test]
fn gdt001_the_host_leads_the_tour() {
    let mut rt = started(three());
    show(&mut rt, 2);
    assert!(says(&rt, "Down there"));
    show(&mut rt, 1);
    assert!(says(&rt, "Look here"));
    rt.state.tour.show(None);
    support::settle(&mut rt);
    assert!(!there(&rt, "t/card"));
    assert!(rt.state.events.is_empty());
}

/// How bright a pixel is.
fn light(pixel: [u8; 4]) -> u32 {
    pixel[..3].iter().map(|part| u32::from(*part)).sum()
}

/// `GDT-002`, J2.1: everything but the target is darkened, and the card stands beside the target on
/// the side that the step names.
#[test]
fn gdt002_light_and_card_belong_to_the_target() {
    for side in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
        let mut state = host(vec![TourStep::new("Look", "Here").at("near").side(side)]);
        state.near = [400.0, 320.0, 60.0, 40.0];
        let mut rt = window(state, view, SIZE);
        let before = helpers::picture(&mut rt, SIZE);
        rt.state.tour.start();
        support::settle(&mut rt);
        let after = helpers::picture(&mut rt, SIZE);
        let target = support::rect(&rt, "near");
        let card = support::rect(&rt, "t/card");
        assert!(within(support::rect(&rt, "t/light"), target));
        let beside = match side {
            Side::Top => card[1] + card[3] <= target[1],
            Side::Bottom => card[1] >= target[1] + target[3],
            Side::Left => card[0] + card[2] <= target[0],
            Side::Right => card[0] >= target[0] + target[2],
        };
        assert!(beside, "{side:?}: {card:?} and {target:?}");
        // The pixel in the middle of the target, and some in the corners of the window.
        assert_eq!(after[340 * 900 + 430], before[340 * 900 + 430]);
        for place in [5 * 900 + 5, 5 * 900 + 890, 690 * 900 + 5, 690 * 900 + 890] {
            assert!(
                light(after[place]) < light(before[place]),
                "{place} is not darker"
            );
        }
    }
}

/// `GDT-002`: without room on the named side the card stands on another one; light and card follow
/// a target that moves and grows, also in an enlarged page and on a screen with two
/// pixels for a point.
#[test]
fn gdt002_light_and_card_follow_the_target() {
    let apart = |one: [f32; 4], other: [f32; 4]| {
        one[0] + one[2] <= other[0]
            || other[0] + other[2] <= one[0]
            || one[1] + one[3] <= other[1]
            || other[1] + other[3] <= one[1]
    };
    let whole = [0.0, 0.0, SIZE.0, SIZE.1];
    let mut state = host(vec![
        TourStep::new("Look", "Here").at("near").side(Side::Left),
    ]);
    state.tour.start();
    let mut rt = window(state, view, SIZE);
    let light = |rt: &Runtime<Host>| support::rect(rt, "t/light");
    let first = light(&rt);
    for near in [
        [5.0, 200.0, 100.0, 40.0],
        [700.0, 500.0, 150.0, 80.0],
        [300.0, 10.0, 200.0, 20.0],
    ] {
        rt.state.near = near;
        support::settle(&mut rt);
        let target = support::rect(&rt, "near");
        let card = support::rect(&rt, "t/card");
        assert!(
            within(light(&rt), target),
            "{:?} and {target:?}",
            light(&rt)
        );
        assert!(light(&rt)[2] < target[2] + 60.0 && light(&rt)[3] < target[3] + 60.0);
        assert!(!same_place(light(&rt), first));
        assert!(
            apart(card, target) && within(whole, card),
            "{card:?} and {target:?}"
        );
    }
    for (zoom, scale) in [(1.5, 1.0), (1.0, 2.0)] {
        rt.state.zoom = zoom;
        rt.set_viewport(SIZE, scale);
        support::settle(&mut rt);
        let target = support::rect(&rt, "near");
        assert!(
            within(light(&rt), target),
            "{:?} and {target:?}",
            light(&rt)
        );
        assert!(light(&rt)[2] < target[2] + 60.0 && light(&rt)[3] < target[3] + 60.0);
    }
}

/// `GDT-003`, J4.1: without a target, or with one that is not there, the card stands in the middle;
/// a step that does not exist shows nothing, and the window works.
#[test]
fn gdt003_a_missing_target_puts_the_card_in_the_middle() {
    let mut rt = started(vec![
        TourStep::new("Free", "No target"),
        TourStep::new("Lost", "Renamed").at("nowhere"),
    ]);
    for (step, words) in [(0, "No target"), (1, "Renamed")] {
        show(&mut rt, step);
        assert!(says(&rt, words));
        let (x, y) = middle(support::rect(&rt, "t/card"));
        assert!(
            (x - 450.0).abs() <= 2.0 && (y - 350.0).abs() <= 2.0,
            "{x} {y}"
        );
    }
    show(&mut rt, 7);
    assert!(!there(&rt, "t/card"));
    support::click(&mut rt, "near");
    assert_eq!(rt.state.pressed, 1);
    let mut rt = started(Vec::new());
    assert!(!there(&rt, "t/card"));
    support::click(&mut rt, "near");
    assert_eq!(rt.state.pressed, 1);
}

/// `GDT-004`, J2.1: a target that is out of sight is scrolled into sight when the user goes to its
/// step, and the card stands above it as asked.
#[test]
fn gdt004_a_target_is_scrolled_into_sight() {
    let mut rt = started(three());
    support::press(&mut rt, Key::Enter);
    assert!(rt.scroll_offset_f64("page").unwrap().1 < 1.0);
    support::press(&mut rt, Key::Enter);
    let target = support::rect(&rt, "far");
    assert!(within([0.0, 0.0, SIZE.0, SIZE.1], target), "{target:?}");
    let card = support::rect(&rt, "t/card");
    assert!(card[1] + card[3] <= target[1], "{card:?} and {target:?}");
    assert!(within(support::rect(&rt, "t/light"), target));
    support::click(&mut rt, "t/back");
    assert!(within(
        [0.0, 0.0, SIZE.0, SIZE.1],
        support::rect(&rt, "near")
    ));
}

/// `GDT-006`, `GDT-007`, `GDT-008`, J3.1: a press beside the card changes nothing; Escape and the
/// button to skip leave the tour with one event each.
#[test]
fn gdt006_a_tour_is_left_by_key_and_by_press() {
    for escape in [true, false] {
        let mut rt = shown(three());
        support::tab_to(&mut rt, "near");
        rt.state.tour.start();
        support::settle(&mut rt);
        show(&mut rt, 1);
        let place = support::rect(&rt, "near");
        press_at(&mut rt, place);
        press_at(&mut rt, [5.0, 690.0, 2.0, 2.0]);
        assert_eq!(rt.state.pressed, 0);
        assert_eq!(rt.state.tour.step(), Some(1));
        assert!(rt.state.events.is_empty());
        if escape {
            support::press(&mut rt, Key::Escape);
        } else {
            assert_eq!(
                helpers::name_of(&mut rt, "t/skip"),
                TourMessages::default().skip
            );
            support::click(&mut rt, "t/skip");
        }
        assert_eq!(rt.state.events, [TourEvent::Skipped(1)]);
        assert_eq!(rt.state.tour.step(), None);
        assert!(!there(&rt, "t/card"));
        assert_eq!(support::focused(&rt), "near");
        support::click(&mut rt, "near");
        assert_eq!(rt.state.pressed, 1);
    }
}

/// `GDT-006`: while a tour runs, nothing behind it is reached by keyboard or assistive technology.
#[test]
fn gdt006_nothing_behind_a_tour_is_reached() {
    let mut rt = started(three());
    show(&mut rt, 1);
    assert!(!support::names(&mut rt, "button").contains(&"Button near".to_owned()));
    assert_eq!(support::names(&mut rt, "dialog").len(), 1);
    assert!(support::names(&mut rt, "heading").contains(&"Look here".to_owned()));
    for _ in 0..12 {
        support::press(&mut rt, Key::Tab);
        let focused = support::focused(&rt);
        assert!(focused.starts_with("t/"), "{focused} has the focus");
    }
    let (x, y) = (20.0, 650.0);
    rt.wheel(x, y, -400.0);
    support::settle(&mut rt);
    assert!(
        rt.scroll_offset_f64("page").unwrap().1 < 1.0,
        "the page scrolls"
    );
}

/// The card, its three buttons and its words are inside the window.
#[track_caller]
fn card_fits(rt: &Runtime<Host>, size: (f32, f32)) {
    let whole = [0.0, 0.0, size.0, size.1];
    for key in ["t/card", "t/next", "t/skip", "t/words"] {
        let place = support::rect(rt, key);
        assert!(within(whole, place), "{key} is at {place:?} in {size:?}");
    }
    let card = support::rect(rt, "t/card");
    for key in ["t/next", "t/skip"] {
        assert!(
            contains(card, support::rect(rt, key)),
            "{key} is beside the card"
        );
    }
}

/// `GDT-002`, `GDT-005`, J7.1: with a target that fills the window and with very long words, card and
/// buttons are inside the window, and the words scroll, also by key.
#[test]
fn gdt005_large_targets_and_long_words_fit() {
    // 26 times 50 letters.
    let long = "These are fifty letters of words, counted by hand ".repeat(26);
    assert_eq!(long.len(), 1_300);
    for size in [SIZE, (700.0, 400.0), (360.0, 640.0)] {
        for side in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
            for near in [[0.0, 0.0, size.0, size.1], [100.0, 100.0, 60.0, 30.0]] {
                let mut state = host(vec![
                    TourStep::new("Long", long.trim_end()).at("near").side(side),
                ]);
                state.near = near;
                state.tour.start();
                let rt = window(state, view, size);
                card_fits(&rt, size);
            }
        }
    }
    let mut state = host(vec![TourStep::new("Long", long.repeat(3)).at("near")]);
    state.tour.start();
    let mut rt = window(state, view, (360.0, 480.0));
    card_fits(&rt, (360.0, 480.0));
    let offset = |rt: &Runtime<Host>| rt.scroll_offset_f64("t/words").unwrap().1;
    assert!(rt.scroll_max_f64("t/words").unwrap().1 > 0.0);
    support::press(&mut rt, Key::PageDown);
    let down = offset(&rt);
    assert!(down > 0.0);
    support::press(&mut rt, Key::PageUp);
    assert!(offset(&rt) < down);
    assert_eq!(rt.state.tour.step(), Some(0));
}

/// `GDT-012`, J6.1: in 360 points with touch sizes every control of the tour is inside and large
/// enough.
#[test]
fn gdt012_a_tour_fits_a_phone() {
    let size = (360.0, 640.0);
    for step in 0..3 {
        let mut state = host(three());
        state.touch = true;
        state.near = [100.0, 200.0, 120.0, 44.0];
        state.tour.show(Some(step));
        let rt = window(state, view, size);
        for key in ["t/next", "t/back", "t/skip"] {
            let all = rt.elements();
            let found = all.iter().find(|e| e.key.as_deref() == Some(key));
            let Some(button) = found else {
                assert_eq!(key, "t/back", "only the way back may be missing");
                continue;
            };
            let [_, _, width, height] = button.target;
            assert!(
                width >= 43.99 && height >= 43.99,
                "{key} is {width} by {height}"
            );
            assert!(within([0.0, 0.0, size.0, size.1], button.rect), "{key}");
        }
        card_fits(&rt, size);
    }
}

/// `GDT-013`: every text comes from `TourMessages` or from the host.
#[test]
fn gdt013_every_text_of_a_tour_comes_from_the_messages_or_the_host() {
    for step in 0..3 {
        let mut state = host(three());
        state.messages = marked_messages();
        state.tour.show(Some(step));
        let mut rt = window(state, view, SIZE);
        let own = [
            "Welcome",
            "This is the first step",
            "Look here",
            "This is the second step",
            "Down there",
            "This is the third step",
            "Button near",
            "Button far",
        ];
        let foreign = helpers::foreign(&mut rt, &own);
        assert!(foreign.is_empty(), "{foreign:?}");
    }
}

fn marked_messages() -> TourMessages {
    marked!(
        TourMessages::default(),
        all_done,
        back,
        done,
        hide,
        next,
        skip,
        step,
        task_done,
        tasks_done,
    )
}

struct Start {
    tasks: Vec<QuickStartTask>,
    events: Vec<QuickStartEvent>,
    messages: TourMessages,
    touch: bool,
}

fn start_view(s: &Start, _: &mut Cx<Start>) -> El {
    let kit = helpers::kit()
        .with_touch_controls(s.touch)
        .with_ext(s.messages.clone());
    let start = QuickStart::new("q", "First steps", &s.tasks)
        .on_event(|s: &mut Start, event, _| s.events.push(event));
    col().w_full().child(start.build(&kit))
}

fn task(name: &str) -> QuickStartTask {
    QuickStartTask::new(name, format!("Task {name}"), "Takes a minute", "Begin now")
}

fn start(tasks: Vec<QuickStartTask>) -> Start {
    Start {
        tasks,
        events: Vec::new(),
        messages: TourMessages::default(),
        touch: false,
    }
}

/// `GDT-009`, `GDT-010`, J5.1: the tasks stand in order with whether they are done and how many
/// are; only open ones can be begun, which is reported once and marks nothing.
#[test]
fn gdt009_tasks_are_shown_and_begun() {
    let tasks = vec![task("one").done(true), task("two"), task("three")];
    let mut rt = window(start(tasks), start_view, (600.0, 600.0));
    assert!(support::names(&mut rt, "region").contains(&"First steps".to_owned()));
    assert_eq!(
        helpers::keys_of(&mut rt, "list-item"),
        ["q/task/one", "q/task/two", "q/task/three"]
    );
    let all = TourMessages::default();
    let everything = helpers::everything(&mut rt);
    for part in ["Task one", "Task two", "Task three", "Takes a minute"] {
        assert!(everything.contains(part), "{part}");
    }
    let count = helpers::texts(&rt)
        .into_iter()
        .any(|text| fits(&all.tasks_done, &text) && text.contains('1') && text.contains('3'));
    assert!(count, "1 of 3 is not in {:?}", helpers::texts(&rt));
    assert_eq!(support::names(&mut rt, "progress-indicator").len(), 1);
    assert!(helpers::name_of(&mut rt, "q/task/one").contains(&all.task_done));
    assert!(!helpers::name_of(&mut rt, "q/task/two").contains(&all.task_done));
    assert!(!there(&rt, "q/task/one/begin") && !there(&rt, "q/all-done"));
    support::click(&mut rt, "q/task/two/begin");
    support::tab_to(&mut rt, "q/task/three/begin");
    support::press(&mut rt, Key::Enter);
    support::click(&mut rt, "q/hide");
    assert_eq!(
        rt.state.events,
        [
            QuickStartEvent::Begun(id("two")),
            QuickStartEvent::Begun(id("three")),
            QuickStartEvent::Hidden
        ]
    );
    assert!(there(&rt, "q/task/two/begin") && there(&rt, "q/hide"));
}

/// `GDT-009`: the first open task stands out by more than a color.
#[test]
fn gdt009_the_first_open_task_stands_out_by_its_shape() {
    // The same words, so that only the place among the tasks differs.
    let same = |name| QuickStartTask::new(name, "Task", "Takes a minute", "Begin now");
    let size = (600.0, 600.0);
    let mut rt = window(
        start(vec![same("a"), same("b"), same("c")]),
        start_view,
        size,
    );
    let shape = helpers::shape(&helpers::picture(&mut rt, size));
    let part = |key: &str| {
        let [left, top, width, height] = support::rect(&rt, key);
        helpers::crop(&shape, 600, [left.round(), top.round(), width, height])
    };
    let [first, second, third] = ["q/task/a", "q/task/b", "q/task/c"].map(part);
    let others = helpers::differences(&second, &third);
    let out = helpers::differences(&first, &second);
    assert!(out > others + 20, "{out} against {others}");
}

/// `GDT-011`, J5.1: when all tasks are done, the quick start says so.
#[test]
fn gdt011_all_tasks_done_is_said() {
    let tasks = vec![task("one").done(true), task("two").done(true)];
    let rt = window(start(tasks), start_view, (600.0, 600.0));
    assert!(there(&rt, "q/all-done"));
    assert!(says(&rt, &TourMessages::default().all_done));
}

/// `GDT-012`, `GDT-013`, J6.1: the quick start fits a phone, and its texts come from the messages or
/// from the host.
#[test]
fn gdt012_a_quick_start_fits_a_phone() {
    let mut state = start(vec![task("one").done(true), task("two"), task("three")]);
    state.touch = true;
    state.messages = marked_messages();
    let mut rt = window(state, start_view, (360.0, 800.0));
    helpers::all_large_enough(&rt);
    helpers::all_within(&rt, 360.0);
    let own = [
        "First steps",
        "Task one",
        "Task two",
        "Task three",
        "Takes a minute",
        "Begin now",
    ];
    let mut foreign = helpers::foreign(&mut rt, &own);
    // The name of a button may say its task beside its own word.
    foreign.retain(|text| !(text.contains("Begin now") && text.contains("Task ")));
    assert!(foreign.is_empty(), "{foreign:?}");
}
