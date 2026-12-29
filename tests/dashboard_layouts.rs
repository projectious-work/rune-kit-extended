//! Dashboard layouts (`dashboard-layouts@v2`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "workbench")]

use std::path::Path;

use rune_kit_extended::rune::TouchPhase;
use rune_kit_extended::rune::a11y::Action;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};

use rune_kit_extended::model::base::{Id, LinkChange, LinkContext};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, Tx, col, row, text};
use rune_kit_extended::rune_kit::{Button, Kit, PaneState};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardEvent, DashboardLayout, DashboardNode, DashboardState, PanelAxis,
    application_shell, list_and_detail,
};
use serde_json::Value;

const SIZE: (u32, u32) = (900, 600);
const PANELS: [(&str, &str); 3] = [("grid", "Orders"), ("chart", "Revenue"), ("plan", "Plan")];

struct App {
    kit: Kit,
    dashboard: DashboardState,
    link: LinkContext,
    heard: Vec<String>,
    log: Vec<DashboardLayout>,
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn start() -> DashboardLayout {
    DashboardLayout::main_and_side(id("grid"), [id("chart"), id("plan")])
}

fn app() -> App {
    let panels = PANELS.map(|(name, _)| id(name));
    App {
        kit: Kit::neutral(false),
        dashboard: DashboardState::new("dash", panels, start()).unwrap(),
        link: LinkContext::default(),
        heard: Vec::new(),
        log: Vec::new(),
    }
}

/// The host: a panel shows the shared selection and can change it.
fn view(app: &App, _: &mut Cx<App>) -> El {
    let selected: Vec<&str> = app.link.selection().iter().map(Id::as_str).collect();
    let selected = selected.join(" ");
    let mut dashboard = Dashboard::new(
        "Sales",
        |a: &App| &a.dashboard,
        |a: &mut App| &mut a.dashboard,
        |panel, kit| {
            let panel = panel.clone();
            let key = format!("select-{panel}");
            let shown = format!("Selected: {selected}");
            let button = Button::new("Select row")
                .on_press(move |a: &mut App, _: &mut Tx| {
                    let change = a.link.select(panel.clone(), [id("row-1")]);
                    if let Some(event) = change {
                        let LinkChange::Selection(rows) = &event.change else {
                            return;
                        };
                        a.heard.push(format!("{} {}", event.source, rows.len()));
                    }
                })
                .build(kit)
                .key(key);
            col()
                .padding(12.0)
                .gap(8.0)
                .items_start()
                .child(text(shown).color(kit.c.text_base))
                .child(button)
        },
    )
    .on_event(|a: &mut App, event, _| {
        if let DashboardEvent::LayoutChanged(layout) = event {
            a.log.push(layout);
        }
    });
    for (name, title) in PANELS {
        dashboard = dashboard.title(id(name), title);
    }
    col()
        .size(SIZE.0 as f32, SIZE.1 as f32)
        .child(dashboard.build(app, &app.kit))
}

fn run(app: App) -> Runtime<App> {
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key, shift: bool) {
    let mods = Mods {
        shift,
        ..Mods::default()
    };
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn log(rt: &mut Runtime<App>) -> Vec<DashboardLayout> {
    std::mem::take(&mut rt.state.log)
}

fn order(layout: &DashboardLayout) -> Vec<&str> {
    layout.panels().into_iter().map(Id::as_str).collect()
}

fn root_ratio(layout: &DashboardLayout) -> f32 {
    match &layout.root {
        Some(DashboardNode::Split { ratio, .. }) => *ratio,
        other => panic!("no split: {other:?}"),
    }
}

fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

fn has(rt: &mut Runtime<App>, role: &str, name: &str) -> bool {
    let all = nodes(rt);
    all.iter().any(|n| n["role"] == role && n["name"] == name)
}

fn center(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    rt.find(key).unwrap_or_else(|| panic!("{key} is not shown"))
}

/// Presses at `from`, moves to `to` in steps and leaves the button down.
fn drag(rt: &mut Runtime<App>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
}

fn release(rt: &mut Runtime<App>, at: (f32, f32)) {
    rt.pointer_up(at.0, at.1);
    settle(rt);
}

const DIVIDER: &str = "dash/dock-split-root-handle";

#[test]
fn j1_a_panel_moves_by_keyboard_and_keeps_the_focus() {
    let mut rt = run(app());
    click(&mut rt, "dash/panel/chart/move");
    press(&mut rt, Key::Down, false);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1);
    assert_eq!(order(&events[0]), ["grid", "plan", "chart"]);
    // The focus stayed on the handle, so the next key moves the same panel back.
    press(&mut rt, Key::Up, false);
    assert_eq!(order(&log(&mut rt)[0]), ["grid", "chart", "plan"]);
    press(&mut rt, Key::Left, true);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1);
    // The chart takes the left part of the grid.
    assert_eq!(order(&events[0]), ["chart", "grid", "plan"]);
    press(&mut rt, Key::Enter, false);
    assert!(log(&mut rt).is_empty());
}

