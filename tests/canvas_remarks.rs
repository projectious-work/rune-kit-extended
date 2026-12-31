//! Conversations on a canvas (`canvas@v1`), without a window. The tests write pictures to
//! `target/gallery/canvas-remarks/`.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "canvas")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, Form, Hatch, Hue, RemarkChange, Words,
};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::canvas::{
    CanvasCommand, CanvasEvent, CanvasPanel, CanvasState, CanvasTool, CanvasView,
};
use rune_kit_extended::view::messages::german;

const WIDE: (f32, f32) = (1100.0, 640.0);
const PHONE: (f32, f32) = (360.0, 640.0);

struct App {
    kit: Kit,
    sketch: CanvasState,
    /// What goes to the others.
    sent: Vec<RemarkChange>,
    changes: usize,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = app.kit.clone().with_touch_controls(cx.touch_controls());
    let mut layer = Vec::new();
    let canvas = CanvasView::new(
        "c",
        "Plan",
        |a: &App| &a.sketch,
        |a: &mut App| &mut a.sketch,
    )
    .on_event(|app, event, _| match event {
        CanvasEvent::Remarked(change) => app.sent.push(change),
        CanvasEvent::Changed => app.changes += 1,
        _ => {}
    })
    .build_in(app, &kit, &mut layer);
    root(
        col().w_full().h_full().fill(kit.c.page).child(canvas),
        layer,
    )
}

fn people(me: &str) -> People {
    let all = [
        ("ada", "Ada Lind"),
        ("ben", "Ben Okafor"),
        ("chris", "Chris"),
    ];
    let all = all.map(|(id, name)| Person::new(Id::new(id), name));
    People::new(Id::new(me), all.into()).unwrap()
}

fn shape(id: &str, form: Form, area: [f32; 4], words: &str, hue: Hue) -> Element {
    let mut element = Element::new(Id::new(id), form, area);
    element.look.ink = CanvasColor::Named(hue);
    element.look.fill = Some(CanvasColor::Named(hue));
    element.look.hatch = Hatch::Solid;
    element.label = Some(Words::new(words));
    element
}

