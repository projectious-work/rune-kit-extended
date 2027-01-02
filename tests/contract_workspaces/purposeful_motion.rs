//! `purposeful-motion@v1`: four movements that answer a question of the user.

use rune_kit_extended::rune::{Cx, Easing, El, Key, Runtime, col, el, row, text};
use rune_kit_extended::view::patterns::Motion;
use rune_kit_extended::view::tokens::{Density, Design, MotionRoles};

use crate::helpers::{self, middle, window};
use crate::support;

const SIZE: (f32, f32) = (800.0, 600.0);
const FRAME: f64 = 1.0 / 60.0;
/// The height of the folded line.
const HEIGHT: f32 = 200.0;

struct Host {
    notice: bool,
    open: bool,
    order: [&'static str; 3],
    content: &'static str,
    design: Design,
    pressed: Vec<&'static str>,
}

fn design() -> Design {
    helpers::kit().ext::<Design>().into_owned()
}

/// Every duration is the same.
fn all(seconds: f32) -> Design {
    let mut design = design();
    design.motion = MotionRoles {
        expand: seconds,
        micro: seconds,
        page: seconds,
        standard: seconds,
        ..design.motion
    };
    design
}

fn button(key: &'static str) -> El {
    el().key(key)
        .role("button")
        .label(format!("Press {key}"))
        .size(100.0, 40.0)
        .on_press(move |s: &mut Host| s.pressed.push(key))
}

/// Four columns, so that no movement moves what belongs to another one.
fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let kit = helpers::kit().with_ext(s.design.clone());
    let motion = Motion::of(&kit);
    let column = || col().w(200.0).h(600.0);
    let notice = s.notice.then(|| motion.appear(button("notice")));
    let line = motion.unfold(col().h(HEIGHT).w(200.0).child(button("line")), s.open);
    let entries = s.order.map(|name| {
        motion.travel(
            el().key(name)
                .role("listitem")
                .label(name)
                .size(150.0, 50.0),
        )
    });
    let content = el()
        .key(s.content)
        .role("group")
        .label(s.content)
        .size(150.0, 100.0)
        .child(text(s.content));
    row()
        .child(column().child(el().h(100.0)).children(notice))
        .child(
            column()
                .child(line)
                .child(el().key("below").size(50.0, 10.0)),
        )
        .child(column().children(entries))
        .child(column().child(motion.swap(content)))
}

fn host(design: Design) -> Host {
    Host {
        notice: false,
        open: false,
        order: ["a", "b", "c"],
        content: "first",
        design,
        pressed: Vec::new(),
    }
}

fn shown(design: Design) -> Runtime<Host> {
    window(host(design), view, SIZE)
}

/// Where an element stands from top to bottom, and how much of it is seen; also while it leaves.
fn of(rt: &Runtime<Host>, key: &str) -> Option<([f32; 4], f32)> {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.map(|e| (e.rect, e.opacity))
}

fn top(rt: &Runtime<Host>, key: &str) -> f32 {
    of(rt, key)
        .unwrap_or_else(|| panic!("{key} is not there"))
        .0[1]
}

/// Draws the changed state again and gives what an element does in the next frames.
fn film(rt: &mut Runtime<Host>, key: &str, frames: usize) -> Vec<([f32; 4], f32)> {
    rt.invalidate();
    let mut out = Vec::new();
    for _ in 0..frames {
        rt.frame(FRAME);
        out.extend(of(rt, key));
    }
    out
}

/// The frames that a movement of so many seconds may take, and two more for its begin and end.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn frames(seconds: f32) -> usize {
    (f64::from(seconds) / FRAME).ceil() as usize + 2
}

fn tops(film: &[([f32; 4], f32)]) -> Vec<f32> {
    film.iter().map(|(place, _)| place[1]).collect()
}

