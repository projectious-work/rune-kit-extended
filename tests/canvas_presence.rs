//! Several people on one canvas (`canvas`), without a window. The tests also write pictures to
//! `target/gallery/canvas-presence/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "canvas")]

use rune_kit_extended::model::base::{Id, People, Person, Sent};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasChange, CanvasColor, CanvasSpot, Element, Form, Hatch, Hue, Look, RemarkAct,
    RemarkNote, RemarkSpot, Remarks, Words, read_message, read_snapshot, read_spot, write_message,
    write_snapshot, write_spot,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{
    CanvasCommand, CanvasEvent, CanvasState, CanvasTool, CanvasView,
};
use rune_kit_extended::view::messages::german;

#[path = "support/window.rs"]
mod window;
use window::{click, focused, has, names, nodes, press, press_with, rect, save, settle, type_text};

const WIDE: (f32, f32) = (1200.0, 800.0);
const PHONE: (f32, f32) = (360.0, 760.0);

struct App {
    kit: Kit,
    /// The window of Ann, which these tests look at.
    ann: CanvasState,
    /// The window of Ben, without a picture.
    ben: CanvasState,
    size: (f32, f32),
    moved: usize,
    spots: Vec<CanvasSpot>,
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn hear(app: &mut App, event: CanvasEvent) {
    if event == CanvasEvent::Moved {
        app.moved += 1;
        app.spots.extend(app.ann.moved());
    }
}

/// What the server does: one order for everyone, and texts on the way.
fn exchange(app: &mut App) {
    loop {
        let sent = [app.ann.outgoing(), app.ben.outgoing()];
        if sent.iter().all(Option::is_none) {
            return;
        }
        for message in sent.into_iter().flatten() {
            let text = write_message(&message);
            let message: Sent<CanvasChange> = read_message(&text).unwrap();
            app.ann.receive(message.clone());
            app.ben.receive(message);
        }
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let canvas = CanvasView::new("c", "Plan", |a: &App| &a.ann, |a: &mut App| &mut a.ann)
        .on_event(|a: &mut App, event, _| hear(a, event));
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(canvas.build(app, &app.kit))
}

fn shape(name: &str, area: [f32; 4], color: Hue) -> Element {
    let mut element = Element::new(id(name), Form::Rectangle, area);
    element.look = Look {
        ink: CanvasColor::Named(color),
        fill: Some(CanvasColor::Named(color)),
        hatch: Hatch::Solid,
        ..Look::default()
    };
    element.label = Some(Words::new(name));
    element
}

fn plan() -> Canvas {
    let mut canvas = Canvas::new();
    canvas
        .add_all([
            shape("Goals", [0.0, 0.0, 180.0, 100.0], Hue::Blue),
            shape("Steps", [260.0, 40.0, 180.0, 100.0], Hue::Green),
            shape("Risks", [120.0, 200.0, 180.0, 100.0], Hue::Yellow),
        ])
        .unwrap();
    canvas
}

fn people(me: &str) -> People {
    let all = vec![
        Person::new(id("ann"), "Ann Baker").tinted(0),
        Person::new(id("ben"), "Ben Ode").tinted(1),
        Person::new(id("eva"), "Eva Lind").tinted(4),
    ];
    People::new(id(me), all).unwrap()
}

fn run(kit: Kit, size: (f32, f32), reduced: bool) -> Runtime<App> {
    let dark = kit.dark;
    let mut ann = CanvasState::new(plan());
    ann.share(id("window-1"));
    ann.set_people(people("ann"));
    let text = write_snapshot(&ann.snapshot().unwrap());
    let mut ben = CanvasState::new(Canvas::new());
    ben.join(id("window-2"), read_snapshot(&text).unwrap());
    ben.set_people(people("ben"));
    let app = App {
        kit,
        ann,
        ben,
        size,
        moved: 0,
        spots: Vec::new(),
    };
    let env = Env::new(dark, 2.0);
    let mut rt = Runtime::new(app, view, size, env);
    rt.set_system_reduced_motion(reduced);
    settle(&mut rt);
    rt
}

fn window() -> Runtime<App> {
    run(Kit::neutral(false), WIDE, true)
}

fn at(pointer: [f32; 2], chosen: &[&str], writing: bool) -> CanvasSpot {
    CanvasSpot {
        pointer: Some(pointer),
        chosen: chosen.iter().map(|name| id(name)).collect(),
        writing,
        shown: [0.0, 0.0, 600.0, 400.0],
        calls: 0,
    }
}

fn stand(rt: &mut Runtime<App>, person: &str, spot: CanvasSpot, now: f64) {
    let spot = read_spot(&write_spot(&spot)).unwrap();
    let person = id(person);
    rt.update(|app, _| drop(app.ann.set_spot(&person, Some(spot), now)));
    settle(rt);
}

/// Both of them on the plan.
fn together(rt: &mut Runtime<App>) {
    stand(rt, "ben", at([200.0, 60.0], &["Goals"], true), 0.0);
    stand(
        rt,
        "eva",
        at([420.0, 170.0], &["Steps", "Risks"], false),
        0.0,
    );
}

fn there(rt: &Runtime<App>, key: &str) -> bool {
    rt.find(key).is_some()
}

fn middle([x, y, w, h]: [f32; 4]) -> (f32, f32) {
    (x + w / 2.0, y + h / 2.0)
}

/// Where a point of the drawing is in the window. The spot of the user says what they see.
fn place(rt: &Runtime<App>, at: [f32; 2]) -> (f32, f32) {
    let [x, y, w, _] = rt.state.ann.spot().shown;
    let stage = rect(rt, "c/stage");
    let scale = stage[2] / w;
    (
        stage[0] + (at[0] - x) * scale,
        stage[1] + (at[1] - y) * scale,
    )
}

#[test]
fn cnv305_undo_takes_back_only_the_steps_of_the_user() {
    let mut rt = window();
    let app = &mut rt.state;
    app.ann.edit(|c| {
        c.change(&[id("Goals")], |e| e.area[0] = 40.0);
    });
    exchange(app);
    app.ben.edit(|c| {
        c.change(&[id("Goals")], |e| e.look.opacity = 0.5);
        c.change(&[id("Risks")], |e| e.area[1] = 300.0);
    });
    exchange(app);
    assert_eq!(app.ann.canvas(), app.ben.canvas());
    assert!(app.ann.undo());
    assert!(!app.ann.can_undo(), "the step of Ben is not Ann's");
    exchange(app);
    for state in [&app.ann, &app.ben] {
        let goals = state.canvas().get(&id("Goals")).unwrap();
        assert_eq!((goals.area[0], goals.look.opacity), (0.0, 0.5));
        assert_eq!(state.canvas().get(&id("Risks")).unwrap().area[1], 300.0);
    }
    assert!(app.ann.redo());
    exchange(app);
    assert_eq!(app.ben.canvas().get(&id("Goals")).unwrap().area[0], 40.0);
}

#[test]
fn cnv304_a_drag_goes_on_while_changes_of_others_arrive() {
    let mut rt = window();
    let from = place(&rt, [90.0, 85.0]);
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.pointer_move(from.0 + 40.0, from.1);
    settle(&mut rt);
    rt.update(|app, _| {
        app.ben.edit(|c| {
            c.change(&[id("Goals")], |e| {
                e.look.ink = CanvasColor::Named(Hue::Red)
            });
            c.change(&[id("Steps")], |e| e.area[1] = 400.0);
        });
        exchange(app);
    });
    settle(&mut rt);
    rt.pointer_move(from.0 + 80.0, from.1);
    settle(&mut rt);
    rt.pointer_up(from.0 + 80.0, from.1);
    settle(&mut rt);
    rt.update(|app, _| exchange(app));
    let app = &rt.state;
    assert_eq!(app.ann.canvas(), app.ben.canvas());
    let goals = app.ben.canvas().get(&id("Goals")).unwrap();
    assert!(goals.area[0] > 30.0, "{:?}", goals.area);
    assert_eq!(goals.look.ink, CanvasColor::Named(Hue::Red));
    assert_eq!(app.ann.canvas().get(&id("Steps")).unwrap().area[1], 400.0);
}

#[test]
fn cnv304_a_text_is_written_on_while_changes_of_others_arrive() {
    let mut rt = window();
    rt.update(|app, _| {
        app.ann.choose([id("Risks")]);
    });
    settle(&mut rt);
    window::tab_to(&mut rt, "c/stage");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "Late");
    rt.update(|app, _| {
        app.ben.edit(|c| {
            c.change(&[id("Risks")], |e| e.area[0] = 500.0);
        });
        exchange(app);
    });
    settle(&mut rt);
    type_text(&mut rt, "r");
    press(&mut rt, Key::Escape);
    rt.update(|app, _| exchange(app));
    let app = &rt.state;
    assert_eq!(app.ann.canvas(), app.ben.canvas());
    let risks = app.ben.canvas().get(&id("Risks")).unwrap();
    let label = &risks.label.as_ref().unwrap().text;
    assert!(label.contains("Later"), "{label:?}");
    assert_eq!(risks.area[0], 500.0);
}

#[test]
fn cnv305_the_user_is_told_when_a_change_was_not_kept() {
    for (name, kit, size) in [
        ("wide", Kit::neutral(false), WIDE),
        (
            "narrow",
            german(Kit::neutral(true)).with_touch_controls(true),
            PHONE,
        ),
    ] {
        let mut rt = run(kit, size, true);
        rt.update(|app, _| {
            app.ann.edit(|canvas| {
                let mut goals = canvas.get(&id("Goals")).unwrap().clone();
                goals.area[0] = 40.0;
                canvas.replace(goals).unwrap();
            });
            app.ben.edit(|canvas| {
                canvas.remove(&[id("Goals")]);
            });
            // The change of Ben comes first in the order of everyone.
            for message in [app.ben.outgoing(), app.ann.outgoing()] {
                let message = message.unwrap();
                app.ann.receive(message.clone());
                app.ben.receive(message);
            }
            assert_eq!(app.ann.canvas(), app.ben.canvas());
        });
        settle(&mut rt);
        assert!(there(&rt, "c/close-missed"));
        save(&mut rt, size, "canvas-presence", &format!("missed-{name}"));
        click(&mut rt, "c/close-missed");
        assert!(!there(&rt, "c/close-missed"));
    }
}

#[test]
fn cnv306_the_others_have_a_pointer_a_frame_and_a_name() {
    let mut rt = window();
    assert!(there(&rt, "c/people"));
    together(&mut rt);
    let pointer = rect(&rt, "c/pointer/ben");
    let (x, y) = place(&rt, [200.0, 60.0]);
    assert!((pointer[0] - x).abs() < 12.0 && (pointer[1] - y).abs() < 12.0);
    let all = nodes(&mut rt);
    let said = |name: &str| {
        let key = format!("c/element/{name}");
        let found = all.iter().find(|n| n["key"] == key.as_str());
        found.unwrap()["description"].to_string()
    };
    assert!(said("Goals").contains("Ben Ode is editing"));
    assert!(said("Steps").contains("Eva Lind is here"));
    // Someone who goes takes everything along.
    rt.update(|app, _| drop(app.ann.set_spot(&id("ben"), None, 1.0)));
    settle(&mut rt);
    assert!(!there(&rt, "c/pointer/ben") && there(&rt, "c/pointer/eva"));
}

#[test]
fn cnv304_a_comment_keeps_its_place_when_someone_deletes_its_element() {
    let mut rt = window();
    let ann = &mut rt.state.ann;
    let mut remarks = Remarks::new();
    let by = id("ann");
    let steps = ann.canvas().get(&id("Steps")).unwrap();
    let spot = RemarkSpot::on(steps, [300.0, 60.0]);
    let thread = remarks.free_id(&by, None);
    let note = RemarkNote {
        id: thread.clone(),
        name: "Ann Baker".into(),
        when: None,
        text: "Who does it?".into(),
    };
    let begin = remarks.change(RemarkAct::Begin(thread, spot, note));
    remarks.apply(&begin, &by).unwrap();
    ann.set_remarks(remarks);
    let place = |state: &CanvasState| state.remarks().places(state.canvas());
    let first = place(&rt.state.ann);
    let app = &mut rt.state;
    app.ben.choose([id("Steps")]);
    assert!(app.ben.run(CanvasCommand::Remove));
    exchange(app);
    assert!(app.ann.canvas().get(&id("Steps")).is_none());
    assert_eq!(place(&app.ann), first);
}

#[test]
fn cnv306_a_broken_place_is_refused() {
    let mut rt = window();
    let mut spot = at([f32::NAN, 0.0], &[], false);
    let ann = &mut rt.state.ann;
    assert!(ann.set_spot(&id("ben"), Some(spot.clone()), 0.0).is_err());
    spot.pointer = None;
    assert!(ann.set_spot(&id("ben"), Some(spot.clone()), 0.0).unwrap());
    assert!(!ann.set_spot(&id("ann"), Some(spot.clone()), 0.0).unwrap());
    assert!(!ann.set_spot(&id("nobody"), Some(spot), 0.0).unwrap());
}

#[test]
fn cnv307_a_pointer_that_rests_goes_and_comes_back() {
    let mut rt = window();
    stand(&mut rt, "ben", at([200.0, 60.0], &["Goals"], false), 10.0);
    assert_eq!(rt.state.ann.rest(12.0), Some(18.0));
    // A new choice is no move of the pointer.
    stand(&mut rt, "ben", at([200.0, 60.0], &["Steps"], false), 17.0);
    rt.update(|app, _| assert_eq!(app.ann.rest(18.0), None));
    settle(&mut rt);
    assert!(!there(&rt, "c/pointer/ben"));
    assert!(there(&rt, "c/others"), "the frame stays");
    stand(&mut rt, "ben", at([210.0, 60.0], &["Steps"], false), 20.0);
    assert!(there(&rt, "c/pointer/ben"));
}

#[test]
fn cnv307_a_pointer_glides_but_not_with_less_motion() {
    for reduced in [false, true] {
        let mut rt = run(Kit::neutral(false), WIDE, reduced);
        stand(&mut rt, "ben", at([20.0, 60.0], &[], false), 0.0);
        let first = rect(&rt, "c/pointer/ben")[0];
        let spot = at([420.0, 60.0], &[], false);
        rt.update(|app, _| drop(app.ann.set_spot(&id("ben"), Some(spot), 1.0)));
        rt.invalidate();
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let soon = rt.instances.clone();
        settle(&mut rt);
        assert!(rect(&rt, "c/pointer/ben")[0] > first + 100.0);
        let same = soon.len() == rt.instances.len()
            && format!("{soon:?}") == format!("{:?}", rt.instances);
        assert_eq!(same, reduced, "reduced: {reduced}");
    }
}

#[test]
fn cnv307_the_others_can_be_hidden_with_the_key_the_menu_and_the_list() {
    let mut rt = window();
    together(&mut rt);
    window::tab_to(&mut rt, "c/stage");
    press(&mut rt, Key::Text("u".into()));
    assert!(rt.state.ann.others_are_hidden());
    assert!(!there(&rt, "c/pointer/ben") && !there(&rt, "c/others"));
    press(&mut rt, Key::Text("u".into()));
    assert!(there(&rt, "c/pointer/ben"));
    click(&mut rt, "c/people");
    click(&mut rt, "c/people/show");
    assert!(rt.state.ann.others_are_hidden());
    // The others still see where the user is.
    rt.state.ann.choose([id("Risks")]);
    assert_eq!(rt.state.ann.moved().unwrap().chosen, [id("Risks")]);
}

#[test]
fn cnv308_a_person_is_followed_until_the_user_moves_the_drawing() {
    let mut rt = window();
    together(&mut rt);
    click(&mut rt, "c/people");
    click(&mut rt, "c/people/person/ben");
    assert_eq!(rt.state.ann.following(), Some(&id("ben")));
    assert!(has(&mut rt, "Following Ben Ode"));
    let near = |rt: &Runtime<App>, at: [f32; 2]| {
        let stage = rect(rt, "c/stage");
        let found = place(rt, at);
        let wanted = middle(stage);
        assert!((found.0 - wanted.0).abs() < 2.0, "{found:?} {wanted:?}");
    };
    let mut spot = at([200.0, 60.0], &[], false);
    spot.shown = [1000.0, 1000.0, 600.0, 400.0];
    stand(&mut rt, "ben", spot.clone(), 1.0);
    assert_eq!(
        rt.state.ann.spot().shown,
        spot.shown,
        "who follows shows the same"
    );
    click(&mut rt, "c/stop-following");
    assert_eq!(rt.state.ann.following(), None);
    near(&rt, [1300.0, 1200.0]);
    // What Ben does then moves nothing here.
    let before = rt.state.ann.spot().shown;
    spot.shown = [0.0, 0.0, 600.0, 400.0];
    stand(&mut rt, "ben", spot.clone(), 2.0);
    assert_eq!(rt.state.ann.spot().shown, before);
    // Escape and a move of the drawing end it as well.
    for way in 0..2 {
        assert!(rt.state.ann.follow(Some(&id("ben"))));
        rt.invalidate();
        settle(&mut rt);
        window::tab_to(&mut rt, "c/stage");
        if way == 0 {
            press(&mut rt, Key::Escape);
        } else {
            let mods = Mods {
                cmd: true,
                ..Mods::default()
            };
            press_with(&mut rt, Key::Command('+'), mods);
        }
        assert_eq!(rt.state.ann.following(), None, "way {way}");
    }
}

#[test]
fn cnv309_everyone_comes_when_someone_calls() {
    let mut rt = window();
    let mut spot = at([0.0, 0.0], &[], false);
    // An old call moves nobody who comes later.
    spot.calls = 3;
    stand(&mut rt, "ben", spot.clone(), 0.0);
    assert_eq!(rt.state.ann.following(), None);
    spot.calls = 4;
    spot.shown = [1000.0, 1000.0, 600.0, 400.0];
    stand(&mut rt, "ben", spot.clone(), 1.0);
    assert_eq!(rt.state.ann.following(), Some(&id("ben")));
    assert!(has(&mut rt, "Ben Ode brings you to their view"));
    // The other way round.
    let ann = &mut rt.state.ann;
    let before = ann.spot().calls;
    assert!(ann.run(CanvasCommand::Gather));
    assert_eq!(ann.following(), None);
    assert_eq!(ann.moved().unwrap().calls, before + 1);
    // Nobody is torn from what they draw.
    ann.set_people(People::default());
    assert!(!ann.can(CanvasCommand::Gather) && !ann.gather());
}

#[test]
fn cnv306_the_host_hears_that_the_user_moves_only_with_others_there() {
    let mut rt = window();
    let to = place(&rt, [300.0, 180.0]);
    rt.pointer_move(to.0, to.1);
    settle(&mut rt);
    let spot = rt.state.spots.last().unwrap().clone();
    let [x, y] = spot.pointer.unwrap();
    assert!((x - 300.0).abs() < 1.0 && (y - 180.0).abs() < 1.0);
    // Outside of the drawing there is no pointer.
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    assert_eq!(rt.state.spots.last().unwrap().pointer, None);
    rt.update(|app, _| app.ann.set_people(People::default()));
    settle(&mut rt);
    let before = rt.state.moved;
    rt.pointer_move(to.0, to.1);
    settle(&mut rt);
    assert_eq!(rt.state.moved, before);
    assert!(!there(&rt, "c/people"));
}

#[test]
fn cnv309_the_texts_are_german_and_the_keys_find_everything() {
    let mut rt = run(german(Kit::neutral(false)), WIDE, true);
    together(&mut rt);
    assert!(rt.state.ann.follow(Some(&id("ben"))));
    rt.invalidate();
    settle(&mut rt);
    assert!(
        has(&mut rt, "Du folgst Ben Ode"),
        "{:?}",
        names(&mut rt, "status")
    );
    window::tab_to(&mut rt, "c/stop-following");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.ann.following(), None);
    assert_eq!(focused(&rt), "c/stage");
    window::tab_to(&mut rt, "c/people");
}

