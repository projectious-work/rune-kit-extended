//! `scene-views@v1`: what a user does in the two views, with pointer, keys and fingers.

use rune_kit_extended::rune::{Key, KeyEvent, Mods, Runtime, TouchPhase};
use rune_kit_extended_scene::flat::{Figure, Object2, Scene2};
use rune_kit_extended_scene::solid::{Camera3, Direction, Mesh, Object3, Scene3};
use rune_kit_extended_scene::{SceneEvent, SceneMessages, Stage};

use crate::host::{
    Host, canvas, chosen2, chosen3, drag, focus, focus_is_in, id, in_window, list, open,
    open_without_gpu, page2, press_at, shift, shows, size_of, spot2, spot3, texts, texts_in, view2,
    view3, wheel,
};
use crate::support::{press, rect, settle, swipe, tap};

const SIZE: (f32, f32) = (900.0, 600.0);
const NARROW: (f32, f32) = (390.0, 700.0);

/// A desk in the middle, a lamp to its right, both on a floor that is scenery.
pub fn plan() -> Scene2 {
    let round = Figure::Circle { radius: 2.0 };
    let floor = Figure::Box {
        width: 60.0,
        height: 40.0,
        corner: 0.0,
    };
    Scene2::new(vec![
        Object2::new(id("floor"), "Floor", floor)
            .scenery()
            .layer(-1),
        Object2::new(id("desk"), "Desk", round.clone())
            .state("Free")
            .movable()
            .labelled(),
        Object2::new(id("lamp"), "Lamp", round)
            .at([8.0, 0.0])
            .state("Broken")
            .labelled(),
    ])
    .unwrap()
}

/// The same in space: two cubes on a floor.
pub fn hall() -> Scene3 {
    let cube = || Mesh::cuboid([2.0, 2.0, 2.0]).unwrap();
    Scene3::new(vec![
        Object3::new(
            id("floor"),
            "Floor",
            Mesh::cuboid([20.0, 0.2, 20.0]).unwrap(),
        )
        .at([0.0, -0.1, 0.0])
        .scenery(),
        Object3::new(id("desk"), "Desk", cube())
            .at([-3.0, 1.0, 0.0])
            .state("Free")
            .movable()
            .labelled(),
        Object3::new(id("lamp"), "Lamp", cube())
            .at([3.0, 1.0, 0.0])
            .state("Broken")
            .labelled(),
    ])
    .unwrap()
}

pub fn from_corner() -> Camera3 {
    let mut camera = Camera3 {
        target: [0.0, 1.0, 0.0],
        distance: 25.0,
        ..Camera3::default()
    };
    camera.look(Direction::Corner);
    camera
}

pub fn in_hall() -> Host {
    let mut host = Host::solid(hall());
    host.solid_state.set_camera(from_corner());
    host
}

fn flat() -> Runtime<Host> {
    open(Host::flat(plan()), view2, SIZE)
}

fn solid() -> Runtime<Host> {
    open(in_hall(), view3, SIZE)
}

/// `SCV-030`, J1.1: pressing an object of the plan chooses it and reports place and part.
#[test]
fn scv030_pressing_an_object_of_the_plan_chooses_it() {
    let mut rt = flat();
    let at = spot2(&rt, [8.5, 0.5]);
    press_at(&mut rt, at);
    assert_eq!(chosen2(&rt), ["lamp"]);
    let events = &rt.state.flat_events;
    assert!(
        events
            .iter()
            .any(|e| matches!(e, SceneEvent::Selected(ids) if ids.len() == 1))
    );
    let pressed = events.iter().find_map(|event| match event {
        SceneEvent::Pressed { id, at, .. } => Some((id.as_str().to_owned(), *at)),
        _ => None,
    });
    let (name, place) = pressed.expect("the press is reported");
    assert_eq!(name, "lamp");
    assert!((place[0] - 8.5).abs() < 0.1 && (place[1] - 0.5).abs() < 0.1);
}

