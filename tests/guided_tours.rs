//! Guided tours and the quick start (`guided-tours@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "notices")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, Side, TxHandler, col, el,
};
use rune_kit_extended::rune_kit::{self, Button, Kit};
use rune_kit_extended::view::notices::{
    QuickStart, QuickStartEvent, QuickStartTask, Tour, TourEvent, TourState, TourStep,
};

struct App {
    kit: Kit,
    tour: TourState,
    log: Vec<TourEvent>,
    tasks: Vec<QuickStartTask>,
    begun: Vec<QuickStartEvent>,
    pressed: usize,
    size: (f32, f32),
}

fn app() -> App {
    let task = |id: &str| QuickStartTask::new(id, format!("Do {id}"), "It helps.", "Begin");
    App {
        kit: Kit::neutral(false),
        tour: TourState::default(),
        log: Vec::new(),
        tasks: vec![task("one").done(true), task("two"), task("three")],
        begun: Vec::new(),
        pressed: 0,
        size: (800.0, 600.0),
    }
}

fn steps() -> [TourStep; 4] {
    [
        TourStep::new("Welcome", "A short tour."),
        TourStep::new("Save", "This keeps your work.").at("save"),
        TourStep::new("Far away", "Further down.")
            .at("far")
            .side(Side::Top),
        TourStep::new("Not there", "The element is missing.").at("missing"),
    ]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    Tour::new("tour", &steps(), |a: &mut App| &mut a.tour)
        .on_event(|a: &mut App, event, _| a.log.push(event))
        .build(&app.tour, &app.kit, &mut layer);
    let button = |key: &'static str, press: TxHandler| {
        Button::new(key)
            .press_on_return(true)
            .on_press(press)
            .build(&app.kit)
            .key(key)
    };
    let list = QuickStart::new("list", "First steps", &app.tasks)
        .on_event(|a: &mut App, event, _| a.begun.push(event))
        .build(&app.kit);
    let page = col()
        .key("page")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(button(
            "start",
            TxHandler::new(|a: &mut App, _| a.tour.start()),
        ))
        .child(button(
            "save",
            TxHandler::new(|a: &mut App, _| a.pressed += 1),
        ))
        .child(list)
        .child(el().h(1_500.0))
        .child(el().key("far").size(200.0, 40.0));
    rune_kit::root(page, layer)
}

type Rt = Runtime<App>;

fn settle(rt: &mut Rt) {
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

fn start(app: App) -> Rt {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn press(rt: &mut Rt, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
}

fn focused(rt: &Rt) -> Option<String> {
    rt.presented_focus_key().map(|key| key.to_string())
}

fn rect(rt: &Rt, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("no {key}")).rect
}

fn inside(inner: [f32; 4], outer: [f32; 4]) -> bool {
    let [x, y, w, h] = inner;
    let [ox, oy, ow, oh] = outer;
    x >= ox && y >= oy && x + w <= ox + ow && y + h <= oy + oh
}

fn begin(rt: &mut Rt) {
    rt.update(|_, tx| tx.focus("start", true));
    settle(rt);
    press(rt, Key::Enter);
}

#[test]
fn gdt_j1_the_keyboard_goes_through_all_steps_and_back_to_where_it_was() {
    let mut rt = start(app());
    begin(&mut rt);
    assert_eq!(focused(&rt).as_deref(), Some("tour/next"));
    let _ = rt.take_announcements();
    press(&mut rt, Key::Enter);
    let said = rt.take_announcements();
    assert_eq!(said[0].0, "Save. This keeps your work.");
    assert_eq!(focused(&rt).as_deref(), Some("tour/next"));
    press(&mut rt, Key::Enter);
    click(&mut rt, "tour/back");
    assert_eq!(rt.state.tour.step(), Some(1));
    for _ in 0..3 {
        rt.click("tour/next");
        settle(&mut rt);
    }
    assert_eq!(rt.state.tour.step(), None);
    let shown = TourEvent::StepShown;
    let want = [
        shown(1),
        shown(2),
        shown(1),
        shown(2),
        shown(3),
        TourEvent::Finished,
    ];
    assert_eq!(rt.state.log, want);
    assert_eq!(focused(&rt).as_deref(), Some("start"));
}

#[test]
fn gdt_j2_the_light_is_around_the_element_even_when_it_was_out_of_sight() {
    let mut rt = start(app());
    begin(&mut rt);
    click(&mut rt, "tour/next");
    assert!(inside(rect(&rt, "save"), rect(&rt, "tour/light")));
    click(&mut rt, "tour/next");
    let window = [0.0, 0.0, 800.0, 600.0];
    let far = rect(&rt, "far");
    assert!(inside(far, window), "{far:?}");
    assert!(inside(far, rect(&rt, "tour/light")));
    let card = rect(&rt, "tour/card");
    assert!(inside(card, window), "{card:?}");
    assert!(card[1] + card[3] <= far[1], "{card:?} is above {far:?}");
}

#[test]
fn gdt_j3_nothing_else_can_be_used_and_escape_leaves() {
    let mut rt = start(app());
    begin(&mut rt);
    let [x, y, w, h] = rect(&rt, "save");
    rt.pointer_move(x + w / 2.0, y + h / 2.0);
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    rt.pointer_up(x + w / 2.0, y + h / 2.0);
    settle(&mut rt);
    assert_eq!((rt.state.pressed, rt.state.tour.step()), (0, Some(0)));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.tour.step(), None);
    assert_eq!(rt.state.log, [TourEvent::Skipped(0)]);
    assert_eq!(focused(&rt).as_deref(), Some("start"));
    begin(&mut rt);
    click(&mut rt, "tour/skip");
    assert_eq!(rt.state.log, [TourEvent::Skipped(0); 2]);
}

