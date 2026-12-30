//! The panel for the look of elements on a canvas (`canvas@v1`), without a window.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(feature = "canvas")]

#[path = "support/phone.rs"]
mod phone;

use phone::{names, nodes, press, rect, save, settle, tap, with_text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    BoardAct, Canvas, CanvasColor, Common, Course, Dashes, Edge, Element, Form, Head, Hue,
    LookChange, Order, Shared, Words, restyle,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col, row};
use rune_kit_extended::rune_kit::{Kit, root};
use rune_kit_extended::view::canvas::{LOOK_PANEL_WIDTH, LookPanel, LookPanelState};
use rune_kit_extended::view::messages::german;

struct App {
    kit: Kit,
    canvas: Canvas,
    chosen: Vec<Id>,
    look: LookPanelState,
    acts: bool,
    changes: Vec<LookChange>,
    previews: Vec<Option<LookChange>>,
    done: Vec<BoardAct>,
}

fn elements() -> Vec<Element> {
    let area = [0.0, 0.0, 80.0, 40.0];
    let mut diamond = Element::new(Id::new("diamond"), Form::Diamond, area);
    diamond.look.fill = Some(CanvasColor::Named(Hue::Blue));
    diamond.look.width = 4.0;
    diamond.label = Some(Words::new("Paid?"));
    diamond.groups.push(Id::new("g"));
    let points = [[0.0, 0.0], [90.0, 10.0]];
    let mut locked = Element::new(Id::new("locked"), Form::Ellipse, area);
    locked.locked = true;
    vec![
        Element::new(Id::new("box"), Form::Rectangle, area),
        diamond,
        Element::line(Id::new("arrow"), &points, [Head::None, Head::Arrow]),
        locked,
    ]
}

fn app(chosen: &[&str]) -> App {
    let mut canvas = Canvas::new();
    canvas.add_all(elements()).unwrap();
    App {
        kit: Kit::neutral(false),
        canvas,
        chosen: chosen.iter().map(|id| Id::new(*id)).collect(),
        look: LookPanelState::new("look"),
        acts: true,
        changes: Vec::new(),
        previews: Vec::new(),
        done: Vec::new(),
    }
}

fn shared(app: &App) -> Shared {
    let chosen = app.chosen.iter().filter_map(|id| app.canvas.get(id));
    Shared::of(&chosen.collect::<Vec<_>>())
}

fn panel(app: &App) -> LookPanel<'_, App> {
    let panel = LookPanel::new(&app.look, shared(app), |app: &mut App| &mut app.look)
        .on_change(|app, change, _| {
            restyle(&mut app.canvas, &app.chosen, change);
            app.changes.push(change);
        })
        .on_preview(|app, change, _| app.previews.push(change));
    if app.acts {
        panel.on_act(|app, act, _| app.done.push(act))
    } else {
        panel
    }
}

/// The panel beside the drawing, or as a sheet above it if that is open.
fn view(app: &App, cx: &mut Cx<App>) -> El {
    let kit = app.kit.clone().with_touch_controls(cx.touch_controls());
    let mut layer = Vec::new();
    let side = if app.look.sheet_is_open() {
        panel(app).build_sheet("tool", &kit, cx, &mut layer);
        col()
    } else {
        let panel = panel(app).build(&kit);
        col()
            .w(LOOK_PANEL_WIDTH)
            .h_full()
            .fill(kit.c.bg_base)
            .child(panel)
    };
    let page = row().w_full().h_full().fill(kit.c.page).child(side);
    root(page, layer)
}

fn runtime(app: App, size: (f32, f32), touch: bool) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
    rt.set_touch_controls(touch);
    with_text(&mut rt);
    settle(&mut rt);
    rt
}

/// High enough to show the whole panel without scrolling.
const SIDE: (f32, f32) = (LOOK_PANEL_WIDTH, 1300.0);
const PHONE: (f32, f32) = (360.0, 780.0);