#[test]
fn j1_a_divider_moves_by_keyboard() {
    let mut rt = run(app());
    click(&mut rt, DIVIDER);
    log(&mut rt);
    let before = root_ratio(rt.state.dashboard.layout());
    press(&mut rt, Key::Left, false);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(root_ratio(&events[0]) < before);
}

#[test]
fn j2_a_drag_of_a_divider_reports_once_on_release() {
    let mut rt = run(app());
    let before = root_ratio(rt.state.dashboard.layout());
    let from = center(&rt, DIVIDER);
    let to = (from.0 - 150.0, from.1);
    drag(&mut rt, from, to);
    assert!(log(&mut rt).is_empty(), "no event while dragging");
    let shown = center(&rt, DIVIDER).0;
    assert!((shown - to.0).abs() < 8.0, "the preview follows: {shown}");
    release(&mut rt, to);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(root_ratio(&events[0]) < before - 0.1);
    assert_eq!(rt.state.dashboard.layout(), &events[0]);
    // Away and back again is no change.
    let from = center(&rt, DIVIDER);
    drag(&mut rt, from, (from.0 + 80.0, from.1));
    for step in (0..8).rev() {
        rt.pointer_move(from.0 + 10.0 * step as f32, from.1);
        rt.frame(1.0 / 60.0);
    }
    release(&mut rt, from);
    let events = log(&mut rt);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn j2_a_divider_released_outside_is_reported_too() {
    let mut rt = run(app());
    let from = center(&rt, DIVIDER);
    let to = (from.0 - 150.0, SIZE.1 as f32 + 50.0);
    drag(&mut rt, from, to);
    assert!(log(&mut rt).is_empty());
    release(&mut rt, to);
    assert_eq!(log(&mut rt).len(), 1);
}

#[test]
fn j2_a_divider_dragged_by_finger_is_reported_once_at_the_next_touch() {
    let mut rt = run(app());
    let (x, y) = center(&rt, DIVIDER);
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    rt.frame(1.0 / 60.0);
    for step in 1..=8 {
        let at = x - 18.0 * step as f32;
        rt.touch(1, TouchPhase::Moved, at, y, 0.02 * f64::from(step));
        rt.frame(1.0 / 60.0);
    }
    rt.touch(1, TouchPhase::Ended, x - 144.0, y, 0.3);
    settle(&mut rt);
    assert!(center(&rt, DIVIDER).0 < x - 100.0, "the divider stays");
    assert!(log(&mut rt).is_empty());
    rt.touch(2, TouchPhase::Started, 100.0, 300.0, 1.0);
    rt.touch(2, TouchPhase::Ended, 100.0, 300.0, 1.1);
    settle(&mut rt);
    assert_eq!(log(&mut rt).len(), 1);
}

#[test]
fn j2_assistive_technology_resizes_with_one_event() {
    // With the pointer elsewhere, and with the pointer resting on the dashboard.
    for over in [false, true] {
        let mut rt = run(app());
        if over {
            rt.pointer_move(100.0, 300.0);
            settle(&mut rt);
        }
        assert!(rt.accessibility_action(DIVIDER, Action::Decrement, None));
        settle(&mut rt);
        assert_eq!(log(&mut rt).len(), 1, "pointer over: {over}");
    }
}

#[test]
fn j2_a_panel_is_dragged_onto_another() {
    let mut rt = run(app());
    let from = center(&rt, "dash/panel/grid/header");
    let to = center(&rt, "dash/pane/plan");
    drag(&mut rt, from, to);
    assert!(log(&mut rt).is_empty());
    release(&mut rt, to);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(order(&events[0]), ["plan", "chart", "grid"]);
    // Onto itself is nothing.
    let from = center(&rt, "dash/panel/grid/header");
    let to = center(&rt, "dash/pane/grid");
    drag(&mut rt, from, to);
    release(&mut rt, to);
    assert!(log(&mut rt).is_empty());
}

/// The handle is a button and takes the press, so it has to start the drag itself.
#[test]
fn j2_a_panel_is_dragged_by_its_move_handle() {
    let mut rt = run(app());
    let from = center(&rt, "dash/panel/grid/move");
    let to = center(&rt, "dash/pane/plan");
    drag(&mut rt, from, to);
    assert!(log(&mut rt).is_empty());
    release(&mut rt, to);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(order(&events[0]), ["plan", "chart", "grid"]);
}

#[test]
fn j3_panels_are_closed_and_restored() {
    let mut rt = run(app());
    assert!(has(&mut rt, "region", "Revenue"));
    click(&mut rt, "dash/panel/chart/move");
    // Past the button that maximizes the panel.
    press(&mut rt, Key::Tab, false);
    press(&mut rt, Key::Tab, false);
    press(&mut rt, Key::Enter, false);
    let events = log(&mut rt);
    assert_eq!(events.len(), 1);
    assert_eq!(order(&events[0]), ["grid", "plan"]);
    assert!(!has(&mut rt, "region", "Revenue"));
    // The focus is on the restore button of the closed panel.
    press(&mut rt, Key::Text(" ".into()), false);
    assert_eq!(log(&mut rt), [start()]);
    for name in ["grid", "chart", "plan"] {
        click(&mut rt, &format!("dash/panel/{name}/close"));
    }
    assert_eq!(log(&mut rt).len(), 3);
    assert!(rt.find("dash/empty").is_some());
    assert!(has(&mut rt, "button", "Restore Orders"));
    click(&mut rt, "dash/restore/plan");
    assert_eq!(order(&log(&mut rt)[0]), ["plan"]);
}

#[test]
fn j4_a_kept_layout_is_applied_and_a_wrong_one_refused() {
    let mut rt = run(app());
    click(&mut rt, "dash/panel/chart/close");
    let kept = log(&mut rt).remove(0);
    click(&mut rt, "dash/restore/chart");
    log(&mut rt);
    rt.state.dashboard.set_layout(kept.clone()).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.dashboard.layout(), &kept);
    assert!(has(&mut rt, "button", "Restore Revenue"));
    assert!(log(&mut rt).is_empty(), "the host's own change is no event");
    let mut old = start();
    old.schema_version = 99;
    let unknown = DashboardLayout::rows([id("grid"), id("map")]);
    let twice = DashboardLayout::rows([id("grid"), id("grid")]);
    for (layout, code) in [
        (old, "unsupported_version"),
        (unknown, "unknown_id"),
        (twice, "duplicate_id"),
    ] {
        let error = rt.state.dashboard.set_layout(layout).unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(rt.state.dashboard.layout(), &kept);
    }
    // A panel that a layout does not name can be restored.
    let one = DashboardLayout::rows([id("grid")]);
    rt.state.dashboard.set_layout(one).unwrap();
    settle(&mut rt);
    click(&mut rt, "dash/restore/plan");
    assert_eq!(order(&log(&mut rt)[0]), ["grid", "plan"]);
}