#[test]
fn gdt_j4_a_missing_element_or_step_does_not_stop_the_window() {
    let mut rt = start(app());
    rt.update(|a, _| a.tour.show(Some(3)));
    settle(&mut rt);
    let [x, y, w, h] = rect(&rt, "tour/card");
    // In the middle of the window.
    assert!((x + w / 2.0 - 400.0).abs() < 1.0, "{x} {w}");
    assert!((y + h / 2.0 - 300.0).abs() < 1.0, "{y} {h}");
    rt.update(|a, _| a.tour.show(Some(9)));
    settle(&mut rt);
    assert!(rt.find("tour/card").is_none());
    click(&mut rt, "save");
    assert_eq!(rt.state.pressed, 1);
    assert_eq!(rt.state.log, []);
}

#[test]
fn gdt_j5_the_first_steps_report_what_is_begun() {
    let mut rt = start(app());
    assert!(rt.find("list/task/one/begin").is_none());
    click(&mut rt, "list/task/two/begin");
    click(&mut rt, "list/hide");
    let want = [
        QuickStartEvent::Begun(Id::new("two")),
        QuickStartEvent::Hidden,
    ];
    assert_eq!(rt.state.begun, want);
    let said = |rt: &Rt, words: &str| {
        let all = rt.elements();
        all.iter().any(|e| e.text.as_deref() == Some(words))
    };
    assert!(said(&rt, "1 of 3 done"));
    rt.update(|a, _| a.tasks.iter_mut().for_each(|t| t.done = true));
    settle(&mut rt);
    assert!(said(&rt, "3 of 3 done"));
    assert!(rt.find("list/all-done").is_some());
}

#[test]
fn gdt_j6_on_a_phone_everything_fits_and_is_large_enough_for_a_finger() {
    let mut app = app();
    app.kit = Kit::neutral(true).with_touch_controls(true);
    app.size = (360.0, 640.0);
    let mut rt = start(app);
    let finger = |rt: &Rt, key: &str| {
        let [x, _, w, h] = rect(rt, key);
        assert!(w >= 44.0 && h >= 44.0, "{key}: {w} x {h}");
        assert!(x >= 0.0 && x + w <= 360.0, "{key}: {x} + {w}");
    };
    finger(&rt, "list/hide");
    finger(&rt, "list/task/two/begin");
    begin(&mut rt);
    click(&mut rt, "tour/next");
    for key in ["tour/next", "tour/back", "tour/skip"] {
        finger(&rt, key);
    }
}

