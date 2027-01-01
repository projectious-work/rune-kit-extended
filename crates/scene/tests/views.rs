//! What people do with the views: by pointer, touch, keys and the list of the objects.

#![allow(clippy::unwrap_used)]

mod common;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::compose::EffectRegistry;
use rune_kit_extended::rune::{
    Cx, ElementInfo, Env, Key, KeyEvent, MagnifyEvent, Mods, RenderTier, RendererKind, Runtime,
    TouchPhase, WheelEvent, col,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended_scene::chart::{Chart3, ChartAxis};
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Scene2};
use rune_kit_extended_scene::solid::{Camera3, Direction, Mesh, Object3, Scene3};
use rune_kit_extended_scene::{
    SceneEvent, SceneMessages, SceneState2, SceneState3, SceneView2, SceneView3, Stage, Tool,
};

const SIZE: (f32, f32) = (900.0, 600.0);

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Flat,
    Solid,
    Chart,
}

struct App {
    page: Page,
    stage: Stage,
    flat: Scene2,
    flat_state: SceneState2,
    solid: Scene3,
    solid_state: SceneState3,
    chart: Chart3,
    chart_state: SceneState3,
    flat_events: Vec<SceneEvent<2>>,
    solid_events: Vec<SceneEvent<3>>,
    german: bool,
    touch: bool,
    flying: bool,
    guided: bool,
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn app(page: Page) -> App {
    let stage = Stage::new();
    stage.install(&mut EffectRegistry::new());
    let disc = |name: &str, x| {
        Object2::new(id(name), name, Figure::Circle { radius: 30.0 })
            .at([x, 0.0])
            .movable()
    };
    let cube = |name: &str, x| {
        Object3::new(id(name), name, Mesh::cuboid([1.0; 3]).unwrap()).at([x, 0.0, 0.0])
    };
    let mut app = App {
        page,
        stage,
        flat: Scene2::new(vec![
            disc("a", -100.0),
            disc("b", 100.0),
            disc("wall", 0.0).scenery(),
        ])
        .unwrap()
        .grid(20.0)
        .unwrap(),
        flat_state: SceneState2::new("view"),
        solid: Scene3::new(vec![cube("a", -2.0).movable().state("on"), cube("b", 2.0)])
            .unwrap()
            .grid(0.5)
            .unwrap(),
        solid_state: SceneState3::new("view"),
        chart: Chart3::surface(
            "Heat",
            ["x", "heat", "z"].map(ChartAxis::new),
            &[0.0, 1.0, 2.0],
            &[0.0, 1.0, 2.0],
            &[1.0, 2.0, 1.0, 2.0, 5.0, 2.0, 1.0, 2.0, 1.0],
        )
        .unwrap(),
        chart_state: SceneState3::new("view"),
        flat_events: Vec::new(),
        solid_events: Vec::new(),
        german: false,
        touch: false,
        flying: false,
        guided: false,
    };
    app.flat_state.set_camera(Some(FLAT));
    app.solid_state.set_camera(front());
    app
}

const FLAT: Camera2 = Camera2 {
    center: [0.0, 0.0],
    zoom: 2.0,
};

fn front() -> Camera3 {
    let mut camera = Camera3 {
        distance: 12.0,
        ..Camera3::default()
    };
    camera.look(Direction::Front);
    camera
}

fn view(app: &App, cx: &mut Cx<App>) -> rune_kit_extended::rune::El {
    let mut kit = Kit::neutral(false);
    if app.german {
        kit = kit.with_ext(SceneMessages::german());
    }
    if app.touch {
        kit = kit.with_touch_controls(true);
    }
    let view = match app.page {
        Page::Flat => SceneView2::new(
            "Hall",
            &app.stage,
            |a: &App| &a.flat,
            |a| &a.flat_state,
            |a| &mut a.flat_state,
        )
        .on_event(|a: &mut App, event, _| a.flat_events.push(event))
        .build(app, cx, &kit),
        Page::Solid => {
            let mut view = SceneView3::new(
                "Hall",
                &app.stage,
                |a: &App| &a.solid,
                |a| &a.solid_state,
                |a| &mut a.solid_state,
            )
            .tools()
            .on_event(|a: &mut App, event, _| a.solid_events.push(event));
            if app.flying {
                view = view.flying();
            }
            if app.guided {
                view = view.guided();
            }
            view.build(app, cx, &kit)
        }
        Page::Chart => SceneView3::chart(
            "Heat",
            &app.stage,
            |a: &App| &a.chart,
            |a| &a.chart_state,
            |a| &mut a.chart_state,
        )
        .on_event(|a: &mut App, event, _| a.solid_events.push(event))
        .build(app, cx, &kit),
    };
    col().w_full().h_full().child(view)
}

type Rt = Runtime<App>;

fn run_app(app: App, size: (f32, f32)) -> Rt {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn run(page: Page) -> Rt {
    run_app(app(page), SIZE)
}

fn settle(rt: &mut Rt) {
    for _ in 0..12 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn element(rt: &Rt, key: &str) -> Option<ElementInfo> {
    let mut all = rt.elements().into_iter();
    all.find(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn canvas(rt: &Rt) -> [f32; 4] {
    element(rt, "view/canvas").unwrap().rect
}

/// The middle of the canvas and so many points beside it.
fn beside(rt: &Rt, x: f32, y: f32) -> (f32, f32) {
    let [left, top, wide, high] = canvas(rt);
    (left + wide / 2.0 + x, top + high / 2.0 + y)
}

/// Where a place of the 3D scene shows.
fn solid_at(rt: &Rt, place: [f32; 3]) -> (f32, f32) {
    let [left, top, wide, high] = canvas(rt);
    let camera = rt.state.solid_state.camera();
    let [x, y] = camera.to_view(place, [wide, high]).unwrap();
    (left + x, top + y)
}

fn drag(rt: &mut Rt, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    settle(rt);
    rt.pointer_down(from.0, from.1);
    settle(rt);
    for part in [0.3, 0.6, 1.0] {
        let at = |a: f32, b: f32| a + (b - a) * part;
        rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
        settle(rt);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

fn press_at(rt: &mut Rt, at: (f32, f32)) {
    drag(rt, at, at);
}

fn click(rt: &mut Rt, key: &str) {
    rt.click(key);
    settle(rt);
}

fn focus(rt: &mut Rt, key: &str) {
    for _ in 0..40 {
        if element(rt, key).unwrap().focused {
            return;
        }
        press(rt, Key::Tab, Mods::NONE);
    }
    panic!("the Tab key does not reach {key}");
}

fn press(rt: &mut Rt, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn said(rt: &mut Rt) -> Vec<String> {
    let all = rt.take_announcements().into_iter();
    all.map(|(words, _)| words).collect()
}

fn selected(rt: &Rt) -> Vec<String> {
    let app = &rt.state;
    let ids = match app.page {
        Page::Flat => app.flat_state.selection(),
        Page::Solid => app.solid_state.selection(),
        Page::Chart => app.chart_state.selection(),
    };
    ids.iter().map(|id| id.as_str().to_owned()).collect()
}

const SHIFT: Mods = Mods {
    shift: true,
    ..Mods::NONE
};
const ALT: Mods = Mods {
    alt: true,
    ..Mods::NONE
};

#[test]
fn scv030_a_press_selects_and_reports_in_2d() {
    let mut rt = run(Page::Flat);
    let at = beside(&rt, -200.0, 5.0);
    press_at(&mut rt, at);
    assert_eq!(selected(&rt), ["a"]);
    assert_eq!(said(&mut rt), ["a selected"]);
    let SceneEvent::Pressed {
        id: pressed, at, ..
    } = &rt.state.flat_events[1]
    else {
        panic!("{:?}", rt.state.flat_events);
    };
    assert_eq!(pressed, &id("a"));
    assert!(
        (at[0] + 100.0).abs() < 1.0 && (at[1].abs() - 2.5).abs() < 1.0,
        "{at:?}"
    );
    // The scenery cannot be chosen, and a press beside everything clears.
    let at = beside(&rt, 0.0, 0.0);
    press_at(&mut rt, at);
    assert!(selected(&rt).is_empty());
    assert_eq!(said(&mut rt), ["Nothing selected"]);
}

#[test]
fn scv030_a_press_selects_and_reports_in_3d() {
    let mut rt = run(Page::Solid);
    let at = solid_at(&rt, [2.0, 0.0, 0.5]);
    press_at(&mut rt, at);
    assert_eq!(selected(&rt), ["b"]);
    let events = &rt.state.solid_events;
    assert!(matches!(&events[0], SceneEvent::Selected(ids) if ids.len() == 1));
    let SceneEvent::Pressed { at, .. } = &events[1] else {
        panic!("{events:?}");
    };
    assert!((at[2] - 0.5).abs() < 0.01, "on the front: {at:?}");
}

#[test]
fn scv031_dragging_moves_the_look_and_selects_nothing() {
    let mut rt = run(Page::Flat);
    let (from, to) = (beside(&rt, -200.0, 0.0), beside(&rt, 0.0, 0.0));
    // The object can move, but only after it was selected.
    drag(&mut rt, from, to);
    let camera = rt.state.flat_state.camera().unwrap();
    let events = &rt.state.flat_events;
    if events.is_empty() {
        assert!((camera.center[0] + 100.0).abs() < 1.0, "{camera:?}");
    } else {
        assert!(matches!(&events[..], [.., SceneEvent::Moved { .. }]));
    }

    let mut rt = run(Page::Solid);
    let before = rt.state.solid_state.camera();
    let (from, to) = (beside(&rt, 0.0, 150.0), beside(&rt, 100.0, 150.0));
    drag(&mut rt, from, to);
    let after = rt.state.solid_state.camera();
    assert!((after.around - before.around).abs() > 0.5);
    assert_eq!(after.target, before.target);
    rt.state.solid_state.set_camera(before);
    click(&mut rt, "view/pan");
    drag(&mut rt, from, to);
    let after = rt.state.solid_state.camera();
    assert!(after.around == before.around && after.target != before.target);
    assert!(rt.state.solid_events.is_empty() && selected(&rt).is_empty());
}

#[test]
fn scv033_moving_is_a_proposal() {
    let mut rt = run(Page::Solid);
    rt.state.solid_state.select([id("a")]);
    click(&mut rt, "view/move");
    // The arrow along x starts at the middle of the object.
    let from = solid_at(&rt, [-2.0, 0.0, 0.0]);
    let from = (from.0 + 60.0, from.1);
    drag(&mut rt, from, (from.0 + 50.0, from.1 + 20.0));
    let [
        SceneEvent::Moved {
            id: moved,
            from,
            to,
        },
    ] = &rt.state.solid_events[..]
    else {
        panic!("{:?}", rt.state.solid_events);
    };
    assert_eq!((moved, *from), (&id("a"), [-2.0, 0.0, 0.0]));
    assert!(to[0] > -1.9 && to[1] == 0.0 && to[2] == 0.0, "{to:?}");
    let own = rt.state.solid.get(&id("a")).unwrap();
    assert_eq!(own.at, [-2.0, 0.0, 0.0], "the host decides");

    // The same without a pointer, by one step of the grid.
    rt.state.solid_events.clear();
    focus(&mut rt, "view/canvas");
    press(&mut rt, Key::Right, ALT);
    let [SceneEvent::Moved { to, .. }] = &rt.state.solid_events[..] else {
        panic!("{:?}", rt.state.solid_events);
    };
    assert_eq!(*to, [-1.5, 0.0, 0.0]);
}

#[test]
fn scv033_what_cannot_move_stays() {
    let mut rt = run(Page::Solid);
    rt.state.solid_state.select([id("b")]);
    focus(&mut rt, "view/canvas");
    press(&mut rt, Key::Right, ALT);
    assert!(rt.state.solid_events.is_empty());
}

#[test]
fn scv034_the_keys_turn_move_and_zoom() {
    let mut rt = run(Page::Solid);
    focus(&mut rt, "view/canvas");
    let before = rt.state.solid_state.camera();
    press(&mut rt, Key::Left, Mods::NONE);
    assert_ne!(rt.state.solid_state.camera().around, before.around);
    press(&mut rt, Key::Left, SHIFT);
    assert_ne!(rt.state.solid_state.camera().target, before.target);
    press(&mut rt, Key::Text("+".into()), Mods::NONE);
    assert!(rt.state.solid_state.camera().distance < before.distance);
    press(&mut rt, Key::Text("7".into()), Mods::NONE);
    assert!(rt.state.solid_state.camera().up > 1.4, "from above");
}

#[test]
fn scv035_the_wheel_belongs_to_the_page_until_the_view_has_the_focus() {
    let mut rt = run(Page::Solid);
    let before = rt.state.solid_state.camera().distance;
    let (x, y) = beside(&rt, 0.0, 0.0);
    rt.wheel_event(WheelEvent::new(0.0, 50.0).at(x, y));
    settle(&mut rt);
    assert_eq!(rt.state.solid_state.camera().distance, before);
    // Another turn of the wheel, not the rest of the first.
    (0..10).for_each(|_| settle(&mut rt));
    focus(&mut rt, "view/canvas");
    settle(&mut rt);
    rt.wheel_event(WheelEvent::new(0.0, 50.0).at(x, y));
    settle(&mut rt);
    let after = rt.state.solid_state.camera().distance;
    assert_ne!(after, before);
    // Two fingers always zoom.
    let mut pinch = MagnifyEvent::default();
    (pinch.x, pinch.y, pinch.delta) = (x, y, 0.5);
    rt.magnify_event(pinch);
    settle(&mut rt);
    assert!(rt.state.solid_state.camera().distance < after);
}

#[test]
fn scv036_a_finger_selects_and_turns() {
    let mut app = app(Page::Solid);
    app.touch = true;
    let mut rt = run_app(app, (390.0, 700.0));
    let (x, y) = solid_at(&rt, [2.0, 0.0, 0.5]);
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    settle(&mut rt);
    rt.touch(1, TouchPhase::Ended, x, y, 0.1);
    settle(&mut rt);
    assert_eq!(selected(&rt), ["b"]);
    let before = rt.state.solid_state.camera().around;
    let (x, y) = beside(&rt, -60.0, 100.0);
    rt.touch(2, TouchPhase::Started, x, y, 1.0);
    settle(&mut rt);
    for step in 1..5_u8 {
        rt.touch(
            2,
            TouchPhase::Moved,
            x + 25.0 * f32::from(step),
            y,
            1.0 + f64::from(step) * 0.05,
        );
        settle(&mut rt);
    }
    rt.touch(2, TouchPhase::Ended, x + 100.0, y, 1.3);
    settle(&mut rt);
    assert_ne!(rt.state.solid_state.camera().around, before);
    // Every control has room for a finger and stays inside the view.
    for control in rt.elements() {
        let Some(key) = control.key.as_deref().filter(|_| control.role == "button") else {
            continue;
        };
        let [left, _, wide, high] = control.rect;
        let inside = left >= 0.0 && left + wide <= 390.0;
        assert!(
            inside && wide.min(high) >= 43.9,
            "{key}: {:?}",
            control.rect
        );
    }
}

#[test]
fn scv032_the_list_chooses_by_keys_and_names_every_object() {
    let mut rt = run(Page::Solid);
    click(&mut rt, "view/objects");
    focus(&mut rt, "view/list");
    press(&mut rt, Key::Down, Mods::NONE);
    assert_eq!(selected(&rt), ["a"]);
    assert_eq!(said(&mut rt), ["a selected"]);
    press(&mut rt, Key::Down, SHIFT);
    assert_eq!(selected(&rt), ["a", "b"]);
    assert_eq!(said(&mut rt), ["2 objects selected"]);
    press(&mut rt, Key::Enter, Mods::NONE);
    assert_eq!(
        rt.state.solid_events.last(),
        Some(&SceneEvent::Opened(id("b")))
    );
    press(&mut rt, Key::Escape, Mods::NONE);
    assert!(selected(&rt).is_empty());
    let tree = rt.accessibility_json().to_string();
    for words in ["a, on", "Objects of the scene", "list-box-option", "Hall"] {
        assert!(
            tree.to_lowercase().contains(&words.to_lowercase()),
            "{words}: {tree}"
        );
    }
}

#[test]
fn scv032_the_scenery_is_not_in_the_list() {
    let mut rt = run(Page::Flat);
    click(&mut rt, "view/objects");
    assert!(element(&rt, "view/object/1").is_some());
    assert!(element(&rt, "view/object/2").is_none());
}

#[test]
fn scv040_without_a_gpu_a_3d_scene_says_so_and_lists_its_objects() {
    let mut rt = run(Page::Solid);
    assert!(element(&rt, "view/state").is_none());
    rt.set_renderer_kind(RendererKind::Cpu);
    settle(&mut rt);
    let words = |rt: &Rt| rt.accessibility_json().to_string();
    assert!(words(&rt).contains("Preparing the graphics"));
    rt.set_render_tier(Some(RenderTier::SoftwareCpu));
    settle(&mut rt);
    assert!(words(&rt).contains("This scene needs a graphics processor"));
    click(&mut rt, "view/object/1");
    assert_eq!(selected(&rt), ["b"]);
    // A 2D scene needs none.
    rt.state.page = Page::Flat;
    settle(&mut rt);
    assert!(element(&rt, "view/state").is_none());
}

#[test]
fn scv041_without_the_painter_the_view_says_so() {
    let mut app = app(Page::Flat);
    app.stage = Stage::new();
    app.german = true;
    let rt = run_app(app, SIZE);
    let tree = rt.accessibility_json().to_string();
    assert!(
        tree.contains("Die Szene kann nicht gezeichnet werden"),
        "{tree}"
    );
}

#[test]
fn scl020_measuring_takes_two_places() {
    let mut rt = run(Page::Solid);
    click(&mut rt, "view/measure");
    let (first, second) = (
        solid_at(&rt, [-2.0, 0.0, 0.5]),
        solid_at(&rt, [2.0, 0.0, 0.5]),
    );
    press_at(&mut rt, first);
    assert!(rt.state.solid_events.is_empty());
    press_at(&mut rt, second);
    let [SceneEvent::Measured(done)] = &rt.state.solid_events[..] else {
        panic!("{:?}", rt.state.solid_events);
    };
    assert!((done.distance() - 4.0).abs() < 0.05, "{}", done.distance());
    assert!(selected(&rt).is_empty(), "measuring does not select");
    let tree = rt.accessibility_json().to_string();
    assert!(
        tree.contains("Distance 4.0") || tree.contains("Distance 3.9"),
        "{tree}"
    );
}

#[test]
fn scl021_measuring_works_by_keys_alone() {
    let mut rt = run(Page::Solid);
    focus(&mut rt, "view/measure");
    press(&mut rt, Key::Enter, Mods::NONE);
    focus(&mut rt, "view/objects");
    press(&mut rt, Key::Enter, Mods::NONE);
    focus(&mut rt, "view/list");
    press(&mut rt, Key::Down, Mods::NONE);
    press(&mut rt, Key::Enter, Mods::NONE);
    press(&mut rt, Key::Down, Mods::NONE);
    press(&mut rt, Key::Enter, Mods::NONE);
    let events = &rt.state.solid_events;
    let Some(SceneEvent::Measured(done)) = events.last() else {
        panic!("{events:?}");
    };
    assert!((done.distance() - 4.0).abs() < 0.05, "{done:?}");
    assert!(!events.iter().any(|e| matches!(e, SceneEvent::Opened(_))));
}

#[test]
fn scl010_the_section_hides_what_it_cuts_away() {
    let mut rt = run(Page::Solid);
    click(&mut rt, "view/section");
    assert!(rt.state.solid_state.section().is_some());
    let at = solid_at(&rt, [2.0, 0.0, 0.5]);
    press_at(&mut rt, at);
    let left = solid_at(&rt, [-2.0, 0.0, 0.5]);
    let one = selected(&rt);
    press_at(&mut rt, left);
    assert_ne!(one, selected(&rt), "only one side can be chosen");
    assert!(one.is_empty() || selected(&rt).is_empty());
    click(&mut rt, "view/section");
    assert_eq!(rt.state.solid_state.section(), None);
}

#[test]
fn ctd011_a_press_and_the_list_read_values() {
    let mut rt = run(Page::Chart);
    click(&mut rt, "view/top");
    let at = beside(&rt, 0.0, 0.0);
    press_at(&mut rt, at);
    assert_eq!(rt.state.chart_state.reading(), Some(4));
    assert_eq!(said(&mut rt), ["x 1.000, heat 5.000, z 1.000 selected"]);
    click(&mut rt, "view/objects");
    click(&mut rt, "view/object/5");
    assert_eq!(rt.state.chart_state.reading(), Some(5));
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("x 2.000, heat 2.000, z 1.000"), "{tree}");
    assert!(element(&rt, "view/legend").is_some());
}

fn flying() -> Rt {
    let mut app = app(Page::Solid);
    app.flying = true;
    let mut rt = run_app(app, SIZE);
    assert_eq!(rt.state.solid_state.tool(), Tool::Turn);
    click(&mut rt, "view/fly");
    assert_eq!(rt.state.solid_state.tool(), Tool::Fly);
    rt
}

fn near(a: [f32; 3], b: [f32; 3], slack: f32) -> bool {
    a.iter().zip(&b).all(|(a, b)| (a - b).abs() <= slack)
}

#[test]
fn fcm010_dragging_turns_the_head_and_the_scene_stays_under_the_pointer() {
    let mut rt = flying();
    let before = rt.state.solid_state.camera();
    let (from, to) = (beside(&rt, 0.0, 0.0), beside(&rt, 90.0, 40.0));
    drag(&mut rt, from, to);
    let after = rt.state.solid_state.camera();
    assert!(near(after.place(), before.place(), 1e-3), "{after:?}");
    let (x, y) = solid_at(&rt, before.target);
    assert!(
        (x - to.0).hypot(y - to.1) < 6.0,
        "{x} {y} instead of {to:?}"
    );
}

#[test]
fn fcm010_the_wheel_and_two_fingers_go_ahead() {
    let mut rt = flying();
    let before = rt.state.solid_state.camera();
    let (x, y) = beside(&rt, 0.0, 0.0);
    let mut pinch = MagnifyEvent::default();
    (pinch.x, pinch.y, pinch.delta) = (x, y, 0.5);
    rt.magnify_event(pinch);
    settle(&mut rt);
    let after = rt.state.solid_state.camera();
    assert_eq!(after.distance, before.distance);
    assert!(after.place()[2] < before.place()[2] - 1.0, "{after:?}");
    focus(&mut rt, "view/canvas");
    rt.wheel_event(WheelEvent::new(0.0, -50.0).at(x, y));
    settle(&mut rt);
    let back = rt.state.solid_state.camera();
    assert!(back.place()[2] > after.place()[2], "{back:?}");
}

#[test]
fn fcm011_every_way_of_flying_has_a_key() {
    let mut rt = flying();
    focus(&mut rt, "view/canvas");
    let text = |letter: &str| Key::Text(letter.into());
    // From the front: right is x, up is y, ahead is -z.
    for (key, axis, sign) in [
        (text("w"), 2, -1.0),
        (Key::Up, 2, -1.0),
        (text("s"), 2, 1.0),
        (Key::Down, 2, 1.0),
        (text("a"), 0, -1.0),
        (Key::Left, 0, -1.0),
        (text("d"), 0, 1.0),
        (Key::Right, 0, 1.0),
        (text("e"), 1, 1.0),
        (text("q"), 1, -1.0),
    ] {
        let mut ways = [Mods::NONE, SHIFT].map(|mods| {
            rt.state.solid_state.set_camera(front());
            press(&mut rt, key.clone(), mods);
            let place = rt.state.solid_state.camera().place();
            (place[axis] - front().place()[axis]) * sign
        });
        assert!(ways[0] > 0.1, "{key:?}: {ways:?}");
        ways[1] -= ways[0] * 4.0;
        assert!(ways[1].abs() < 0.01, "with Shift {key:?}: {ways:?}");
    }
    rt.state.solid_state.set_camera(front());
    press(&mut rt, Key::Left, ALT);
    let camera = rt.state.solid_state.camera();
    assert!(near(camera.place(), front().place(), 1e-3));
    assert!(camera.ahead()[0] < -0.1, "looks to the left: {camera:?}");
    // The other keys are as before.
    press(&mut rt, text("7"), Mods::NONE);
    assert!(rt.state.solid_state.camera().up > 1.4, "from above");
}

#[test]
fn fcm012_the_tool_is_there_only_if_the_host_asks() {
    assert!(element(&run(Page::Solid), "view/fly").is_none());
    assert!(element(&flying(), "view/fly").is_some());
}

#[test]
fn fcm013_people_cannot_move_a_camera_that_the_host_guides() {
    let mut app = app(Page::Solid);
    (app.flying, app.guided) = (true, true);
    app.solid_state.set_tool(Tool::Fly);
    let mut rt = run_app(app, SIZE);
    for button in ["fly", "turn", "pan", "in", "out", "fit", "front"] {
        assert!(
            element(&rt, &format!("view/{button}")).is_none(),
            "{button}"
        );
    }
    let (from, to) = (beside(&rt, 0.0, 80.0), beside(&rt, 90.0, 40.0));
    drag(&mut rt, from, to);
    let mut pinch = MagnifyEvent::default();
    (pinch.x, pinch.y, pinch.delta) = (from.0, from.1, 0.5);
    rt.magnify_event(pinch);
    focus(&mut rt, "view/canvas");
    rt.wheel_event(WheelEvent::new(0.0, 50.0).at(from.0, from.1));
    for key in ["w", "+", "0", "7"] {
        press(&mut rt, Key::Text(key.into()), Mods::NONE);
    }
    press(&mut rt, Key::Left, Mods::NONE);
    assert_eq!(rt.state.solid_state.camera(), front());
    let at = solid_at(&rt, [2.0, 0.0, 0.5]);
    press_at(&mut rt, at);
    assert_eq!(selected(&rt), ["b"]);
    // A tool of the scene can be put away again.
    for tool in [Tool::Measure, Tool::Turn] {
        click(&mut rt, "view/measure");
        assert_eq!(rt.state.solid_state.tool(), tool);
    }
}

#[test]
fn fcm001_people_press_what_they_see_with_a_camera_that_leans() {
    let mut app = app(Page::Solid);
    let mut camera = Camera3::between([3.0, 2.5, 9.0], [1.0, 0.0, 0.0]).unwrap();
    camera.lean = 0.9;
    app.solid_state.set_camera(camera);
    let mut rt = run_app(app, SIZE);
    for (place, name) in [([2.0, 0.0, 0.5], "b"), ([-2.0, 0.0, 0.5], "a")] {
        let at = solid_at(&rt, place);
        press_at(&mut rt, at);
        assert_eq!(selected(&rt), [name]);
    }
}
