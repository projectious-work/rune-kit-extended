//! Mind maps on a canvas (`canvas@v1`), without a window. The tests write pictures to
//! `target/gallery/canvas-mind/`.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "canvas")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, nodes, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, Form, Hue, Mind, MindFlow, Object,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasState, CanvasView};

const TEXT: &str = "Garden party\n\tFood\n\t\tSalads\n\t\tBread and cheese\n\t\tLemonade for the children\n\tGuests\n\t\tFamily\n\t\tNeighbors\n\tDate\n\t\tA Saturday in June\n\t\tRain: move to the barn\n\tMusic\n\t\tPlaylist\n";
const WIDE: (f32, f32) = (1000.0, 620.0);
const PHONE: (f32, f32) = (360.0, 640.0);

struct App {
    kit: Kit,
    sketch: CanvasState,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = app.kit.clone().with_touch_controls(cx.touch_controls());
    let mut layer = Vec::new();
    let canvas = CanvasView::new(
        "c",
        "Party",
        |a: &App| &a.sketch,
        |a: &mut App| &mut a.sketch,
    )
    .without_toolbar()
    .build_in(app, &kit, &mut layer);
    root(
        col().w_full().h_full().fill(kit.c.page).child(canvas),
        layer,
    )
}

fn open(mind: Mind, area: [f32; 4], dark: bool, size: (f32, f32), touch: bool) -> Runtime<App> {
    let mut canvas = Canvas::new();
    let form = Form::Object(Box::new(Object::Mind(mind)));
    canvas.add(Element::new(Id::new("m"), form, area)).unwrap();
    let app = App {
        kit: Kit::neutral(dark),
        sketch: CanvasState::new(canvas),
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    rt.set_touch_controls(touch);
    with_text(&mut rt);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn party(flow: MindFlow) -> Mind {
    let mut mind = Mind::from_outline(TEXT).unwrap();
    mind.flow = flow;
    mind
}

/// A map that the user has gone into.
fn inside() -> Runtime<App> {
    let mut rt = open(
        party(MindFlow::Both),
        [0.0, 0.0, 700.0, 240.0],
        false,
        WIDE,
        false,
    );
    enter(&mut rt);
    rt
}

fn enter(rt: &mut Runtime<App>) {
    rt.state.sketch.choose([Id::new("m")]);
    settle(rt);
    let [x, y, _, _] = rect(rt, "c/stage");
    tap(rt, [x + 3.0, y + 3.0, 1.0, 1.0], 0.5);
    settle(rt);
    rt.state.sketch.choose([Id::new("m")]);
    press(rt, Key::Enter);
}

fn text(rt: &Runtime<App>) -> String {
    mind(rt).root.outline()
}

fn mind(rt: &Runtime<App>) -> Mind {
    let Form::Object(object) = &rt.state.sketch.canvas().get(&Id::new("m")).unwrap().form else {
        unreachable!()
    };
    let Object::Mind(mind) = &**object else {
        unreachable!()
    };
    mind.clone()
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

fn topic(way: &str) -> String {
    format!("c/object/m/topic{way}")
}

fn with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn drag(rt: &mut Runtime<App>, from: (f32, f32), to: (f32, f32), picture: Option<&str>) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        let at = |i: f32, j: f32| i + (j - i) * part;
        rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
        settle(rt);
    }
    if let Some(name) = picture {
        save(rt, WIDE, "canvas-mind", name);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

fn center(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, key);
    (x + w / 2.0, y + h / 2.0)
}

#[test]
fn cnv260_the_three_ways_to_arrange_look_well() {
    for (flow, name) in [
        (MindFlow::Right, "right"),
        (MindFlow::Both, "both"),
        (MindFlow::Down, "down"),
    ] {
        for dark in [false, true] {
            let mut rt = open(party(flow), [0.0, 0.0, 800.0, 480.0], dark, WIDE, false);
            let look = if dark { "dark" } else { "light" };
            save(&mut rt, WIDE, "canvas-mind", &format!("{name}-{look}"));
        }
    }
}

#[test]
fn cnv274_keys_write_a_map() {
    let mut rt = open(Mind::default(), [0.0, 0.0, 160.0, 56.0], false, WIDE, false);
    rt.state.sketch.set_style(rt.state.sketch.style());
    enter(&mut rt);
    typed(&mut rt, "Plan");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Tab);
    typed(&mut rt, "One");
    press(&mut rt, Key::Tab);
    typed(&mut rt, "Deep");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    typed(&mut rt, "Wide");
    save(&mut rt, WIDE, "canvas-mind", "writing");
    press(&mut rt, Key::Enter);
    assert_eq!(text(&rt), "Plan\n\tOne\n\t\tDeep\n\t\tWide\n");
    // The way back is one step for each topic.
    let undo = Mods {
        ctrl: true,
        cmd: cfg!(target_os = "macos"),
        ..Mods::default()
    };
    with(&mut rt, Key::Text("z".into()), undo);
    assert_eq!(text(&rt), "Plan\n\tOne\n\t\tDeep\n");
    // The user is still in the map.
    assert_eq!(names(&rt, "tree-item").len(), 3);
    press(&mut rt, Key::Escape);
    assert_eq!(names(&rt, "tree-item").len(), 0);
}

#[test]
fn cnv275_a_topic_is_dragged_below_and_beside_another_one() {
    let mut rt = inside();
    assert_eq!(names(&rt, "tree-item").len(), 13);
    let (from, to) = (center(&rt, &topic("/1/0")), center(&rt, &topic("/0")));
    drag(&mut rt, from, to, Some("drag-below"));
    let mind = mind(&rt);
    assert_eq!(mind.root.topics[0].topics[3].text, "Family");
    assert_eq!(mind.root.topics[1].topics.len(), 1);
    // Above the first one.
    let from = center(&rt, &topic("/0/3"));
    let [x, y, w, _] = rect(&rt, &topic("/0/0"));
    drag(&mut rt, from, (x + w / 2.0, y - 2.0), Some("drag-beside"));
    assert_eq!(self::mind(&rt).root.topics[0].topics[0].text, "Family");
    // Far away it stays where it was.
    let before = text(&rt);
    let from = center(&rt, &topic("/0/0"));
    drag(&mut rt, from, (from.0 + 30.0, 612.0), None);
    assert_eq!(text(&rt), before);
}

#[test]
fn cnv266_space_folds_a_topic() {
    let mut rt = inside();
    let before = rect(&rt, &topic(""));
    rt.click(&topic("/0"));
    settle(&mut rt);
    press(&mut rt, Key::Text(" ".into()));
    assert!(mind(&rt).root.topics[0].folded);
    assert_eq!(names(&rt, "tree-item").len(), 10);
    let after = rect(&rt, &topic(""));
    assert!((before[0] - after[0]).abs() < 0.6 && (before[1] - after[1]).abs() < 0.6);
    save(&mut rt, WIDE, "canvas-mind", "folded");
    // A press on the number opens it again.
    let [x, y, w, h] = rect(&rt, &topic("/0"));
    rt.pointer_down(x + w - 8.0, y + h / 2.0);
    rt.pointer_up(x + w - 8.0, y + h / 2.0);
    settle(&mut rt);
    assert!(!mind(&rt).root.topics[0].folded);
}

#[test]
fn cnv276_the_buttons_do_what_the_keys_do() {
    let mut rt = inside();
    rt.click(&topic("/2"));
    settle(&mut rt);
    let part = |part: &str| format!("c/object/m/bar/{part}");
    rt.click(&part("color"));
    settle(&mut rt);
    save(&mut rt, WIDE, "canvas-mind", "colors");
    rt.click(&part("colors/3"));
    settle(&mut rt);
    let red = Some(CanvasColor::Named(Hue::Red));
    assert_eq!(mind(&rt).color(&[2, 0]), red);
    rt.click(&part("flow-down"));
    settle(&mut rt);
    assert_eq!(mind(&rt).flow, MindFlow::Down);
    rt.click(&part("remove"));
    settle(&mut rt);
    assert_eq!(mind(&rt).root.topics.len(), 3);
    rt.click(&part("below"));
    settle(&mut rt);
    typed(&mut rt, "New");
    // A press beside the map leaves it and keeps what was written.
    let [x, y, _, h] = rect(&rt, "c/stage");
    rt.pointer_down(x + 5.0, y + h - 5.0);
    rt.pointer_up(x + 5.0, y + h - 5.0);
    settle(&mut rt);
    assert!(text(&rt).contains("New"), "{}", text(&rt));
    assert_eq!(names(&rt, "tree-item").len(), 0);
}

#[test]
fn cnv277_the_buttons_stay_in_a_narrow_view_and_can_be_touched() {
    let mut rt = open(
        party(MindFlow::Both),
        [0.0, 0.0, 700.0, 240.0],
        false,
        PHONE,
        true,
    );
    enter(&mut rt);
    save(&mut rt, PHONE, "canvas-mind", "phone");
    let stage = rect(&rt, "c/stage");
    for part in [
        "below",
        "beside",
        "fold",
        "remove",
        "color",
        "flow-right",
        "flow-down",
    ] {
        let [x, y, w, h] = rect(&rt, &format!("c/object/m/bar/{part}"));
        assert!(w >= 43.9 && h >= 43.9, "{part}: {w} {h}");
        assert!(
            x >= stage[0] && x + w <= stage[0] + stage[2] && y >= stage[1],
            "{part}"
        );
    }
    // Two even rows.
    let left = |part: &str| rect(&rt, &format!("c/object/m/bar/{part}"))[0];
    assert!((left("below") - left("color")).abs() < 0.1);
    let below = rect(&rt, "c/object/m/bar/below");
    tap(&mut rt, below, 1.0);
    assert_eq!(names(&rt, "tree-item").len(), 14);
}

#[test]
fn cnv278_assistive_technology_learns_of_levels_and_the_choice() {
    let mut rt = inside();
    press(&mut rt, Key::Right);
    let all = nodes(&rt, "tree-item");
    let food = all.iter().find(|n| n["name"] == "Food").unwrap();
    assert!(food.to_string().contains("\"level\":2"), "{food}");
    assert!(food.to_string().contains("expanded"), "{food}");
    let tree = nodes(&rt, "tree");
    assert_eq!(tree.len(), 1);
    assert!(!rt.state.sketch.run(CanvasCommand::Redo));
}

#[test]
fn cnv279_the_drawing_follows_the_chosen_topic() {
    let mut rt = inside();
    rt.state.sketch.show([0.0, 0.0, 150.0, 100.0]);
    settle(&mut rt);
    let stage = rect(&rt, "c/stage");
    for key in [Key::Right, Key::Right, Key::Tab] {
        press(&mut rt, key);
    }
    let [x, y, w, h] = rect(&rt, &topic("/0/1/0"));
    let sees = x >= stage[0] && x + w <= stage[0] + stage[2];
    assert!(
        sees && y >= stage[1] && y + h <= stage[1] + stage[3],
        "{x} {y} {w} {h}"
    );
}
