//! The movements of `purposeful-motion@v1`, without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, el, text};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::patterns::Motion;
use rune_kit_extended::view::tokens::{Density, Design};

const STEP: f64 = 1.0 / 60.0;

struct App {
    kit: Kit,
    notice: bool,
    open: bool,
    order: Vec<&'static str>,
    content: &'static str,
    pressed: usize,
}

fn button(kit: &Kit, key: &str) -> El {
    Button::new("Go")
        .on_press(|a: &mut App| a.pressed += 1)
        .build(kit)
        .key(key.to_owned())
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let motion = Motion::of(&app.kit);
    let notice = app.notice.then(|| {
        let body = col().key("notice").h(40.0).child(button(&app.kit, "act"));
        motion.appear(body)
    });
    let details = col()
        .child(el().h(60.0))
        .child(button(&app.kit, "inner"))
        .key("details");
    let list = app
        .order
        .iter()
        .map(|name| motion.travel(col().key(*name).h(30.0).child(text(*name))));
    col()
        .w(400.0)
        .child(col().key("list").children(list))
        .child(motion.unfold(details, app.open))
        .child(motion.swap(col().key(app.content).h(20.0).child(text(app.content))))
        .children(notice)
}

fn run(kit: Kit, open: bool, reduced: bool) -> Runtime<App> {
    let app = App {
        kit,
        // A window that starts open holds the notice from its first frame too.
        notice: open,
        open,
        order: vec!["a", "b", "c"],
        content: "one",
        pressed: 0,
    };
    let mut rt = Runtime::new(app, view, (400.0, 400.0), Env::new(false, 1.0));
    rt.set_system_reduced_motion(reduced);
    rt.frame(STEP);
    rt
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key).unwrap().0
}

/// The height or place of an element in each frame of half a second.
fn track(rt: &mut Runtime<App>, key: &str, lane: usize) -> Vec<f32> {
    (0..30)
        .map(|_| {
            rt.frame(STEP);
            rect(rt, key)[lane]
        })
        .collect()
}

/// How many values lie clearly between the first and the last place.
fn between(values: &[f32], from: f32, to: f32) -> usize {
    let (low, high) = (from.min(to) + 0.5, from.max(to) - 0.5);
    values.iter().filter(|v| (low..high).contains(*v)).count()
}

/// Changes the state and gives the places of an element in the half second after it.
fn change(rt: &mut Runtime<App>, key: &str, lane: usize, f: fn(&mut App)) -> Vec<f32> {
    f(&mut rt.state);
    rt.invalidate();
    track(rt, key, lane)
}

fn focusable(rt: &Runtime<App>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.path.contains(key) && e.focusable && !e.inert)
}

fn press_tab_and_enter(rt: &mut Runtime<App>, times: usize) {
    for _ in 0..times {
        for key in [Key::Tab, Key::Enter] {
            rt.key(KeyEvent {
                key,
                mods: Mods::default(),
            });
            rt.frame(STEP);
        }
    }
}

#[test]
fn mot001_004_appear_rises_and_takes_input_at_once() {
    let mut rt = run(Kit::neutral(false), false, false);
    rt.state.notice = true;
    rt.invalidate();
    rt.frame(STEP);
    rt.frame(STEP);
    let (start, pale) = rt.presented("notice").unwrap();
    assert!(pale < 0.9, "it starts pale: {pale}");
    let places = track(&mut rt, "notice", 1);
    let (end, full) = rt.presented("notice").unwrap();
    assert!(start[1] > end[1] + 0.5, "{start:?} {end:?}");
    assert!(between(&places, start[1], end[1]) > 2, "{places:?}");
    assert!(full > 0.99);

    // A click lets the test runtime come to rest, so it needs a run of its own.
    let mut rt = run(Kit::neutral(false), false, false);
    rt.state.notice = true;
    rt.invalidate();
    rt.frame(STEP);
    assert!(rt.presented("notice").unwrap().1 < 0.9);
    rt.click("act");
    assert_eq!(rt.state.pressed, 1, "the button works while it appears");
}

#[test]
fn mot001_005_008_unfold_grows_turns_round_and_is_out_of_reach() {
    let mut rt = run(Kit::neutral(false), false, false);
    assert!(!focusable(&rt, "inner"));
    let opening = change(&mut rt, "details", 3, |a| a.open = true);
    let full = *opening.last().unwrap();
    assert!(
        full > 60.0 && between(&opening, 0.0, full) > 5,
        "{opening:?}"
    );
    assert!(focusable(&rt, "inner"));

    rt.state.open = false;
    rt.invalidate();
    for _ in 0..8 {
        rt.frame(STEP);
    }
    let half = rect(&rt, "details")[3];
    assert!(half > 0.5 && half < full - 0.5, "{half}");
    assert!(
        !focusable(&rt, "inner"),
        "it is out of reach while it closes"
    );
    press_tab_and_enter(&mut rt, 3);
    assert_eq!(rt.state.pressed, 0);
    let before = rect(&rt, "details")[3];
    let again = change(&mut rt, "details", 3, |a| a.open = true);
    assert!((again[0] - before).abs() < full / 4.0, "{before} {again:?}");
}