fn open(me: &str, kit: Kit, size: (f32, f32), touch: bool) -> Runtime<App> {
    let mut canvas = Canvas::new();
    let all = [
        shape(
            "order",
            Form::Ellipse,
            [0.0, 0.0, 180.0, 100.0],
            "Order arrives",
            Hue::Green,
        ),
        shape(
            "pack",
            Form::Rectangle,
            [320.0, 0.0, 190.0, 100.0],
            "Pack the parcel",
            Hue::Blue,
        ),
        shape(
            "send",
            Form::Rectangle,
            [320.0, 220.0, 190.0, 100.0],
            "Send it",
            Hue::Violet,
        ),
    ];
    canvas.add_all(all).unwrap();
    let mut sketch = CanvasState::new(canvas);
    sketch.set_people(people(me));
    sketch.set_zone(Zone::new("Europe/Berlin").unwrap());
    // 2026-07-02, 14:05 in Berlin.
    sketch.set_now(Instant::parse("2026-07-02T12:05:00Z").unwrap());
    let dark = kit.dark;
    let app = App {
        kit,
        sketch,
        sent: Vec::new(),
        changes: 0,
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    rt.set_touch_controls(touch);
    with_text(&mut rt);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn light(me: &str) -> Runtime<App> {
    open(me, Kit::neutral(false), WIDE, false)
}

fn click(rt: &mut Runtime<App>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there");
    rt.click(key);
    settle(rt);
}

fn point(rt: &mut Runtime<App>, at: (f32, f32)) {
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    settle(rt);
    rt.pointer_up(at.0, at.1);
    settle(rt);
}

/// Goes on with Tab until the element with this key has the keyboard.
fn focus(rt: &mut Runtime<App>, key: &str) {
    for _ in 0..80 {
        if rt.presented_focus_key() == Some(key) {
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("Tab does not lead to {key}");
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

/// Where a share of an element is in the window.
fn on(rt: &Runtime<App>, id: &str, [a, b]: [f32; 2]) -> (f32, f32) {
    let all = rt.state.sketch.canvas();
    let [x, y, w, h] = all.get(&Id::new(id)).unwrap().area;
    let [left, top, wide, high] = rect(rt, "c/stage");
    // All of the drawing shows in the middle, not larger than life.
    let room = [wide - 64.0, high - 64.0];
    let scale = rt.state.sketch.scale();
    assert!(scale <= (room[0] / 510.0).min(room[1] / 320.0).min(1.0) + 0.01);
    (
        left + wide / 2.0 + (x + a * w - 255.0) * scale,
        top + high / 2.0 + (y + b * h - 160.0) * scale,
    )
}

/// Writes a comment on an element with the tool. The panel is open afterwards.
fn comment(rt: &mut Runtime<App>, id: &str, share: [f32; 2], text: &str) -> Id {
    rt.state.sketch.show_all();
    rt.state.sketch.set_panel(CanvasPanel::Remarks, false);
    settle(rt);
    settle(rt);
    rt.state.sketch.set_tool(CanvasTool::Comment);
    settle(rt);
    let at = on(rt, id, share);
    point(rt, at);
    typed(rt, text);
    click(rt, "c/remarks/new/send");
    let threads = rt.state.sketch.remarks().threads();
    threads.last().unwrap().id().clone()
}

/// Gives everything that one side sent to the other.
fn pass(from: &mut Runtime<App>, by: &str, to: &mut Runtime<App>) {
    for change in std::mem::take(&mut from.state.sent) {
        to.state.sketch.apply_remark(&change, &Id::new(by)).unwrap();
    }
    settle(to);
}

fn mark(id: &Id) -> String {
    format!("c/remark/{}", id.as_str().replace('/', "%2F"))
}

fn drag(rt: &mut Runtime<App>, key: &str, by: (f32, f32)) {
    let [x, y, w, h] = rect(rt, key);
    let from = (x + w / 2.0, y + h / 2.0);
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        rt.pointer_move(from.0 + by.0 * part, from.1 + by.1 * part);
        settle(rt);
    }
    rt.pointer_up(from.0 + by.0, from.1 + by.1);
    settle(rt);
}

#[test]
fn cnv315_a_press_with_the_tool_begins_a_conversation_about_what_is_there() {
    let mut rt = light("ada");
    let id = comment(&mut rt, "pack", [0.9, 0.2], "Which box?");
    let sketch = &rt.state.sketch;
    assert_eq!(sketch.tool(), CanvasTool::Select);
    let thread = sketch.remarks().get(&id).unwrap();
    assert_eq!(thread.notes()[0].note.text, "Which box?");
    assert_eq!(thread.notes()[0].note.name, "Ada Lind");
    let (on, share) = thread.spot().on.clone().unwrap();
    assert_eq!(on, Id::new("pack"));
    assert!(
        (share[0] - 0.9).abs() < 0.02 && (share[1] - 0.2).abs() < 0.02,
        "{share:?}"
    );
    assert_eq!(rt.state.sent.len(), 1);
    assert_eq!(rt.state.changes, 0, "a comment is no change of the drawing");
    assert!(!sketch.can_undo());
    let name = "Comment by Ada Lind: Rectangle Pack the parcel. Comments: 1";
    let all = names(&rt, "button");
    assert!(
        all.iter()
            .any(|n| n.starts_with("Comment by Ada Lind: ") && n.contains("Pack")),
        "{name} is not in {all:?}"
    );
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("14:05"), "the time of the host in its zone");
}

#[test]
fn cnv315_a_comment_begins_with_keys_alone() {
    let mut rt = light("ada");
    rt.state.sketch.choose([Id::new("send")]);
    focus(&mut rt, "c/stage");
    settle(&mut rt);
    press(&mut rt, Key::Text("c".into()));
    typed(&mut rt, "By when?");
    let mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Enter,
        mods,
    });
    settle(&mut rt);
    let remarks = rt.state.sketch.remarks();
    assert_eq!(
        remarks.threads()[0].spot().on.as_ref().unwrap().0,
        Id::new("send")
    );
    let id = remarks.threads()[0].id().clone();
    // Without a choice the key takes the tool, and Enter puts the comment in the middle.
    rt.state.sketch.choose([]);
    focus(&mut rt, "c/stage");
    press(&mut rt, Key::Text("c".into()));
    assert_eq!(rt.state.sketch.tool(), CanvasTool::Comment);
    press(&mut rt, Key::Enter);
    assert!(rt.find("c/remark-draft").is_some());
    // Escape gives an empty comment up.
    press(&mut rt, Key::Escape);
    assert!(rt.find("c/remark-draft").is_none());
    let before = rt.state.sketch.remarks().get(&id).unwrap().spot().at;
    focus(&mut rt, &mark(&id));
    settle(&mut rt);
    press(&mut rt, Key::Right);
    let after = rt.state.sketch.remarks().get(&id).unwrap().spot().at;
    assert!(
        after[0] > before[0] && after[1] == before[1],
        "{before:?} {after:?}"
    );
}

#[test]
fn cnv316_two_people_talk_and_both_see_the_same() {
    let (mut ada, mut ben) = (light("ada"), light("ben"));
    let id = comment(&mut ada, "order", [0.5, 0.1], "Who takes it?");
    pass(&mut ada, "ada", &mut ben);
    click(&mut ben, &mark(&id));
    assert!(ben.state.sketch.panel_is_open(CanvasPanel::Remarks));
    let reply = format!("c/remarks/thread/{}/reply", id.as_str().replace('/', "%2F"));
    click(&mut ben, &reply);
    typed(&mut ben, "I do.");
    click(&mut ben, &format!("{reply}/send"));
    click(&mut ben, &reply.replace("/reply", "/resolve"));
    pass(&mut ben, "ben", &mut ada);
    assert_eq!(ada.state.sketch.remarks(), ben.state.sketch.remarks());
    let thread = ada.state.sketch.remarks().get(&id).unwrap();
    assert!(thread.is_resolved());
    assert_eq!(thread.notes().len(), 2);
    assert!(
        ada.find(&mark(&id)).is_none(),
        "what is done leaves the drawing"
    );
    let [x, y, w, h] = rect(&ada, "c/remarks/filter");
    point(&mut ada, (x + w / 2.0, y + h / 2.0));
    assert!(ada.find(&mark(&id)).is_some(), "until the list shows it");
    let tree = ada.accessibility_json().to_string();
    assert!(tree.contains("Ben Okafor") && tree.contains("I do."));
}

#[test]
fn cnv317_a_mark_is_dragged_elsewhere_and_goes_along_with_its_element() {
    let mut rt = light("ada");
    let id = comment(&mut rt, "pack", [0.5, 0.5], "Here?");
    let key = mark(&id);
    settle(&mut rt);
    settle(&mut rt);
    let old = rect(&rt, &key);
    rt.state.sketch.choose([Id::new("pack")]);
    rt.state
        .sketch
        .edit(|canvas| canvas.change(&[Id::new("pack")], |e| e.area[1] += 40.0));
    settle(&mut rt);
    let new = rect(&rt, &key);
    let scale = rt.state.sketch.scale();
    assert!(
        (new[1] - old[1] - 40.0 * scale).abs() < 1.0,
        "{old:?} {new:?} {scale}"
    );
    let sent = rt.state.sent.len();
    drag(&mut rt, &key, (-120.0, 60.0));
    let spot = rt.state.sketch.remarks().get(&id).unwrap().spot().clone();
    assert_eq!(spot.on, None, "it stands beside all elements now");
    let there = rect(&rt, &key);
    assert!((there[0] - new[0] + 120.0).abs() < 1.0 && (there[1] - new[1] - 60.0).abs() < 1.0);
    assert_eq!(rt.state.sent.len(), sent + 1, "one change for one drag");
    // The conversation stays when its element is removed, and says so.
    let other = comment(&mut rt, "send", [0.5, 0.5], "And this?");
    let before = rect(&rt, &mark(&other));
    rt.state.sketch.choose([Id::new("send")]);
    assert!(rt.state.sketch.run(CanvasCommand::Remove));
    settle(&mut rt);
    assert_eq!(rect(&rt, &mark(&other)), before);
    assert!(
        rt.accessibility_json()
            .to_string()
            .contains("The element was removed")
    );
}

#[test]
fn cnv318_marks_that_cover_each_other_stand_as_one() {
    let mut rt = light("ada");
    for at in 0..3 {
        comment(&mut rt, "pack", [0.3 + 0.03 * at as f32, 0.5], "Near");
    }
    rt.state.sketch.set_panel(CanvasPanel::Remarks, false);
    comment(&mut rt, "order", [0.5, 0.5], "Far");
    let all = names(&rt, "button");
    assert!(all.iter().any(|n| n == "3 conversations here"), "{all:?}");
    let first = rt.state.sketch.remarks().threads()[0]
        .id()
        .as_str()
        .replace('/', "%2F");
    let scale = rt.state.sketch.scale();
    click(&mut rt, &format!("c/remarks-near/{first}"));
    assert!(rt.state.sketch.scale() > scale);
    let all = names(&rt, "button");
    assert_eq!(
        all.iter().filter(|n| n.starts_with("Comment by")).count(),
        3,
        "{all:?}"
    );
    save(&mut rt, WIDE, "canvas-remarks", "apart");
}

#[test]
fn cnv319_marks_can_be_hidden_and_who_only_looks_can_comment_unless_the_host_says_no() {
    let mut rt = light("ada");
    let id = comment(&mut rt, "pack", [0.5, 0.5], "Here?");
    focus(&mut rt, "c/stage");
    let mods = Mods {
        shift: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Text("C".into()),
        mods,
    });
    settle(&mut rt);
    assert!(rt.find(&mark(&id)).is_none());
    assert!(rt.state.sketch.run(CanvasCommand::ShowComments));
    rt.state.sketch.set_read_only(true);
    settle(&mut rt);
    comment(&mut rt, "send", [0.5, 0.5], "Only a look");
    assert_eq!(rt.state.sketch.remarks().threads().len(), 2);
    assert_eq!(rt.state.sketch.tool(), CanvasTool::Hand);
    rt.state.sketch.set_remarks_closed(true);
    settle(&mut rt);
    assert!(!rt.state.sketch.run(CanvasCommand::Comment));
    let sent = rt.state.sent.len();
    let spot = rt.state.sketch.remarks().get(&id).unwrap().spot().clone();
    drag(&mut rt, &mark(&id), (-60.0, 60.0));
    assert_eq!(rt.state.sketch.remarks().get(&id).unwrap().spot(), &spot);
    assert_eq!(rt.state.sent.len(), sent);
    assert!(
        !names(&rt, "button")
            .iter()
            .any(|n| n == "Reply" || n == "Resolve")
    );
    // Someone who works alone has no comments at all.
    let mut alone = light("ada");
    alone.state.sketch.set_people(People::default());
    settle(&mut alone);
    assert!(
        !alone
            .state
            .sketch
            .run(CanvasCommand::Take(CanvasTool::Comment))
    );
    assert!(alone.find("c/tools/comment").is_none());
}