#[test]
fn cnv309_fingers_have_room_on_a_phone() {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = run(kit, PHONE, true);
    together(&mut rt);
    rt.state.ann.follow(Some(&id("ben")));
    rt.invalidate();
    settle(&mut rt);
    for key in ["c/people", "c/stop-following"] {
        let [x, _, w, h] = rect(&rt, key);
        assert!(w >= 44.0 && h >= 44.0, "{key}: {w} by {h}");
        assert!(x >= 0.0 && x + w <= PHONE.0, "{key} is outside");
    }
}

fn looks() -> Vec<(&'static str, Kit)> {
    #[allow(unused_mut)]
    let mut all = vec![("light", Kit::neutral(false)), ("dark", Kit::neutral(true))];
    #[cfg(feature = "theme-projectious")]
    {
        use rune_kit_extended::rune_kit::KitEnv;
        use rune_kit_extended::view::theme_projectious::{AppearanceChoice, kit};
        all.push((
            "projectious",
            kit(AppearanceChoice::Light, &KitEnv::new(false)),
        ));
        all.push((
            "projectious-dark",
            kit(AppearanceChoice::NavyDark, &KitEnv::new(true)),
        ));
    }
    all
}

#[test]
fn pictures() {
    let folder = "canvas-presence";
    for (name, kit) in looks() {
        for (size, wide) in [(WIDE, "wide"), (PHONE, "narrow")] {
            let mut rt = run(kit.clone().with_touch_controls(size == PHONE), size, true);
            together(&mut rt);
            save(&mut rt, size, folder, &format!("{name}-{wide}"));
            if name.starts_with("projectious") {
                continue;
            }
            click(&mut rt, "c/people");
            save(&mut rt, size, folder, &format!("{name}-{wide}-list"));
            click(&mut rt, "c/people/person/ben");
            save(&mut rt, size, folder, &format!("{name}-{wide}-following"));
        }
    }
    let _ = CanvasTool::Select;
}