/// A tour whose first step stands alone; the second is about a target of `size`.
struct Alone {
    tour: TourState,
    size: [f32; 2],
    side: Side,
    words: &'static str,
}

fn alone_view(app: &Alone, _: &mut Cx<Alone>) -> El {
    let steps = [
        TourStep::new("First", app.words),
        TourStep::new("Second", app.words)
            .at("target")
            .side(app.side),
    ];
    let mut layer = Vec::new();
    let kit = Kit::neutral(false);
    Tour::new("tour", &steps, |a: &mut Alone| &mut a.tour).build(&app.tour, &kit, &mut layer);
    let page = col().child(el().key("target").size(app.size[0], app.size[1]));
    rune_kit::root(page, layer)
}

fn alone(size: [f32; 2], window: (f32, f32), side: Side, words: &'static str) -> Runtime<Alone> {
    let mut tour = TourState::default();
    tour.start();
    let state = Alone {
        tour,
        size,
        side,
        words,
    };
    let mut rt = Runtime::new(state, alone_view, window, Env::new(false, 1.0));
    rest(&mut rt);
    rt
}

fn rest(rt: &mut Runtime<Alone>) {
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn gdt_j7_the_card_fits_whatever_the_target_and_the_words_are() {
    let long: &'static str = Box::leak(
        "This is a sentence of many words. "
            .repeat(40)
            .into_boxed_str(),
    );
    let sides = [Side::Top, Side::Bottom, Side::Left, Side::Right];
    for window in [(800.0, 600.0), (360.0, 640.0), (640.0, 360.0)] {
        for size in [
            [200.0, 900.0],
            [360.0, 600.0],
            [120.0, 40.0],
            [2_000.0, 2_000.0],
        ] {
            for side in sides {
                for words in ["Short.", long] {
                    let mut rt = alone(size, window, side, words);
                    let what = format!("{window:?} {size:?} {side:?} {}", words.len());
                    for step in 0..2 {
                        let all = rt.elements();
                        let rect = |key: &str| {
                            let found = all.iter().find(|e| e.key.as_deref() == Some(key));
                            found.unwrap().rect
                        };
                        let room = [0.0, 0.0, window.0, window.1];
                        assert!(
                            inside(rect("tour/card"), room),
                            "{what} {:?}",
                            rect("tour/card")
                        );
                        assert!(inside(rect("tour/next"), rect("tour/card")), "{what}");
                        assert!(
                            rect("tour/words")[3] >= 40.0,
                            "{what} {:?}",
                            rect("tour/words")
                        );
                        if step == 0 {
                            rt.click("tour/next");
                            rest(&mut rt);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn gdt_j7_long_words_scroll_with_the_keyboard() {
    let long: &'static str = Box::leak(
        "This is a sentence of many words. "
            .repeat(40)
            .into_boxed_str(),
    );
    let mut rt = alone([120.0, 40.0], (360.0, 480.0), Side::Bottom, long);
    let mods = Mods::default();
    rt.key(KeyEvent {
        key: Key::PageDown,
        mods,
    });
    rest(&mut rt);
    assert!(rt.scroll_offset_f64("tour/words").unwrap().1 > 100.0);
}

#[test]
fn gdt_j1_back_on_the_first_step_the_focus_leads_on() {
    let mut rt = start(app());
    begin(&mut rt);
    press(&mut rt, Key::Enter);
    rt.update(|_, tx| tx.focus("tour/back", true));
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.tour.step(), Some(0));
    assert_eq!(focused(&rt).as_deref(), Some("tour/next"));
}

#[test]
fn gdt_j6_a_long_button_of_a_task_stays_in_a_narrow_window() {
    let mut app = app();
    app.size = (360.0, 640.0);
    app.tasks[1].action = "A very long text for the button of this one task here".into();
    let rt = start(app);
    let [x, _, w, _] = rect(&rt, "list/task/two/begin");
    let [lx, _, lw, _] = rect(&rt, "list");
    assert!(x + w <= lx + lw, "{x} {w}");
}