/// `SCV-030`, J1.1: the same in space. Place and part are those where the ray meets the body.
#[test]
fn scv030_pressing_an_object_of_the_hall_chooses_it() {
    let mut rt = solid();
    let (x, y) = spot3(&rt, [3.0, 1.0, 0.0]);
    let (x, y) = (x.round(), y.round());
    press_at(&mut rt, (x, y));
    assert_eq!(chosen3(&rt), ["lamp"]);

    let (key, size) = (canvas(), size_of(&rt, &canvas()));
    let corner = rect(&rt, &key);
    let ray = rt
        .state
        .solid_state
        .camera()
        .ray([x - corner[0], y - corner[1]], size);
    let hit = rt.state.solid.pick(ray, None).expect("the ray meets it");
    let pressed = rt
        .state
        .solid_events
        .iter()
        .find_map(|event| match event {
            SceneEvent::Pressed { id, at, part } => Some((id.as_str(), *at, *part)),
            _ => None,
        })
        .expect("the press is reported");
    assert_eq!((pressed.0, pressed.2), ("lamp", hit.part));
    assert!((0..3).all(|axis| (pressed.1[axis] - hit.at[axis]).abs() < 0.05));
}

/// `SCV-030`: with Shift an object is added, and with Shift again it is taken out.
#[test]
fn scv030_shift_adds_and_removes() {
    let mut rt = flat();
    let (desk, lamp) = (spot2(&rt, [0.5, 0.5]), spot2(&rt, [8.5, 0.5]));
    press_at(&mut rt, desk);
    shift(&mut rt, true);
    press_at(&mut rt, lamp);
    assert_eq!(chosen2(&rt), ["desk", "lamp"]);
    press_at(&mut rt, desk);
    assert_eq!(chosen2(&rt), ["lamp"]);
    shift(&mut rt, false);
    press_at(&mut rt, desk);
    assert_eq!(chosen2(&rt), ["desk"]);

    let mut rt = solid();
    let desk = spot3(&rt, [-3.0, 1.0, 0.0]);
    let lamp = spot3(&rt, [3.0, 1.0, 0.0]);
    press_at(&mut rt, desk);
    shift(&mut rt, true);
    press_at(&mut rt, lamp);
    assert_eq!(chosen3(&rt), ["desk", "lamp"]);
    press_at(&mut rt, desk);
    assert_eq!(chosen3(&rt), ["lamp"]);
}

/// `SCV-030`: the floor is scenery; a press on it chooses nothing.
#[test]
fn scv030_scenery_is_not_chosen() {
    let mut rt = flat();
    let floor = spot2(&rt, [0.0, 9.0]);
    press_at(&mut rt, floor);
    assert!(chosen2(&rt).is_empty());

    let mut rt = solid();
    let floor = spot3(&rt, [0.0, 0.0, 6.0]);
    press_at(&mut rt, floor);
    assert!(chosen3(&rt).is_empty());
}

