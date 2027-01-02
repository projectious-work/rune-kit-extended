//! Mind maps on the canvas, `CNV-264` to `CNV-279`: what a user does in them.

use rune_kit_extended::model::canvas::{Canvas, Mind, MindFlow, Object};
use rune_kit_extended::rune::{Key, Runtime, clipboard};
use rune_kit_extended::view::canvas::{CanvasCommand, CanvasState};
use rune_kit_extended::view::messages::CanvasMindMessages;
use serde_json::Value;

use crate::minds::{sample, topic};
use crate::rig::{
    ALT, App, CTRL, Picture, Setup, act, announced, assert_targets, canvas, close, control,
    controls, double_at, drag, drawing, drawn, edit, fits, has_words, hold, holds, id, middle,
    object, object_of, open, open_with, overlap, press_at, press_ground, spot, spots, times,
};
use crate::support::{focused, nodes, press, press_with, settle, type_text};

fn words() -> CanvasMindMessages {
    CanvasMindMessages::default()
}

fn on_canvas(mut mind: Mind, flow: MindFlow) -> Canvas {
    mind.flow = flow;
    drawing([object(
        "m",
        Object::Mind(mind),
        [300.0, 250.0, 500.0, 300.0],
    )])
}

fn mind(rt: &Runtime<App>) -> &Mind {
    match object_of(canvas(rt), "m") {
        Object::Mind(mind) => mind,
        other => panic!("{other:?}"),
    }
}

fn outline(rt: &Runtime<App>) -> String {
    mind(rt).root.outline().trim_end().to_owned()
}

/// Goes into the map with a double click on the topic in the middle and chooses it.
fn go_in(rt: &mut Runtime<App>) {
    let at = middle(spot(rt, "Root"));
    double_at(rt, at);
    press_at(rt, middle(spot(rt, "Root")));
}

fn inside(mind: Mind, flow: MindFlow) -> Runtime<App> {
    let mut rt = open(on_canvas(mind, flow));
    go_in(&mut rt);
    rt
}

fn pick(rt: &mut Runtime<App>, text: &str) {
    let at = middle(spot(rt, text));
    press_at(rt, at);
}

/// `CNV-264`: Alt with an arrow key moves the chosen topic as it is seen on the screen.
#[test]
fn cnv264_alt_moves_the_topic_in_the_direction_seen() {
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "B");
    press_with(&mut rt, Key::Up, ALT);
    assert_eq!(topic(mind(&rt), &[0]), "B");
    press_with(&mut rt, Key::Down, ALT);
    assert_eq!(topic(mind(&rt), &[1]), "B");
    press_with(&mut rt, Key::Right, ALT);
    assert_eq!(topic(mind(&rt), &[0, 2]), "B");
    press_with(&mut rt, Key::Left, ALT);
    assert_eq!(topic(mind(&rt), &[1]), "B");
    // Downwards, the neighbors stand side by side.
    let mut rt = inside(sample(), MindFlow::Down);
    pick(&mut rt, "B");
    press_with(&mut rt, Key::Left, ALT);
    assert_eq!(topic(mind(&rt), &[0]), "B");
    press_with(&mut rt, Key::Right, ALT);
    assert_eq!(topic(mind(&rt), &[1]), "B");
}

/// `CNV-267`: copying and pasting in a map use text with one tab for each level.
#[test]
fn cnv267_a_branch_is_copied_and_pasted_as_text() {
    let mut rt = open(on_canvas(sample(), MindFlow::Right));
    let board = clipboard::memory();
    rt.use_clipboard(&board);
    go_in(&mut rt);
    pick(&mut rt, "C");
    rt.paste("X\n\tY");
    settle(&mut rt);
    assert_eq!(mind(&rt).get(&[2, 1]).unwrap().text, "X");
    assert_eq!(mind(&rt).get(&[2, 1, 0]).unwrap().text, "Y");
    pick(&mut rt, "A");
    press_with(&mut rt, Key::Command('c'), CTRL);
    pick(&mut rt, "B");
    press_with(&mut rt, Key::Command('v'), CTRL);
    let b = mind(&rt)
        .root
        .topics
        .iter()
        .find(|t| t.text == "B")
        .unwrap();
    assert_eq!(b.outline().trim_end(), "B\n\tA\n\t\tA1\n\t\tA2");
}