fn window(chosen: &[&str]) -> Runtime<App> {
    runtime(app(chosen), SIDE, false)
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

fn last(rt: &Runtime<App>) -> Option<LookChange> {
    rt.state.changes.last().copied()
}

#[test]
fn cnv187_a_press_reports_one_change_of_all_that_is_chosen() {
    let mut rt = window(&["box", "diamond"]);
    let red = CanvasColor::Named(Hue::Red);
    click(&mut rt, "look/ink/2");
    assert_eq!(last(&rt), Some(LookChange::Ink(red)));
    assert_eq!(shared(&rt.state).ink, Some(Common::One(red)));
    click(&mut rt, "look/fill/0");
    assert_eq!(last(&rt), Some(LookChange::Fill(None)));
    click(&mut rt, "look/width/3");
    assert_eq!(last(&rt), Some(LookChange::Width(8.0)));
    click(&mut rt, "look/dashes/1");
    assert_eq!(last(&rt), Some(LookChange::Dashes(Dashes::Dashed)));
    click(&mut rt, "look/size/2");
    assert_eq!(last(&rt), Some(LookChange::Size(28.0)));
    assert_eq!(rt.state.changes.len(), 5);
}

#[test]
fn cnv188_the_panel_shows_only_what_the_chosen_elements_have() {
    let has = |chosen: &[&str], key: &str| window(chosen).presented(key).is_some();
    for (key, on_box, on_diamond, on_arrow) in [
        ("look/fill", true, true, false),
        ("look/hatch", false, true, false),
        ("look/corners", true, true, false),
        ("look/size", false, true, false),
        ("look/course", false, false, true),
        ("look/end", false, false, true),
        ("look/act/ungroup", false, true, false),
        ("look/act/left", false, false, false),
        ("look/act/delete", true, true, true),
        ("look/act/unlock", false, false, false),
    ] {
        let shown = [["box"], ["diamond"], ["arrow"]].map(|chosen| has(&chosen, key));
        assert_eq!(shown, [on_box, on_diamond, on_arrow], "{key}");
    }
    let locked = window(&["locked"]);
    assert!(locked.presented("look/ink").is_none());
    assert!(locked.presented("look/act/unlock").is_some());
    assert!(locked.presented("look/act/delete").is_none());
    let mut quiet = app(&["box"]);
    quiet.acts = false;
    let quiet = runtime(quiet, SIDE, false);
    assert!(quiet.presented("look/order").is_none());
}

#[test]
fn cnv189_mixed_values_show_no_choice_and_say_so() {
    let rt = window(&["box", "diamond"]);
    let groups = names(&rt, "radio-group");
    assert!(
        groups.iter().any(|name| name == "Width, Mixed"),
        "{groups:?}"
    );
    let mut rt = window(&["box"]);
    rt.state
        .canvas
        .change(&[Id::new("box")], |e| e.look.width = 2.55);
    settle(&mut rt);
    let groups = names(&rt, "radio-group");
    assert!(
        groups
            .iter()
            .any(|name| name == "Width, 2.5" || name == "Width, 2.6"),
        "{groups:?}"
    );
}

#[test]
fn cnv190_an_own_color_is_used_with_enter_and_refused_if_it_is_none() {
    let mut rt = window(&["box"]);
    click(&mut rt, "look/ink-own");
    assert_eq!(rt.presented_focus_key(), Some("input"));
    typed(&mut rt, "nope");
    press(&mut rt, Key::Enter);
    assert!(rt.state.changes.is_empty());
    let alerts = names(&rt, "alert");
    assert!(!alerts.is_empty() || !nodes(&rt, "alert").is_empty());
    for _ in 0..4 {
        press(&mut rt, Key::Backspace);
    }
    typed(&mut rt, "#1a2b3c");
    press(&mut rt, Key::Enter);
    let color = CanvasColor::Rgb([0x1a, 0x2b, 0x3c]);
    assert_eq!(rt.state.changes, [LookChange::Ink(color)]);
    assert_eq!(rt.presented_focus_key(), Some("look/ink-own"));
    assert!(rt.find("look/ink-own/input").is_none());
    let buttons = names(&rt, "button");
    assert!(
        buttons.iter().any(|name| name == "Own color #1a2b3c"),
        "{buttons:?}"
    );
}

#[test]
fn cnv190_a_field_that_is_left_colors_nothing() {
    let mut rt = window(&["box"]);
    click(&mut rt, "look/fill-own");
    typed(&mut rt, "#112233");
    press(&mut rt, Key::Escape);
    assert_eq!(rt.presented_focus_key(), Some("look/fill-own"));
    click(&mut rt, "look/fill-own");
    typed(&mut rt, "#112233");
    // Another element is chosen while the field has the focus.
    rt.state.chosen = vec![Id::new("diamond")];
    rt.state.look.fold();
    settle(&mut rt);
    assert!(rt.state.changes.is_empty());
    click(&mut rt, "look/fill-own");
    typed(&mut rt, "#123");
    click(&mut rt, "look/fill-own/use");
    let color = CanvasColor::Rgb([0x11, 0x22, 0x33]);
    assert_eq!(rt.state.changes, [LookChange::Fill(Some(color))]);
}

#[test]
fn cnv191_a_drag_of_the_opacity_is_one_change() {
    let mut rt = window(&["box"]);
    let [x, y, w, h] = rect(&rt, "look/opacity");
    let middle = y + h / 2.0;
    use rune_kit_extended::rune::TouchPhase::{Ended, Moved, Started};
    rt.touch(1, Started, x + w - 9.0, middle, 1.0);
    for step in 1..=4 {
        let to = x + w - 9.0 - step as f32 * w / 8.0;
        rt.touch(1, Moved, to, middle, 1.0 + f64::from(step) * 0.1);
        rt.frame(1.0 / 60.0);
    }
    assert!(rt.state.changes.is_empty());
    assert!(rt.state.previews.len() > 1, "{:?}", rt.state.previews);
    rt.touch(1, Ended, x + w / 2.0, middle, 2.0);
    settle(&mut rt);
    assert_eq!(rt.state.changes.len(), 1, "{:?}", rt.state.changes);
    let opacity = shared(&rt.state).opacity.and_then(Common::one).unwrap();
    assert!((opacity - 0.5).abs() < 0.11, "{opacity}");
}

#[test]
fn cnv192_the_ends_of_a_line_fold_out() {
    let mut rt = window(&["arrow"]);
    assert!(rt.find("look/start/heads").is_none());
    click(&mut rt, "look/start");
    assert_eq!(
        nodes(&rt, "radio-button")
            .iter()
            .filter(|n| n["name"] == "One or many")
            .count(),
        1
    );
    click(&mut rt, "look/start/heads/5");
    assert_eq!(last(&rt), Some(LookChange::Start(Head::Dot)));
    click(&mut rt, "look/end");
    assert!(rt.find("look/start/heads").is_none());
    click(&mut rt, "look/end/heads/2");
    assert_eq!(last(&rt), Some(LookChange::End(Head::Triangle)));
    click(&mut rt, "look/course/2");
    assert_eq!(last(&rt), Some(LookChange::Course(Course::Elbow)));
}

#[test]
fn cnv193_the_keyboard_reaches_and_changes_everything() {
    let mut rt = window(&["box", "diamond", "arrow"]);
    let mut stops = Vec::new();
    for _ in 0..60 {
        press(&mut rt, Key::Tab);
        let at = rt.presented_focus_key().unwrap_or_default().to_owned();
        if stops.contains(&at) {
            break;
        }
        stops.push(at);
    }
    let reached = |part: &str| stops.iter().any(|at| at.starts_with(part));
    for part in [
        "look/ink/",
        "look/ink-own",
        "look/fill",
        "look/fill-own",
        "look/hatch",
        "look/width",
        "look/dashes",
        "look/hand",
        "look/corners",
        "look/course",
        "look/start",
        "look/end",
        "look/font",
        "look/size",
        "look/align",
        "look/opacity",
        "look/act/to-back",
        "look/act/left",
        "look/act/delete",
    ] {
        assert!(reached(part), "{part}: {stops:?}");
    }
    let mut rt = window(&["box"]);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    let gray = CanvasColor::Named(Hue::Gray);
    assert_eq!(last(&rt), Some(LookChange::Ink(gray)));
    press(&mut rt, Key::Left);
    assert_eq!(last(&rt), Some(LookChange::Ink(CanvasColor::default())));
}

#[test]
fn cnv194_the_buttons_report_what_to_do() {
    let mut rt = window(&["box", "diamond", "arrow"]);
    for (key, act) in [
        ("to-front", BoardAct::Order(Order::Front)),
        ("center", BoardAct::Align(Edge::Center)),
        ("down", BoardAct::Distribute { down: true }),
        ("flip-across", BoardAct::Flip { down: false }),
        ("group", BoardAct::Group),
        ("duplicate", BoardAct::Duplicate),
        ("delete", BoardAct::Delete),
    ] {
        rt.state.done.clear();
        click(&mut rt, &format!("look/act/{key}"));
        assert_eq!(rt.state.done, [act], "{key}");
    }
    assert!(rt.state.changes.is_empty());
}

#[test]
fn cnv195_on_a_phone_the_panel_is_a_sheet_with_targets_for_fingers() {
    let mut own = app(&["box", "diamond", "arrow"]);
    own.look.open_sheet();
    let mut rt = runtime(own, PHONE, true);
    let mut seen = 0;
    for key in [
        "look/ink/0",
        "look/ink/8",
        "look/ink-own",
        "look/fill/0",
        "look/hatch/0",
        "look/width/3",
        "look/start",
        "look/act/delete",
        "look/act/left",
    ] {
        let [x, _, w, h] = rect(&rt, key);
        assert!(w >= 44.0 && h >= 44.0, "{key}: {w} x {h}");
        assert!(x >= 0.0 && x + w <= PHONE.0, "{key}");
        seen += 1;
    }
    assert_eq!(seen, 9);
    let at = rect(&rt, "look/ink/2");
    tap(&mut rt, at, 1.0);
    let red = CanvasColor::Named(Hue::Red);
    assert_eq!(last(&rt), Some(LookChange::Ink(red)));
    press(&mut rt, Key::Escape);
    assert!(!rt.state.look.sheet_is_open());
}

/// A tablet: the side panel with targets for fingers. What has no room beside its name goes below it.
#[test]
fn cnv195_names_and_choices_do_not_cover_each_other_on_touch() {
    let mut own = app(&["diamond", "arrow"]);
    own.kit = german(own.kit);
    let mut rt = runtime(own, (LOOK_PANEL_WIDTH, 2200.0), true);
    save(&mut rt, (LOOK_PANEL_WIDTH, 2200.0), "canvas-look", "tablet");
    for part in ["hatch", "width", "dashes", "size", "align", "end"] {
        let [x, y, w, h] = rect(&rt, &format!("look/{part}"));
        let [left, top, name_w, name_h] = rect(&rt, &format!("look/{part}/name"));
        let beside = left + name_w <= x;
        let above = top + name_h <= y;
        assert!(beside || above, "{part}");
        assert!(x + w <= LOOK_PANEL_WIDTH && h > 0.0, "{part}");
    }
}

#[test]
fn pictures_of_the_panel() {
    for dark in [false, true] {
        let look = if dark { "dark" } else { "light" };
        let kit = || Kit::neutral(dark);
        for (name, chosen) in [
            ("box", &["box"][..]),
            ("diamond", &["diamond"]),
            ("arrow", &["arrow"]),
            ("all", &["box", "diamond", "arrow", "locked"]),
        ] {
            let mut own = app(chosen);
            own.kit = kit();
            let mut rt = runtime(own, (240.0, 1080.0), false);
            if name == "arrow" {
                click(&mut rt, "look/end");
            }
            if name == "box" {
                click(&mut rt, "look/ink-own");
                typed(&mut rt, "blue");
                press(&mut rt, Key::Enter);
            }
            save(
                &mut rt,
                (240.0, 1080.0),
                "canvas-look",
                &format!("{name}-{look}"),
            );
        }
        let mut own = app(&["diamond", "arrow"]);
        own.kit = german(kit());
        own.look.open_sheet();
        let mut rt = runtime(own, PHONE, true);
        save(&mut rt, PHONE, "canvas-look", &format!("phone-{look}"));
        let mut own = app(&["diamond", "arrow"]);
        own.kit = german(kit());
        let mut rt = runtime(own, (240.0, 1080.0), false);
        save(
            &mut rt,
            (240.0, 1080.0),
            "canvas-look",
            &format!("german-{look}"),
        );
    }
}