#[test]
fn j5_a_selection_is_shared_and_reported_once() {
    let mut rt = run(app());
    click(&mut rt, "select-chart");
    click(&mut rt, "select-plan");
    assert_eq!(rt.state.heard, ["chart 1"]);
    let shown = nodes(&mut rt);
    let shown = shown
        .iter()
        .filter(|n| n["name"] == "Selected: row-1")
        .count();
    assert_eq!(shown, 3);
}

#[test]
fn dsh014_names_come_from_the_messages() {
    let mut german = app();
    german.kit = Kit::neutral(false).with_ext(Messages {
        dashboard_close: "{title} schließen".into(),
        ..Messages::default()
    });
    let mut rt = run(german);
    assert!(has(&mut rt, "button", "Orders schließen"));
    for (role, name) in [
        ("group", "Sales"),
        ("region", "Orders"),
        ("button", "Move Orders"),
    ] {
        assert!(
            has(&mut rt, role, name),
            "{role} {name}: {:#?}",
            nodes(&mut rt)
        );
    }
}

#[test]
fn the_recipes_build_on_runes_shell_and_master_detail() {
    struct Shell {
        kit: Kit,
        sidebar: PaneState,
    }
    fn view(s: &Shell, _: &mut Cx<Shell>) -> El {
        let detail = list_and_detail("orders", text("List"), text("Detail"), &s.kit);
        application_shell(detail, &s.kit)
            .sidebar(&s.sidebar, |s: &mut Shell| &mut s.sidebar, text("Side"))
            .build(&s.kit)
    }
    let state = Shell {
        kit: Kit::neutral(false),
        sidebar: PaneState::new(200.0),
    };
    let mut rt = Runtime::new(state, view, (900.0, 600.0), Env::new(false, 1.0));
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    rt.key(KeyEvent {
        key: Key::Tab,
        mods: Mods::default(),
    });
    assert!(rt.find("orders-detail").is_some());
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("Resize sidebar"));
}

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        SIZE,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, rt: &mut Runtime<App>) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/dashboard-layouts");
    let pixels = picture(rt);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn the_dashboard_is_drawn_in_light_and_dark() {
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        let mut state = app();
        state.kit = Kit::neutral(dark);
        let mut rt = run(state);
        save(&format!("{mode}.png"), &mut rt);
        click(&mut rt, "dash/panel/chart/close");
        click(&mut rt, DIVIDER);
        save(&format!("{mode}-closed.png"), &mut rt);
        rt.state.dashboard =
            DashboardState::new("dash", PANELS.map(|(name, _)| id(name)), start()).unwrap();
        settle(&mut rt);
        let from = center(&rt, "dash/panel/grid/header");
        let to = center(&rt, "dash/pane/plan");
        drag(&mut rt, from, (to.0, to.1 + 40.0));
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        save(&format!("{mode}-drop.png"), &mut rt);
        release(&mut rt, to);
        for name in ["grid", "chart", "plan"] {
            click(&mut rt, &format!("dash/panel/{name}/close"));
        }
        save(&format!("{mode}-empty.png"), &mut rt);
    }
}