/// `MOT-001`, `MOT-002`, `MOT-004`, J1.1: what appears rises by `space.related` while it fades in,
/// within `standard`, and its button works at once.
#[test]
fn mot001_what_appears_rises_and_fades_in() {
    let mut rt = shown(all(0.3));
    rt.state.notice = true;
    rt.invalidate();
    rt.frame(FRAME);
    let (x, y) = middle(of(&rt, "notice").unwrap().0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    assert_eq!(rt.state.pressed, ["notice"]);
    let mut rt = shown(all(0.3));
    rt.state.notice = true;
    let film = film(&mut rt, "notice", frames(0.3));
    support::settle(&mut rt);
    let (rest, seen) = of(&rt, "notice").unwrap();
    assert!((seen - 1.0).abs() < 0.001);
    assert!(
        film.iter()
            .any(|(place, seen)| place[1] > rest[1] + 0.5 && *seen < 0.95)
    );
    let most = tops(&film).into_iter().fold(0.0, f32::max) - rest[1];
    let related = design().spacing().related;
    assert!(
        most <= related + 0.5 && most > related * 0.5,
        "{most} of {related}"
    );
    let (last, seen) = film.last().unwrap();
    assert!(
        (last[1] - rest[1]).abs() < 0.1 && *seen > 0.999,
        "it is not done"
    );
}

/// `MOT-001`, `MOT-004`: leaving is a fade only, and what leaves accepts no input.
#[test]
fn mot001_what_leaves_fades_in_its_place() {
    let mut state = host(all(0.3));
    state.notice = true;
    let mut rt = window(state, view, SIZE);
    let (rest, _) = of(&rt, "notice").unwrap();
    rt.state.notice = false;
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(FRAME);
        if let Some((place, _)) = of(&rt, "notice") {
            assert!((place[1] - rest[1]).abs() < 0.1, "it moves while it leaves");
        }
    }
    let (_, seen) = of(&rt, "notice").expect("it is still leaving");
    assert!(seen < 1.0 && seen > 0.0, "{seen}");
    let (x, y) = middle(rest);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    assert!(rt.state.pressed.is_empty());
    for _ in 0..frames(0.3) {
        rt.frame(FRAME);
    }
    assert!(of(&rt, "notice").is_none());
}

/// `MOT-001`, `MOT-005`, J1.2: what unfolds grows step by step; closed halfway it shrinks from
/// there and never jumps.
#[test]
fn mot005_a_reversed_movement_goes_on_from_where_it_is() {
    let mut rt = shown(all(0.4));
    assert!(top(&rt, "below").abs() < 0.5);
    rt.state.open = true;
    let mut all = tops(&film(&mut rt, "below", 8));
    assert!(
        all.windows(2).all(|pair| pair[1] >= pair[0] - 0.1),
        "{all:?}"
    );
    let halfway = *all.last().unwrap();
    assert!(halfway > 1.0 && halfway < HEIGHT - 1.0, "{halfway}");
    rt.state.open = false;
    let back = tops(&film(&mut rt, "below", frames(0.4)));
    assert!(
        back.windows(2).all(|pair| pair[1] <= pair[0] + 0.1),
        "{back:?}"
    );
    assert!(back.last().unwrap().abs() < 0.5, "{back:?}");
    all.extend(back);
    for pair in all.windows(2) {
        // Of 24 frames none may cover a quarter of the way.
        assert!(
            (pair[1] - pair[0]).abs() < HEIGHT / 4.0,
            "a jump in {all:?}"
        );
    }
    rt.state.open = true;
    let whole = tops(&film(&mut rt, "below", frames(0.4)));
    assert!((whole.last().unwrap() - HEIGHT).abs() < 0.5, "{whole:?}");
}