/// `SCV-031`, `SCV-010`, J1.1: dragging beside an object moves the plan with the pointer and chooses
/// nothing. A press that shakes by one point still chooses.
#[test]
fn scv031_dragging_moves_the_look_of_the_plan() {
    let mut rt = flat();
    let before = spot2(&rt, [0.0, 0.0]);
    let from = spot2(&rt, [0.0, 9.0]);
    drag(&mut rt, from, (from.0 + 60.0, from.1 - 40.0));
    let after = spot2(&rt, [0.0, 0.0]);
    assert!(
        (after.0 - before.0 - 60.0).abs() < 1.0 && (after.1 - before.1 + 40.0).abs() < 1.0,
        "{before:?} {after:?}"
    );
    assert!(chosen2(&rt).is_empty());

    // The lamp cannot be moved: dragging from it moves the look too.
    let lamp = spot2(&rt, [8.0, 0.0]);
    drag(&mut rt, lamp, (lamp.0 - 60.0, lamp.1));
    assert!((spot2(&rt, [0.0, 0.0]).0 - after.0 + 60.0).abs() < 1.0);
    assert!(chosen2(&rt).is_empty());

    let lamp = spot2(&rt, [8.0, 0.0]);
    rt.pointer_move(lamp.0, lamp.1);
    rt.pointer_down(lamp.0, lamp.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(lamp.0 + 1.0, lamp.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(lamp.0 + 1.0, lamp.1);
    settle(&mut rt);
    assert_eq!(chosen2(&rt), ["lamp"]);
}

/// `SCV-031`, J1.1: in space dragging turns around the middle and chooses nothing.
#[test]
fn scv031_dragging_turns_the_hall() {
    let mut rt = solid();
    let before = rt.state.solid_state.camera();
    let lamp = spot3(&rt, [3.0, 1.0, 0.0]);
    drag(&mut rt, lamp, (lamp.0 + 90.0, lamp.1));
    let after = rt.state.solid_state.camera();
    assert!(
        (after.around - before.around).abs() > 0.01,
        "{before:?} {after:?}"
    );
    assert_eq!(after.target, before.target);
    assert!(chosen3(&rt).is_empty());
}

fn open_list(host: &mut Host) {
    host.flat_state.open_list(true);
    host.solid_state.open_list(true);
}

/// `SCV-032`, J2.1: the list names every object that can be chosen with its state, and no scenery.
#[test]
fn scv032_the_list_names_every_object_with_its_state() {
    let (mut flat, mut solid) = (Host::flat(plan()), in_hall());
    open_list(&mut flat);
    open_list(&mut solid);
    for rt in [open(flat, view2, SIZE), open(solid, view3, SIZE)] {
        let lines = texts_in(&rt, &list());
        let place = |words: &str| {
            let found = lines.iter().find(|(text, _)| text.contains(words));
            found.unwrap_or_else(|| panic!("{words} in {lines:?}")).1[1]
        };
        // A state stands nearer to its own name than to the other one.
        let (desk, lamp) = (place("Desk"), place("Lamp"));
        let (free, broken) = (place("Free"), place("Broken"));
        assert!((free - desk).abs() < (free - lamp).abs(), "{lines:?}");
        assert!((broken - lamp).abs() < (broken - desk).abs(), "{lines:?}");
        assert!(!lines.iter().any(|(text, _)| text.contains("Floor")));
    }
}

/// `SCV-032` with `VHI-034`, J2.1: the list is one stop of Tab; Up, Down, Home and End choose and
/// stop at the ends.
#[test]
fn scv032_the_list_is_used_by_keys() {
    let disc =
        |name: &str, x| Object2::new(id(name), name, Figure::Circle { radius: 1.0 }).at([x, 0.0]);
    let scene = Scene2::new(vec![disc("a", 0.0), disc("b", 4.0), disc("c", 8.0)]).unwrap();
    let mut host = Host::flat(scene);
    host.flat_state.open_list(true);
    let mut rt = open(host, view2, SIZE);
    focus(&mut rt, &list());

    press(&mut rt, Key::Home);
    let mut seen = vec![chosen2(&rt)];
    press(&mut rt, Key::Up);
    assert_eq!(chosen2(&rt), seen[0], "Up stops at the first line");
    for _ in 0..2 {
        press(&mut rt, Key::Down);
        seen.push(chosen2(&rt));
    }
    press(&mut rt, Key::Down);
    assert_eq!(chosen2(&rt), seen[2], "Down stops at the last line");
    press(&mut rt, Key::Home);
    assert_eq!(chosen2(&rt), seen[0]);
    press(&mut rt, Key::End);
    assert_eq!(chosen2(&rt), seen[2]);
    press(&mut rt, Key::Up);
    assert_eq!(chosen2(&rt), seen[1]);

    let mut all: Vec<String> = seen.concat();
    all.sort();
    assert_eq!(all, ["a", "b", "c"]);
    assert!(focus_is_in(&rt, &list()));
    press(&mut rt, Key::Tab);
    assert!(!focus_is_in(&rt, &list()), "one stop of the Tab key");
}

/// J2.1 from end to end, in space: go to an object in the list, open it with Enter, end the choice
/// with Escape.
#[test]
fn scv032_scv034_j2_everything_by_keyboard() {
    let mut host = in_hall();
    host.solid_state.open_list(true);
    let mut rt = open(host, view3, SIZE);
    focus(&mut rt, &list());
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    let chosen = chosen3(&rt);
    assert_eq!(chosen.len(), 1);
    focus(&mut rt, &canvas());
    press(&mut rt, Key::Enter);
    let opened = rt.state.solid_events.iter().find_map(|event| match event {
        SceneEvent::Opened(id) => Some(id.as_str().to_owned()),
        _ => None,
    });
    assert_eq!(opened.as_ref(), chosen.first());
    press(&mut rt, Key::Escape);
    assert!(chosen3(&rt).is_empty());
    let last = rt.state.solid_events.last();
    assert!(
        matches!(last, Some(SceneEvent::Selected(ids)) if ids.is_empty()),
        "{last:?}"
    );
}

/// The middle of the name that stands at an object, if it shows inside the scene.
fn label(rt: &Runtime<Host>, name: &str) -> Option<[f32; 2]> {
    let area = rect(rt, &canvas());
    let all = texts(rt);
    let middle = |r: &[f32; 4]| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
    let found = all.iter().filter(|(text, _)| text == name);
    found.map(|(_, rect)| middle(rect)).find(|[x, y]| {
        (area[0]..=area[0] + area[2]).contains(x) && (area[1]..=area[1] + area[3]).contains(y)
    })
}

/// `SCV-033`, J1.2: dragging a movable object is a proposal. This host refuses it, and the object
/// stands where it was.
#[test]
fn scv033_a_refused_move_leaves_the_object_where_it_was() {
    let mut rt = flat();
    let before = label(&rt, "Desk").expect("the name of the desk");
    let desk = spot2(&rt, [0.0, 0.0]);
    press_at(&mut rt, desk);
    let goal = spot2(&rt, [3.0, 5.0]);
    drag(&mut rt, desk, goal);

    let moved = rt.state.flat_events.iter().find_map(|event| match event {
        SceneEvent::Moved { id, from, to } => Some((id.as_str().to_owned(), *from, *to)),
        _ => None,
    });
    let (name, from, to) = moved.expect("the move is proposed");
    assert_eq!((name.as_str(), from), ("desk", [0.0, 0.0]));
    assert!(
        (to[0] - 3.0).abs() < 0.1 && (to[1] - 5.0).abs() < 0.1,
        "{to:?}"
    );

    assert_eq!(rt.state.flat.get(&id("desk")).unwrap().at, [0.0, 0.0]);
    let after = label(&rt, "Desk").expect("the name of the desk");
    assert!(
        (after[0] - before[0]).abs() < 1.0 && (after[1] - before[1]).abs() < 1.0,
        "{before:?} {after:?}"
    );
}

/// `SCV-033`: a host that agrees moves the object, and it shows at its new place.
#[test]
fn scv033_an_accepted_move_shows_at_the_new_place() {
    let mut host = Host::flat(plan());
    host.accepts = true;
    let mut rt = open(host, view2, SIZE);
    let before = label(&rt, "Desk").expect("the name of the desk");
    let desk = spot2(&rt, [0.0, 0.0]);
    press_at(&mut rt, desk);
    drag(&mut rt, desk, (desk.0 + 60.0, desk.1 + 80.0));
    let after = label(&rt, "Desk").expect("the name of the desk");
    assert!(
        (after[0] - before[0] - 60.0).abs() < 2.0 && (after[1] - before[1] - 80.0).abs() < 2.0,
        "{before:?} {after:?}"
    );
}

fn sign(rt: &mut Runtime<Host>, sign: &str) {
    press(rt, Key::Text(sign.to_owned()));
}

/// `SCV-034`: in the plan the arrow keys move the look in four directions, plus and minus zoom, and
/// 0 shows everything.
#[test]
fn scv034_keys_move_and_zoom_the_plan() {
    let mut rt = flat();
    focus(&mut rt, &canvas());
    let start = spot2(&rt, [0.0, 0.0]);
    for (there, back, axis) in [
        (Key::Left, Key::Right, 0_usize),
        (Key::Up, Key::Down, 1_usize),
    ] {
        press(&mut rt, there);
        let now = spot2(&rt, [0.0, 0.0]);
        let (along, across) = if axis == 0 {
            (now.0 - start.0, now.1 - start.1)
        } else {
            (now.1 - start.1, now.0 - start.0)
        };
        assert!(along.abs() > 1.0 && across.abs() < 0.5, "{start:?} {now:?}");
        press(&mut rt, back);
        let now = spot2(&rt, [0.0, 0.0]);
        assert!((now.0 - start.0).abs() < 0.5 && (now.1 - start.1).abs() < 0.5);
    }
    let width = |rt: &Runtime<Host>| spot2(rt, [1.0, 0.0]).0 - spot2(rt, [0.0, 0.0]).0;
    let before = width(&rt);
    sign(&mut rt, "+");
    let near = width(&rt);
    assert!(near > before);
    sign(&mut rt, "-");
    assert!(width(&rt) < near);

    // Far away from everything no name shows; 0 brings both back.
    rt.update(|host, _| {
        let mut camera = host.flat_state.camera().unwrap();
        camera.center = [5_000.0, 5_000.0];
        host.flat_state.set_camera(Some(camera));
    });
    settle(&mut rt);
    assert_eq!(label(&rt, "Desk"), None);
    focus(&mut rt, &canvas());
    sign(&mut rt, "0");
    assert!(label(&rt, "Desk").is_some() && label(&rt, "Lamp").is_some());
}

/// `SCV-034`: in space the arrow keys turn the look, plus and minus zoom, and 0 shows everything.
#[test]
fn scv034_keys_turn_and_zoom_the_hall() {
    let mut rt = solid();
    focus(&mut rt, &canvas());
    let camera = |rt: &Runtime<Host>| rt.state.solid_state.camera();
    let start = camera(&rt);
    press(&mut rt, Key::Left);
    let left = camera(&rt).around - start.around;
    assert!(left.abs() > 0.001);
    press(&mut rt, Key::Right);
    assert!((camera(&rt).around - start.around).abs() < 0.01);
    press(&mut rt, Key::Up);
    assert!((camera(&rt).up - start.up).abs() > 0.001);
    press(&mut rt, Key::Down);
    assert!((camera(&rt).up - start.up).abs() < 0.01);

    sign(&mut rt, "+");
    let near = camera(&rt).distance;
    assert!(near < start.distance);
    sign(&mut rt, "-");
    assert!(camera(&rt).distance > near);

    rt.update(|host, _| {
        let mut camera = host.solid_state.camera();
        camera.target = [500.0, 0.0, 500.0];
        camera.distance = 2.0;
        host.solid_state.set_camera(camera);
    });
    settle(&mut rt);
    sign(&mut rt, "0");
    let [low, high] = rt.state.solid.bounds().unwrap();
    let size = size_of(&rt, &canvas());
    for corner in 0..8_usize {
        let place = [0, 1, 2].map(|at| {
            if corner >> at & 1 == 0 {
                low[at]
            } else {
                high[at]
            }
        });
        let [x, y] = camera(&rt).to_view(place, size).expect("before the camera");
        assert!((-1.0..=size[0] + 1.0).contains(&x) && (-1.0..=size[1] + 1.0).contains(&y));
    }
}

/// `SCV-034`: Enter opens the chosen object and Escape ends the choice, also in the plan.
#[test]
fn scv034_enter_opens_and_escape_ends_the_choice() {
    let mut rt = flat();
    let lamp = spot2(&rt, [8.0, 0.0]);
    press_at(&mut rt, lamp);
    focus(&mut rt, &canvas());
    press(&mut rt, Key::Enter);
    let opened = |e: &SceneEvent<2>| matches!(e, SceneEvent::Opened(id) if id.as_str() == "lamp");
    assert!(rt.state.flat_events.iter().any(opened));
    press(&mut rt, Key::Escape);
    assert!(chosen2(&rt).is_empty());
}

/// `SCV-035`: the wheel moves the page until the scene has the focus or a modifier key is held.
#[test]
fn scv035_the_wheel_belongs_to_the_page_first() {
    let mut rt = open(Host::flat(plan()), page2, SIZE);
    let top = |rt: &Runtime<Host>| rect(rt, &canvas())[1];
    let (before, camera) = (top(&rt), rt.state.flat_state.camera());
    let over = spot2(&rt, [0.0, 5.0]);
    wheel(&mut rt, over, -40.0, Mods::default());
    assert_eq!(rt.state.flat_state.camera(), camera);
    assert!(top(&rt) < before, "the page moved");

    // Held: the scene zooms and the page stays.
    let moved = top(&rt);
    let held = Mods {
        cmd: true,
        ctrl: true,
        ..Mods::default()
    };
    let over = spot2(&rt, [0.0, 2.0]);
    wheel(&mut rt, over, 40.0, held);
    assert_ne!(rt.state.flat_state.camera(), camera);
    assert!((top(&rt) - moved).abs() < 0.5);

    // With the focus: the place under the pointer stays there (`SCV-010`).
    rt.update(move |host, _| host.flat_state.set_camera(camera));
    settle(&mut rt);
    let desk = spot2(&rt, [0.0, 0.0]);
    press_at(&mut rt, desk);
    let lamp = spot2(&rt, [8.0, 0.0]);
    wheel(&mut rt, lamp, 40.0, Mods::default());
    assert_ne!(rt.state.flat_state.camera(), camera);
    assert!((top(&rt) - moved).abs() < 0.5);
    let now = spot2(&rt, [8.0, 0.0]);
    assert!((now.0 - lamp.0).abs() < 1.0 && (now.1 - lamp.1).abs() < 1.0);
}

/// `SCV-036`, J3.1: at a width of 390 points a finger chooses, turns, and two fingers zoom.
#[test]
fn scv036_j3_a_finger_chooses_and_turns() {
    let mut rt = open(in_hall(), view3, NARROW);
    let area = rect(&rt, &canvas());
    assert!(area[0] >= 0.0 && area[0] + area[2] <= 390.5, "{area:?}");
    let (x, y) = spot3(&rt, [3.0, 1.0, 0.0]);
    tap(&mut rt, [x - 1.0, y - 1.0, 2.0, 2.0], 1.0);
    assert_eq!(chosen3(&rt), ["lamp"]);

    let before = rt.state.solid_state.camera();
    let from = in_window(&rt, &canvas(), [60.0, 60.0]);
    swipe(&mut rt, from, (from.0 + 120.0, from.1), 5.0);
    let turned = rt.state.solid_state.camera();
    assert!((turned.around - before.around).abs() > 0.01);
    assert_eq!(chosen3(&rt), ["lamp"]);

    let middle = (area[0] + area[2] / 2.0, area[1] + area[3] / 2.0);
    pinch(&mut rt, middle, 30.0, 90.0, 10.0);
    assert!(rt.state.solid_state.camera().distance < turned.distance);

    let mut rt = open(Host::flat(plan()), view2, NARROW);
    let unit = |rt: &Runtime<Host>| spot2(rt, [1.0, 0.0]).0 - spot2(rt, [0.0, 0.0]).0;
    let before = unit(&rt);
    let area = rect(&rt, &canvas());
    let middle = (area[0] + area[2] / 2.0, area[1] + area[3] / 2.0);
    pinch(&mut rt, middle, 30.0, 90.0, 1.0);
    let near = unit(&rt);
    assert!(near > before);
    pinch(&mut rt, middle, 90.0, 30.0, 5.0);
    assert!(unit(&rt) < near);
}

/// Two fingers go apart or together on a level line.
fn pinch(rt: &mut Runtime<Host>, (x, y): (f32, f32), from: f32, to: f32, time: f64) {
    rt.touch(1, TouchPhase::Started, x - from, y, time);
    rt.touch(2, TouchPhase::Started, x + from, y, time + 0.01);
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        let half = from + (to - from) * f32::from(step) / 10.0;
        let time = time + 0.02 * f64::from(step);
        rt.touch(1, TouchPhase::Moved, x - half, y, time);
        rt.touch(2, TouchPhase::Moved, x + half, y, time);
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Ended, x - to, y, time + 0.3);
    rt.touch(2, TouchPhase::Ended, x + to, y, time + 0.3);
    settle(rt);
}

/// `SCV-036`: a finger finds the lamp at a distance from its edge at which the pointer misses it.
#[test]
fn scv036_a_finger_finds_objects_within_a_larger_distance() {
    let small = Object2::new(id("dot"), "Dot", Figure::Circle { radius: 0.2 });
    let mut rt = open(Host::flat(Scene2::new(vec![small]).unwrap()), view2, NARROW);
    let (x, y) = spot2(&rt, [0.0, 0.0]);
    let edge = spot2(&rt, [0.2, 0.0]).0;
    let mut farthest = [0_u8; 2];
    for step in 0..=20_u8 {
        let at = edge.max(x) + 2.0 * f32::from(step);
        for (way, far) in farthest.iter_mut().enumerate() {
            rt.update(|host, _| host.flat_state.select([]));
            settle(&mut rt);
            if way == 0 {
                press_at(&mut rt, (at, y));
            } else {
                let time = 2.0 * f64::from(step) + 1.0;
                tap(&mut rt, [at - 0.5, y - 0.5, 1.0, 1.0], time);
            }
            if chosen2(&rt) == ["dot"] {
                *far = step + 1;
            }
        }
    }
    let [pointer, finger] = farthest;
    assert!(pointer >= 1 && finger > pointer, "{farthest:?}");
}

/// `SCV-040`, J4.1: without a graphics card the view of the hall says so and shows the list, from
/// which an object can still be chosen. While the card is being prepared, it says that.
#[test]
fn scv040_j4_without_a_graphics_card_the_list_shows() {
    let mut rt = open_without_gpu(in_hall(), view3, SIZE);
    let words = rt.state.messages();
    assert!(shows(&rt, &words.no_gpu), "{:?}", texts(&rt));
    assert!(shows(&rt, &words.no_gpu_detail));
    assert!(!shows(&rt, &words.preparing));
    let lines = texts_in(&rt, &list());
    for name in ["Desk", "Lamp"] {
        assert!(lines.iter().any(|(text, _)| text.contains(name)));
    }
    focus(&mut rt, &list());
    press(&mut rt, Key::End);
    assert_eq!(chosen3(&rt).len(), 1);

    rt.set_render_tier(None);
    settle(&mut rt);
    assert!(shows(&rt, &words.preparing), "{:?}", texts(&rt));
    assert!(!shows(&rt, &words.no_gpu));

    // On a graphics card it says neither.
    let rt = solid();
    assert!(!shows(&rt, &words.no_gpu) && !shows(&rt, &words.preparing));
}

/// `SCV-041`: a host that forgot to install the stage gets that said, and the list.
#[test]
fn scv041_without_the_stage_the_view_says_so_and_shows_the_list() {
    for flat in [true, false] {
        let mut host = if flat { Host::flat(plan()) } else { in_hall() };
        host.stage = Stage::new();
        assert!(!host.stage.is_installed());
        let rt = open(host, if flat { view2 } else { view3 }, SIZE);
        let words = rt.state.messages();
        assert!(shows(&rt, &words.no_painter), "{:?}", texts(&rt));
        assert!(shows(&rt, &words.no_painter_detail));
        let lines = texts_in(&rt, &list());
        for name in ["Desk", "Lamp"] {
            assert!(lines.iter().any(|(text, _)| text.contains(name)));
        }
    }
    assert!(Host::new().stage.is_installed());
}

/// `SCV-042`: the texts come from `SceneMessages`, and the German set is used when the kit holds it.
#[test]
fn scv042_the_texts_are_there_in_german() {
    let english = Host::new().messages();
    let german = SceneMessages::german();
    for (a, b) in [
        (&english.no_gpu, &german.no_gpu),
        (&english.no_painter, &german.no_painter),
        (&english.preparing, &german.preparing),
        (&english.zoom_in, &german.zoom_in),
        (&english.list, &german.list),
    ] {
        assert!(!b.is_empty());
        assert_ne!(a, b);
    }
    let mut host = in_hall();
    host.german = true;
    let rt = open_without_gpu(host, view3, SIZE);
    assert!(shows(&rt, &german.no_gpu));
    assert!(!shows(&rt, &english.no_gpu));
}

/// `SCV-042`: names do not lie on each other, even if the objects do.
#[test]
fn scv042_names_do_not_lie_on_each_other() {
    let disc = |name: &str, x| {
        Object2::new(id(name), name, Figure::Circle { radius: 1.0 })
            .at([x, 0.0])
            .labelled()
    };
    let objects = (0..12_u8).map(|at| disc(&format!("Place {at}"), f32::from(at) * 0.5));
    let host = Host::flat(Scene2::new(objects.collect()).unwrap());
    let rt = open(host, view2, SIZE);
    let all = texts(&rt);
    let names: Vec<[f32; 4]> = all
        .iter()
        .filter(|(text, _)| text.starts_with("Place "))
        .map(|(_, rect)| *rect)
        .collect();
    assert!(!names.is_empty(), "{all:?}");
    for (at, a) in names.iter().enumerate() {
        for b in &names[at + 1..] {
            let apart = a[0] + a[2] <= b[0] + 0.5
                || b[0] + b[2] <= a[0] + 0.5
                || a[1] + a[3] <= b[1] + 0.5
                || b[1] + b[3] <= a[1] + 0.5;
            assert!(apart, "{a:?} {b:?}");
        }
    }
}

/// J1 from end to end: choose in the plan, drag beside it, zoom, show everything.
#[test]
fn scv030_scv031_j1_look_around_and_choose() {
    let mut rt = flat();
    let desk = spot2(&rt, [0.0, 0.0]);
    press_at(&mut rt, desk);
    let beside = spot2(&rt, [0.0, -9.0]);
    drag(&mut rt, beside, (beside.0 + 300.0, beside.1 + 50.0));
    rt.key(KeyEvent {
        key: Key::Text("+".to_owned()),
        mods: Mods::default(),
    });
    settle(&mut rt);
    focus(&mut rt, &canvas());
    sign(&mut rt, "0");
    assert!(label(&rt, "Desk").is_some() && label(&rt, "Lamp").is_some());
    assert_eq!(chosen2(&rt), ["desk"], "looking around keeps the choice");
}