/// `CNV-268`: a text that would exceed the limits changes nothing, and the map says so.
#[test]
fn cnv268_the_map_says_that_it_is_full() {
    let mut rt = inside(sample(), MindFlow::Right);
    let before = mind(&rt).clone();
    announced(&mut rt);
    rt.paste(
        (0..1_000)
            .map(|n| format!("t{n}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    settle(&mut rt);
    assert_eq!(*mind(&rt), before);
    let told = announced(&mut rt);
    let full = words().full;
    assert!(told.iter().any(|t| fits(&full, t)), "{told:?}");
}

/// `CNV-272`: the topic in the middle stays where it is while the map changes.
#[test]
fn cnv272_the_middle_stays_in_its_place() {
    for flow in MindFlow::ALL {
        let mut rt = inside(sample(), flow);
        let at = |rt: &Runtime<App>| drawn(rt, middle(spot(rt, "Root")));
        let before = at(&rt);
        for word in ["One", "Two", "Three"] {
            pick(&mut rt, "Root");
            press(&mut rt, Key::Tab);
            type_text(&mut rt, word);
            press(&mut rt, Key::Enter);
        }
        pick(&mut rt, "A");
        press(&mut rt, Key::Text(" ".into()));
        let now = at(&rt);
        assert!(
            close(before[0], now[0], 1.0) && close(before[1], now[1], 1.0),
            "{flow:?}: {before:?} {now:?}"
        );
    }
}

/// `CNV-273`: a new topic without a text goes away; an unfinished text stays when the user leaves.
#[test]
fn cnv273_empty_topics_go_and_unfinished_texts_stay() {
    let mut rt = inside(sample(), MindFlow::Right);
    let before = mind(&rt).clone();
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Escape);
    assert_eq!(*mind(&rt), before);
    pick(&mut rt, "B");
    press(&mut rt, Key::Tab);
    press_ground(&mut rt);
    assert_eq!(*mind(&rt), before);
    go_in(&mut rt);
    pick(&mut rt, "B");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "half");
    press_ground(&mut rt);
    assert_eq!(mind(&rt).get(&[1, 0]).unwrap().text, "half");
}

/// `CNV-274`: the keys add, write, fold, remove and leave; adding and writing are one step.
#[test]
fn cnv274_the_keys_build_a_map() {
    let mut rt = inside(sample(), MindFlow::Right);
    let start = canvas(&rt).clone();
    pick(&mut rt, "B");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "B1");
    press(&mut rt, Key::Enter);
    assert_eq!(mind(&rt).get(&[1, 0]).unwrap().text, "B1");
    edit(&mut rt, |s| assert!(s.undo()));
    assert_eq!(*canvas(&rt), start);
    edit(&mut rt, |s| assert!(s.redo()));
    pick(&mut rt, "B1");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "B2");
    press(&mut rt, Key::Enter);
    assert_eq!(mind(&rt).get(&[1, 1]).unwrap().text, "B2");
    press(&mut rt, Key::Function(2));
    type_text(&mut rt, "x");
    press(&mut rt, Key::Enter);
    let now = &mind(&rt).get(&[1, 1]).unwrap().text;
    assert!(now.contains('x'), "{now}");
    press(&mut rt, Key::Delete);
    assert!(mind(&rt).get(&[1, 1]).is_none());
    pick(&mut rt, "A");
    press(&mut rt, Key::Text(" ".into()));
    assert!(mind(&rt).get(&[0]).unwrap().folded);
    press(&mut rt, Key::Escape);
    let before = canvas(&rt).get(&id("m")).unwrap().area;
    press(&mut rt, Key::Right);
    let now = canvas(&rt).get(&id("m")).unwrap().area;
    assert!(now[0] > before[0], "out of the map the key moves it");
}

/// `CNV-274`: Shift+Enter begins a new line.
#[test]
fn cnv274_shift_enter_begins_a_new_line() {
    let mut rt = inside(sample(), MindFlow::Right);
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "one");
    press_with(&mut rt, Key::Enter, crate::rig::SHIFT);
    type_text(&mut rt, "two");
    press(&mut rt, Key::Enter);
    let last = mind(&rt).root.topics.last().unwrap();
    assert_eq!(last.text, "one\ntwo");
}

/// `CNV-275`: a dragged topic is at the pointer and goes where it is let go.
#[test]
fn cnv275_a_dragged_topic_shows_where_it_goes() {
    let mut rt = inside(sample(), MindFlow::Right);
    let before = outline(&rt);
    let (from, to) = (middle(spot(&rt, "C1")), middle(spot(&rt, "B")));
    hold(&mut rt, from, to);
    let near = |r: &[f32; 4]| {
        holds(
            [r[0] - 30.0, r[1] - 30.0, r[2] + 60.0, r[3] + 60.0],
            [to.0, to.1, 0.0, 0.0],
        )
    };
    assert!(spots(&rt, "C1").iter().any(near));
    assert_eq!(outline(&rt), before, "nothing changes before it is let go");
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(outline(&rt), "Root\n\tA\n\t\tA1\n\t\tA2\n\tB\n\t\tC1\n\tC");
    let from = middle(spot(&rt, "C1"));
    drag(&mut rt, from, (1_150.0, 860.0));
    assert_eq!(outline(&rt), "Root\n\tA\n\t\tA1\n\t\tA2\n\tB\n\t\tC1\n\tC");
}