#[test]
fn columns_and_rows_are_drawn_along_their_axis() {
    let layout = DashboardLayout::columns([id("grid"), id("chart")]);
    assert!(matches!(
        layout.root,
        Some(DashboardNode::Split {
            axis: PanelAxis::Horizontal,
            ..
        })
    ));
    let mut state = app();
    state.dashboard.set_layout(layout).unwrap();
    let rt = run(state);
    let (a, b) = (
        center(&rt, "dash/pane/grid"),
        center(&rt, "dash/pane/chart"),
    );
    assert!(a.0 < b.0 && (a.1 - b.1).abs() < 1.0);
}

#[test]
fn dsh013_a_panel_of_another_dashboard_is_ignored() {
    struct Two {
        kit: Kit,
        left: DashboardState,
        right: DashboardState,
        events: usize,
    }
    fn half<'a>(
        get: fn(&Two) -> &DashboardState,
        get_mut: fn(&mut Two) -> &mut DashboardState,
    ) -> Dashboard<'a, Two> {
        Dashboard::new("Two", get, get_mut, |_, _| col())
            .on_event(|t: &mut Two, _, _| t.events += 1)
    }
    fn view(t: &Two, _: &mut Cx<Two>) -> El {
        let left = half(|t| &t.left, |t| &mut t.left).build(t, &t.kit);
        let right = half(|t| &t.right, |t| &mut t.right).build(t, &t.kit);
        row().size(900.0, 400.0).children([
            col().w(450.0).h(400.0).child(left),
            col().w(450.0).h(400.0).child(right),
        ])
    }
    let state = |key: &str, name: &str| {
        let layout = DashboardLayout::rows([id(name)]);
        DashboardState::new(key, [id(name)], layout).unwrap()
    };
    let two = Two {
        kit: Kit::neutral(false),
        left: state("left", "a"),
        right: state("right", "b"),
        events: 0,
    };
    let mut rt = Runtime::new(two, view, (900.0, 400.0), Env::new(false, 1.0));
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    let from = rt.find("left/panel/a/header").unwrap();
    let to = rt.find("right/pane/b").unwrap();
    rt.pointer_down(from.0, from.1);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        rt.pointer_move(
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to.0, to.1);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.events, 0);
    assert_eq!(rt.state.right.layout().panels(), [&id("b")]);
}

#[test]
fn panels_may_have_any_identity() {
    let mut app = app();
    let panels = ["restore", "header", "panel"].map(id);
    let layout = DashboardLayout::main_and_side(id("restore"), [id("header"), id("panel")]);
    app.dashboard = DashboardState::new("dash", panels, layout).unwrap();
    let mut rt = run(app);
    let twice = |rt: &Runtime<App>| {
        let mut seen = std::collections::BTreeSet::new();
        let keys = rt.elements().into_iter().filter_map(|e| e.key);
        keys.filter(|k| k.starts_with("dash/") && !seen.insert(k.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(twice(&rt), Vec::<String>::new());
    // Closed, a panel has a button that no header may share its key with.
    click(&mut rt, "dash/panel/header/close");
    assert_eq!(twice(&rt), Vec::<String>::new());
}