/// `MOT-008`, J1.2: what is folded is out of reach from the moment it begins to close.
#[test]
fn mot008_what_is_folded_is_out_of_reach() {
    let mut state = host(all(0.4));
    state.open = true;
    let mut rt = window(state, view, SIZE);
    support::click(&mut rt, "line");
    assert!(support::has(&mut rt, "Press line"));
    let (x, y) = middle(of(&rt, "line").unwrap().0);
    rt.state.open = false;
    rt.invalidate();
    rt.frame(FRAME);
    assert!(top(&rt, "below") > 100.0, "it has only begun to close");
    assert!(!support::has(&mut rt, "Press line"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    assert_eq!(rt.state.pressed, ["line"]);
    for _ in 0..6 {
        rt.key(rune_kit_extended::rune::KeyEvent {
            key: Key::Tab,
            mods: rune_kit_extended::rune::Mods::default(),
        });
        rt.frame(FRAME / 10.0);
        assert_ne!(support::focused(&rt), "line");
    }
    support::settle(&mut rt);
    assert!(!support::has(&mut rt, "Press line"));
    for _ in 0..6 {
        support::press(&mut rt, Key::Tab);
        assert_ne!(support::focused(&rt), "line");
    }
}

/// `MOT-001`, J1.3: an entry of a list whose order changes passes between its two places.
#[test]
fn mot001_an_entry_travels_to_its_new_place() {
    let mut rt = shown(all(0.3));
    let (first, last) = (top(&rt, "a"), top(&rt, "c"));
    rt.state.order = ["c", "b", "a"];
    let way = tops(&film(&mut rt, "a", frames(0.3)));
    assert!(
        way.iter().any(|y| *y > first + 1.0 && *y < last - 1.0),
        "{way:?}"
    );
    assert!((way.last().unwrap() - last).abs() < 0.5, "{way:?}");
}

/// `MOT-001`, J1.4: another content fades in and stays in its place.
#[test]
fn mot001_another_content_stays_in_its_place() {
    let mut rt = shown(all(0.3));
    let (rest, _) = of(&rt, "first").unwrap();
    rt.state.content = "second";
    let film = film(&mut rt, "second", frames(0.3));
    support::settle(&mut rt);
    assert!(helpers::same_place(of(&rt, "second").unwrap().0, rest));
    assert!(
        film.iter().any(|(_, seen)| *seen < 0.95),
        "it does not fade in"
    );
    // While the old content leaves, the new one may stand where the host lays it out; it does not
    // move there step by step.
    let places = tops(&film);
    assert!(
        places.iter().all(|y| (y - rest[1]).abs() < 0.5),
        "{places:?}"
    );
}

/// `MOT-002`: the curves are those of the theme. A curve that begins slowly and one that begins
/// quickly give other pictures of the same movement: `enter` and `leave`, as the catalog names them.
#[test]
fn mot002_curves_come_from_the_theme() {
    type Change = fn(&mut Host);
    // What moves, what is seen of it, whether it moves by `leave`, and the state before and after.
    let ways: [(&str, bool, Change, Change); 6] = [
        ("notice", false, |_| {}, |s| s.notice = true),
        ("notice", true, |s| s.notice = true, |s| s.notice = false),
        ("below", false, |_| {}, |s| s.open = true),
        ("below", true, |s| s.open = true, |s| s.open = false),
        ("a", false, |_| {}, |s| s.order = ["c", "b", "a"]),
        ("second", false, |_| {}, |s| s.content = "second"),
    ];
    for (key, leaves, before, after) in ways {
        let run = |curve: Easing| {
            let mut design = all(0.4);
            if leaves {
                design.motion.leave = curve;
            } else {
                design.motion.enter = curve;
            }
            let mut state = host(design);
            before(&mut state);
            let mut rt = window(state, view, SIZE);
            after(&mut rt.state);
            film(&mut rt, key, 20)
        };
        let (slow, quick) = (run(Easing::EASE_IN), run(Easing::EASE_OUT));
        let differ = slow
            .iter()
            .zip(&quick)
            .any(|((one, seen), (other, shown))| {
                (one[1] - other[1]).abs() > 1.0 || (seen - shown).abs() > 0.1
            });
        assert!(differ, "{key}, leaving {leaves}: {slow:?} and {quick:?}");
    }
}

/// `MOT-003`, J2.1: with reduced motion no place and no height lies between start and end.
#[test]
fn mot003_reduced_motion_has_no_steps() {
    let run = |key: &str, change: fn(&mut Host)| {
        let mut rt = shown(all(0.4));
        rt.set_system_reduced_motion(true);
        support::settle(&mut rt);
        let start = of(&rt, key).map(|(place, _)| place);
        change(&mut rt.state);
        let film = film(&mut rt, key, 30);
        support::settle(&mut rt);
        let end = of(&rt, key).expect("the element is there").0;
        for (place, _) in film {
            let rests = helpers::same_place(place, end)
                || start.is_some_and(|start| helpers::same_place(place, start));
            assert!(rests, "{key} is at {place:?} on its way to {end:?}");
        }
    };
    run("notice", |s| s.notice = true);
    run("below", |s| s.open = true);
    run("a", |s| s.order = ["c", "b", "a"]);
    run("second", |s| s.content = "second");
}

/// Whether everything rests after so many seconds.
fn rests_after(design: Design, seconds: f32) -> bool {
    let mut rt = shown(design);
    rt.state.notice = true;
    rt.state.open = true;
    rt.state.order = ["c", "b", "a"];
    rt.state.content = "second";
    rt.invalidate();
    for _ in 0..frames(seconds) {
        rt.frame(FRAME);
    }
    let keys = ["notice", "below", "a", "c", "second"];
    let now = keys.map(|key| of(&rt, key).unwrap());
    let left = of(&rt, "first").is_none();
    for _ in 0..40 {
        rt.frame(FRAME);
    }
    let end = keys.map(|key| of(&rt, key).unwrap());
    let same = now
        .iter()
        .zip(&end)
        .all(|(one, other)| helpers::same_place(one.0, other.0) && (one.1 - other.1).abs() < 0.01);
    left && same
}

/// `MOT-002`, J2.2: the durations are those of the theme, and none is longer than its `page`.
#[test]
fn mot002_durations_come_from_the_theme() {
    assert!(rests_after(all(0.05), 0.05));
    assert!(
        !rests_after(all(0.4), 0.05),
        "a slow theme is as fast as a quick one"
    );
    let mut long = all(9.0);
    long.motion.page = 0.2;
    assert!(rests_after(long, 0.2));
}

/// Quality of `MOT-002`: in the neutral look no movement takes more than 0.4 seconds.
#[test]
fn mot002_the_neutral_look_is_quick() {
    assert!(design().motion.page <= 0.4);
    assert!(rests_after(design(), 0.4));
}

/// `MOT-002`, J2.2: distances follow the density of the design layer.
#[test]
fn mot002_distances_follow_the_density() {
    let rise = |density| {
        let design = all(0.3).with_density(density);
        let wanted = design.spacing().related;
        let mut rt = shown(design);
        rt.state.notice = true;
        let film = film(&mut rt, "notice", 3);
        support::settle(&mut rt);
        (film[0].0[1] - top(&rt, "notice"), wanted)
    };
    let (compact, comfortable) = (rise(Density::Compact), rise(Density::Comfortable));
    assert!(
        compact.1 < comfortable.1,
        "the densities differ in this distance"
    );
    assert!(compact.0 < comfortable.0, "{compact:?} {comfortable:?}");
}

/// `MOT-006`, J2.3: nothing moves on the first frame of a window, and nothing without a change.
#[test]
fn mot006_nothing_moves_without_a_change() {
    let mut state = host(all(0.4));
    state.notice = true;
    state.open = true;
    let env = rune_kit_extended::rune::Env::new(false, 1.0);
    let mut rt = Runtime::new(state, view, SIZE, env);
    rt.frame(FRAME);
    let keys = ["notice", "below", "a", "b", "c", "first"];
    let start = keys.map(|key| of(&rt, key).unwrap());
    assert!((top(&rt, "below") - HEIGHT).abs() < 0.5);
    for _ in 0..90 {
        rt.frame(FRAME);
        for (key, before) in keys.iter().zip(&start) {
            let now = of(&rt, key).unwrap();
            assert!(helpers::same_place(now.0, before.0), "{key} moves");
            assert!((now.1 - before.1).abs() < 0.001, "{key} fades");
        }
    }
}

/// `MOT-007`: the movements change no key, role or name.
#[test]
fn mot007_key_role_and_name_stay() {
    let mut state = host(design());
    state.notice = true;
    state.open = true;
    let mut rt = window(state, view, SIZE);
    for (key, role, name) in [
        ("notice", "button", "Press notice"),
        ("line", "button", "Press line"),
        ("a", "list-item", "a"),
        ("first", "group", "first"),
    ] {
        let node = helpers::by_key(&mut rt, key);
        assert_eq!((&node["role"], &node["name"]), (&role.into(), &name.into()));
    }
}