/// `CNV-276`: a bar adds, folds, removes and arranges; Alt+F10 leads to it.
#[test]
fn cnv276_a_bar_offers_what_the_keys_do() {
    let words = words();
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "A");
    act(&mut rt, &words.fold);
    assert!(mind(&rt).get(&[0]).unwrap().folded);
    pick(&mut rt, "B");
    act(&mut rt, &words.add_below);
    type_text(&mut rt, "B1");
    press(&mut rt, Key::Enter);
    assert_eq!(mind(&rt).get(&[1, 0]).unwrap().text, "B1");
    pick(&mut rt, "B1");
    act(&mut rt, &words.remove);
    assert!(mind(&rt).get(&[1, 0]).is_none());
    assert!(!controls(&rt, &words.color).is_empty());
    act(&mut rt, &words.flow_down);
    assert_eq!(mind(&rt).flow, MindFlow::Down);
    pick(&mut rt, "B");
    press_with(&mut rt, Key::Function(10), ALT);
    let bar = bar(&rt);
    let all = rt.elements();
    let own = all
        .iter()
        .find(|e| e.focused)
        .expect("something has the focus");
    assert!(holds(bar, own.rect), "{} {:?}", focused(&rt), own.rect);
}

fn bar(rt: &Runtime<App>) -> [f32; 4] {
    let all = rt.elements();
    let template = words().toolbar;
    let found = all.iter().find(|e| {
        let own = e.accessible_name.as_deref().or(e.label.as_deref());
        own.is_some_and(|own| fits(&template, own))
    });
    found.expect("the bar is there").rect
}

/// `CNV-277`: the bar keeps its size at every scale, stays in the view and has large targets on touch.
#[test]
fn cnv277_the_bar_keeps_its_size_and_stays_in_view() {
    let mut rt = inside(sample(), MindFlow::Right);
    let before = bar(&rt);
    edit(&mut rt, |s| {
        for _ in 0..4 {
            s.run(CanvasCommand::ZoomIn);
        }
    });
    let after = bar(&rt);
    assert!(close(before[2], after[2], 1.0) && close(before[3], after[3], 1.0));
    for move_to in [[300.0, 250.0], [700.0, 450.0]] {
        edit(&mut rt, |s| s.show([move_to[0], move_to[1], 300.0, 225.0]));
        let bar = bar(&rt);
        assert!(holds([0.0, 0.0, 1_200.0, 900.0], bar), "{bar:?}");
    }
    let setup = Setup {
        touch: true,
        ..Setup::default()
    };
    let canvas = on_canvas(sample(), MindFlow::Right);
    let mut rt = open_with(CanvasState::new(canvas), setup);
    go_in(&mut rt);
    let bar = bar(&rt);
    assert_targets(&rt, |c| holds(bar, c.rect));
}

fn item(rt: &mut Runtime<App>, text: &str) -> Value {
    let all = nodes(rt);
    let own = |n: &&Value| {
        n["role"] == "treeitem" && n["name"].as_str().is_some_and(|t| has_words(t, text))
    };
    all.iter()
        .find(own)
        .unwrap_or_else(|| panic!("no {text}"))
        .clone()
}

fn is(node: &Value, state: &str) -> bool {
    let states = node["states"].as_array();
    states.is_some_and(|all| all.iter().any(|s| s == state))
}

/// `CNV-278`: assistive technology gets a tree with levels, open topics and the chosen one.
#[test]
fn cnv278_the_topics_are_a_tree() {
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "B");
    assert!(nodes(&mut rt).iter().any(|n| n["role"] == "tree"));
    let level = |node: &Value| node["level"].as_i64().unwrap_or(0);
    let (root, a, a1) = (
        item(&mut rt, "Root"),
        item(&mut rt, "A"),
        item(&mut rt, "A1"),
    );
    assert_eq!(level(&a), level(&root) + 1);
    assert_eq!(level(&a1), level(&root) + 2);
    assert!(is(&a, "expanded") && !is(&a1, "expanded"));
    assert!(is(&item(&mut rt, "B"), "selected") && !is(&a, "selected"));
    pick(&mut rt, "A");
    press(&mut rt, Key::Text(" ".into()));
    assert!(is(&item(&mut rt, "A"), "collapsed"));
}