#[test]
fn mot001_travel_passes_between_and_swap_keeps_its_place() {
    let mut rt = run(Kit::neutral(false), false, false);
    let from = rect(&rt, "a")[1];
    let way = change(&mut rt, "a", 1, |a| a.order.rotate_left(1));
    let to = *way.last().unwrap();
    assert!(to > from + 50.0 && between(&way, from, to) > 3, "{way:?}");
    let place = rect(&rt, "one")[1];
    let still = change(&mut rt, "two", 1, |a| a.content = "two");
    assert!(still.iter().all(|y| (y - place).abs() < 0.5), "{still:?}");
}

#[test]
fn mot003_reduced_motion_has_no_steps_of_place_or_size() {
    let mut rt = run(Kit::neutral(false), false, true);
    let opening = change(&mut rt, "details", 3, |a| a.open = true);
    let full = *opening.last().unwrap();
    assert_eq!(between(&opening, 0.0, full), 0, "{opening:?}");
    let from = rect(&rt, "a")[1];
    let way = change(&mut rt, "a", 1, |a| a.order.rotate_left(1));
    assert_eq!(between(&way, from, *way.last().unwrap()), 0, "{way:?}");
    let rise = change(&mut rt, "notice", 1, |a| a.notice = true);
    let last = *rise.last().unwrap();
    assert!(rise.iter().all(|y| (y - last).abs() < 0.5), "{rise:?}");
}

#[test]
fn mot002_006_the_theme_sets_the_speed_and_nothing_moves_by_itself() {
    let kit = Kit::neutral(false);
    let mut design = kit.ext::<Design>().into_owned();
    design.motion.standard = 0.05;
    design.motion.expand = 0.05;
    let mut rt = run(kit.with_ext(design), true, false);
    let (place, full) = rt.presented("notice").unwrap();
    let rest = track(&mut rt, "notice", 1);
    assert!(full > 0.99 && rest.iter().all(|y| (y - place[1]).abs() < 0.01));
    let still = track(&mut rt, "details", 3);
    assert!(
        still.iter().all(|h| (h - still[0]).abs() < 0.01),
        "{still:?}"
    );
    let closing = change(&mut rt, "details", 3, |a| a.open = false);
    assert!(closing[5..].iter().all(|h| *h < 0.5), "{closing:?}");
}

#[test]
fn mot002_the_density_sets_the_way_and_page_is_the_longest() {
    let start = |density| {
        let kit = Kit::neutral(false);
        let design = kit.ext::<Design>().into_owned().with_density(density);
        let mut rt = run(kit.with_ext(design), false, false);
        let places = change(&mut rt, "notice", 1, |a| a.notice = true);
        places[0] - places.last().unwrap()
    };
    let (tight, wide) = (start(Density::Compact), start(Density::Comfortable));
    assert!(wide > tight + 0.5 && tight > 0.5, "{tight} {wide}");

    let kit = Kit::neutral(false);
    let mut design = kit.ext::<Design>().into_owned();
    design.motion.expand = 5.0;
    design.motion.page = 0.1;
    let mut rt = run(kit.with_ext(design), false, false);
    let opening = change(&mut rt, "details", 3, |a| a.open = true);
    let full = *opening.last().unwrap();
    assert!(
        full > 60.0 && between(&opening[8..], 0.0, full) == 0,
        "{opening:?}"
    );
}

#[test]
fn mot007_the_element_keeps_key_role_and_name() {
    fn all(_: &(), _: &mut Cx<()>) -> El {
        let motion = Motion::of(&Kit::neutral(false));
        let made = |key: &str| el().key(key.to_owned()).w(9.0).h(9.0).label("Name");
        col().children([
            made("plain"),
            motion.appear(made("appear")),
            motion.swap(made("swap")),
            motion.travel(made("travel")),
            motion.unfold(made("unfold"), true),
        ])
    }
    let mut rt = Runtime::new((), all, (400.0, 400.0), Env::new(false, 1.0));
    rt.frame(STEP);
    let found = rt.elements();
    let of = |key: &str| {
        let e = found
            .iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap();
        (e.role, e.accessible_name.clone(), e.label.clone())
    };
    for key in ["appear", "swap", "travel", "unfold"] {
        assert_eq!(of(key), of("plain"), "{key}");
    }
}