/// A talk of several people, as pictures.
fn talk(rt: &mut Runtime<App>) {
    let mut ben = light("ben");
    let mut chris = light("chris");
    let id = comment(
        &mut ben,
        "pack",
        [0.95, 0.1],
        "The small boxes are gone. Do we take the large ones?",
    );
    comment(
        &mut ben,
        "order",
        [0.5, 0.95],
        "Orders from the shop come here, too.",
    );
    pass(&mut ben, "ben", &mut chris);
    comment(&mut chris, "send", [0.1, 0.9], "The van comes at four.");
    let mut all: Vec<_> = ben.state.sketch.remarks().log();
    all.extend(chris.state.sketch.remarks().log());
    for (by, change) in all {
        rt.state.sketch.apply_remark(&change, &by).unwrap();
    }
    settle(rt);
    let key = mark(&id);
    if rt.touch_controls() {
        let at = rect(rt, &key);
        tap(rt, at, 1.0);
    } else {
        click(rt, &key);
    }
    let reply = format!("c/remarks/thread/{}/reply", id.as_str().replace('/', "%2F"));
    if !rt.touch_controls() {
        click(rt, &reply);
        typed(rt, "Yes, until Friday.");
        click(rt, &format!("{reply}/send"));
    }
    settle(rt);
}

#[test]
fn cnv318_pictures_light_dark_and_on_a_phone() {
    let kits = [
        ("light", Kit::neutral(false), WIDE, false),
        ("dark", Kit::neutral(true), WIDE, false),
        ("german", german(Kit::neutral(false)), WIDE, false),
        ("phone", Kit::neutral(false), PHONE, true),
    ];
    #[cfg(feature = "theme-projectious")]
    let kits = kits.into_iter().chain([(
        "projectious",
        rune_kit_extended::view::theme_projectious::kit(
            rune_kit_extended::view::theme_projectious::AppearanceChoice::Light,
            &rune_kit_extended::rune_kit::KitEnv::new(false),
        ),
        WIDE,
        false,
    )]);
    for (name, kit, size, touch) in kits {
        let mut rt = open("ada", kit, size, touch);
        talk(&mut rt);
        save(&mut rt, size, "canvas-remarks", name);
        if touch {
            for thread in rt.state.sketch.remarks().threads() {
                if rt.find(&mark(thread.id())).is_some() {
                    let [_, _, w, h] = rect(&rt, &mark(thread.id()));
                    assert!(w >= 44.0 && h >= 44.0, "{w} {h}");
                }
            }
        }
    }
}