/// `CNV-279`: the drawing moves so that a topic can be seen that a key chooses or adds.
#[test]
fn cnv279_the_drawing_follows_the_keys() {
    let long = (0..60).map(|n| format!("\tt{n:02}"));
    let text = format!("Root\n{}", long.collect::<Vec<_>>().join("\n"));
    let mut rt = inside(Mind::from_outline(&text).unwrap(), MindFlow::Right);
    edit(&mut rt, |s| {
        s.run(CanvasCommand::ZoomReset);
    });
    let window = [0.0, 0.0, 1_200.0, 900.0];
    press(&mut rt, Key::Right);
    times(&mut rt, &Key::Down, 59);
    assert!(holds(window, spot(&rt, "t59")), "{:?}", spot(&rt, "t59"));
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "last");
    press(&mut rt, Key::Enter);
    assert!(holds(window, spot(&rt, "last")));
    let _ = control(&rt, &words().remove);
}

/// `CNV-274`: a letter begins to write, as F2 does.
#[test]
fn cnv274_a_letter_begins_to_write() {
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "B");
    type_text(&mut rt, "quay");
    press(&mut rt, Key::Enter);
    let now = &mind(&rt).get(&[1]).unwrap().text;
    assert!(now.contains("quay"), "{now}");
}

/// `CNV-276`: the bar adds a topic beside the chosen one and gives it a color.
#[test]
fn cnv276_the_bar_adds_beside_and_colors() {
    let words = words();
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "B");
    act(&mut rt, &words.add_beside);
    type_text(&mut rt, "next");
    press(&mut rt, Key::Enter);
    let all = mind(&rt).root.topics.iter().map(|t| t.text.as_str());
    assert_eq!(all.collect::<Vec<_>>(), ["A", "B", "next", "C"]);
    pick(&mut rt, "B");
    assert_eq!(mind(&rt).get(&[1]).unwrap().color, None);
    let stops = |rt: &Runtime<App>| -> Vec<([f32; 4], String)> {
        let all = rt.elements().into_iter();
        let all = all.filter(|e| e.focusable && !e.exiting && !e.disabled);
        all.map(|e| {
            let own = e.accessible_name.as_deref().or(e.label.as_deref());
            (e.rect, own.unwrap_or_default().to_owned())
        })
        .collect()
    };
    // The names of the colors are not said: each that comes with the press is one, but for "no color".
    let before = stops(&rt);
    act(&mut rt, &words.color);
    let new = stops(&rt).into_iter().find(|(rect, name)| {
        !name.is_empty() && *name != words.no_color && !before.iter().any(|b| b.0 == *rect)
    });
    let (rect, name) = new.expect("colors to choose from");
    press_at(&mut rt, middle(rect));
    let color = mind(&rt).get(&[1]).unwrap().color;
    assert!(color.is_some(), "{name} gives no color");
}

/// `CNV-275`: while a topic is dragged, a mark shows where it would go.
#[test]
fn cnv275_a_mark_shows_where_a_topic_would_go() {
    let mut rt = inside(sample(), MindFlow::Right);
    pick(&mut rt, "C1");
    let (from, [x, y, w, h]) = (middle(spot(&rt, "C1")), spot(&rt, "B"));
    let to = (x + w - 3.0, y + h / 2.0);
    let before = Picture::of(&mut rt, crate::rig::SIZE);
    hold(&mut rt, from, to);
    let during = Picture::of(&mut rt, crate::rig::SIZE);
    // What floats at the pointer, with room for its edge and its shadow.
    let wide = |r: [f32; 4]| [r[0] - 24.0, r[1] - 24.0, r[2] + 48.0, r[3] + 48.0];
    let all = spots(&rt, "C1").into_iter().map(wide);
    let floating: Vec<[f32; 4]> = all.filter(|r| holds(*r, [to.0, to.1, 0.0, 0.0])).collect();
    assert!(!floating.is_empty());
    // Around the topic "B", in parts of 4 by 4 points.
    let mut changed = 0;
    for row in 0..((h + 40.0) / 4.0) as u16 {
        for column in 0..((w + 140.0) / 4.0) as u16 {
            let left = x - 20.0 + f32::from(column) * 4.0;
            let part = [left, y - 20.0 + f32::from(row) * 4.0, 4.0, 4.0];
            let free = !floating.iter().any(|r| overlap(*r, part));
            changed += usize::from(free && before.part(part) != during.part(part));
        }
    }
    assert!(changed > 0, "nothing marks the place");
}
