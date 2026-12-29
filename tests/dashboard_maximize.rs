//! One panel over the whole dashboard (`dashboard-layouts@v2`, `DSH-030` to `DSH-037`), without a
//! window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "workbench")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, Tx, col, text,
};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardEvent, DashboardLayout, DashboardState,
};

const SIZE: (u32, u32) = (900, 600);
const PANELS: [(&str, &str); 3] = [("grid", "Orders"), ("chart", "Revenue"), ("plan", "Plan")];

struct App {
    kit: Kit,
    dashboard: DashboardState,
    /// Whether the control in a panel uses *Escape* itself, and how often it did.
    greedy: bool,
    taken: usize,
    log: Vec<DashboardEvent>,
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
        greedy: false,
        taken: 0,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut dashboard = Dashboard::new(
        "Sales",
        |a: &App| &a.dashboard,
        |a: &mut App| &mut a.dashboard,
        |panel, kit| {
            let button = Button::new("Select row")
                .on_press(|_: &mut App, _: &mut Tx| {})
                .build(kit)
                .key(format!("inside-{panel}"));
            col()
                .items_start()
                .child(text(panel.to_string()).color(kit.c.text_base))
                .child(button)
                .child(
                    col()
                        .key(format!("list-{panel}"))
                        .h(80.0)
                        .self_stretch()
                        .scroll(ScrollSpec::default())
                        .children(
                            (0..40)
                                .map(|n| text(format!("Row {n}")).key(format!("row-{panel}-{n}"))),
                        ),
                )
                .on_key(|a: &mut App, event, _| {
                    let take = a.greedy && event.key == Key::Escape;
                    a.taken += usize::from(take);
                    take
                })
        },
    )
    .on_event(|a: &mut App, event, _| a.log.push(event));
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

/// Long enough that the next click starts a new pair.
fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn escape(rt: &mut Runtime<App>) {
    press(rt, Key::Escape, Mods::default());
}

fn alt_enter(rt: &mut Runtime<App>) {
    let mods = Mods {
        alt: true,
        ..Mods::default()
    };
    press(rt, Key::Enter, mods);
}

fn double_click(rt: &mut Runtime<App>, (x, y): (f32, f32)) {
    for _ in 0..2 {
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

fn log(rt: &mut Runtime<App>) -> Vec<DashboardEvent> {
    std::mem::take(&mut rt.state.log)
}

fn filled(name: &str) -> [DashboardEvent; 1] {
    [DashboardEvent::MaximizedChanged(Some(id(name)))]
}

const ALL: [DashboardEvent; 1] = [DashboardEvent::MaximizedChanged(None)];

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("{key} is not shown")).rect
}

fn focused(rt: &Runtime<App>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)?
        .key
        .map(|key| key.to_string())
}

/// Moves the focus to `key` with Tab.
fn tab_to(rt: &mut Runtime<App>, key: &str) {
    for _ in 0..30 {
        if focused(rt).as_deref() == Some(key) {
            return;
        }
        press(rt, Key::Tab, Mods::default());
    }
    panic!("{key} is not reached with Tab");
}

/// The place of the title in the header, where no button lies.
fn title(rt: &Runtime<App>, panel: &str) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, &format!("dash/panel/{panel}/header"));
    (x + w * 0.5, y + h * 0.5)
}

/// Hidden panels stay in the tree without any room.
fn is_shown(rt: &Runtime<App>, key: &str) -> bool {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.is_some_and(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0)
}

fn only_chart_is_shown(rt: &mut Runtime<App>) {
    let (root, pane) = (rect(rt, "dash/root"), rect(rt, "dash/pane/chart"));
    for at in 0..4 {
        assert!((root[at] - pane[at]).abs() < 0.6, "{root:?} {pane:?}");
    }
    for name in ["grid", "plan"] {
        assert!(!is_shown(rt, &format!("dash/pane/{name}")), "{name}");
    }
    assert!(!is_shown(rt, "dash/dock-split-root-handle"));
    // Assistive technology and the Tab key find only this panel.
    let names = rt.accessibility_json().to_string();
    assert!(!names.contains("Move Orders") && !names.contains("Resize panes"));
    let start = focused(rt);
    for _ in 0..12 {
        press(rt, Key::Tab, Mods::default());
        let at = focused(rt).unwrap_or_default();
        let other = ["grid", "plan", "split"]
            .iter()
            .any(|part| at.contains(part));
        assert!(!other, "{at}");
        if focused(rt) == start {
            break;
        }
    }
}

#[test]
fn j6_the_button_fills_the_dashboard_and_brings_all_panels_back() {
    let mut rt = run(app());
    // A share of the user's own, which has to come back.
    click(&mut rt, "dash/dock-split-root-handle");
    press(&mut rt, Key::Left, Mods::default());
    let before = rt.state.dashboard.layout().clone();
    assert_ne!(before, start());
    log(&mut rt);
    let places = ["grid", "chart", "plan"].map(|n| rect(&rt, &format!("dash/pane/{n}")));
    click(&mut rt, "dash/panel/chart/maximize");
    assert_eq!(log(&mut rt), filled("chart"));
    assert_eq!(rt.state.dashboard.maximized(), Some(&id("chart")));
    only_chart_is_shown(&mut rt);
    // The focus stayed on the button, which now does the opposite.
    assert_eq!(focused(&rt).as_deref(), Some("dash/panel/chart/maximize"));
    let names = rt.accessibility_json().to_string();
    assert!(names.contains("Show all panels") && !names.contains("Maximize Revenue"));
    press(&mut rt, Key::Enter, Mods::default());
    assert_eq!(log(&mut rt), ALL);
    assert_eq!(rt.state.dashboard.layout(), &before);
    assert_eq!(focused(&rt).as_deref(), Some("dash/panel/chart/maximize"));
    let after = ["grid", "chart", "plan"].map(|n| rect(&rt, &format!("dash/pane/{n}")));
    assert_eq!(places, after);
}

#[test]
fn j6_a_double_click_on_the_header_and_escape() {
    let mut rt = run(app());
    let at = title(&rt, "chart");
    double_click(&mut rt, at);
    assert_eq!(log(&mut rt), filled("chart"));
    only_chart_is_shown(&mut rt);
    escape(&mut rt);
    assert_eq!(log(&mut rt), ALL);
    // Escape means nothing to the dashboard when all panels are shown.
    escape(&mut rt);
    assert!(log(&mut rt).is_empty());
    // The way back works by a double click too.
    let at = title(&rt, "chart");
    double_click(&mut rt, at);
    let at = title(&rt, "chart");
    double_click(&mut rt, at);
    assert_eq!(log(&mut rt), [filled("chart"), ALL].concat());
    // One click, and two on a button of the header, are no double click on it.
    let at = title(&rt, "chart");
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    settle(&mut rt);
    let [x, y, w, h] = rect(&rt, "dash/panel/chart/move");
    double_click(&mut rt, (x + w * 0.5, y + h * 0.5));
    assert!(log(&mut rt).is_empty());
}

#[test]
fn j6_alt_enter_works_from_inside_a_panel_and_keeps_the_focus() {
    let mut rt = run(app());
    tab_to(&mut rt, "inside-chart");
    alt_enter(&mut rt);
    assert_eq!(log(&mut rt), filled("chart"));
    only_chart_is_shown(&mut rt);
    assert_eq!(focused(&rt).as_deref(), Some("inside-chart"));
    alt_enter(&mut rt);
    assert_eq!(log(&mut rt), ALL);
    assert_eq!(focused(&rt).as_deref(), Some("inside-chart"));
    // The move handle goes away, so the focus goes to the button beside it.
    click(&mut rt, "dash/panel/chart/move");
    alt_enter(&mut rt);
    assert_eq!(log(&mut rt), filled("chart"));
    assert!(rt.find("dash/panel/chart/move").is_none());
    assert_eq!(focused(&rt).as_deref(), Some("dash/panel/chart/maximize"));
}

#[test]
fn j6_a_control_that_uses_escape_gets_it_first() {
    let mut greedy = app();
    greedy.greedy = true;
    let mut rt = run(greedy);
    tab_to(&mut rt, "inside-chart");
    alt_enter(&mut rt);
    log(&mut rt);
    escape(&mut rt);
    assert_eq!(rt.state.taken, 1);
    assert!(log(&mut rt).is_empty());
    rt.state.greedy = false;
    settle(&mut rt);
    escape(&mut rt);
    assert_eq!(log(&mut rt), ALL);
}

#[test]
fn dsh032_lists_stay_where_the_user_scrolled_them() {
    let mut rt = run(app());
    for panel in ["grid", "chart"] {
        let [x, y, ..] = rect(&rt, &format!("list-{panel}"));
        rt.wheel(x + 10.0, y + 10.0, -200.0);
        settle(&mut rt);
    }
    let y = |rt: &Runtime<App>, panel: &str| {
        rect(rt, &format!("row-{panel}-0"))[1] - rect(rt, &format!("list-{panel}"))[1]
    };
    let moved = [y(&rt, "grid"), y(&rt, "chart")];
    assert!(moved[0] < -100.0 && moved[1] < -100.0, "{moved:?}");
    click(&mut rt, "dash/panel/chart/maximize");
    assert_eq!(y(&rt, "chart"), moved[1]);
    click(&mut rt, "dash/panel/chart/maximize");
    assert_eq!([y(&rt, "grid"), y(&rt, "chart")], moved);
}

#[test]
fn dsh034_closing_a_maximized_panel_shows_the_others() {
    let mut rt = run(app());
    click(&mut rt, "dash/panel/plan/close");
    log(&mut rt);
    click(&mut rt, "dash/panel/chart/maximize");
    log(&mut rt);
    assert!(
        rt.find("dash/restore/plan").is_none(),
        "the closed ones hide"
    );
    click(&mut rt, "dash/panel/chart/close");
    let events = log(&mut rt);
    let [DashboardEvent::LayoutChanged(layout), last] = &events[..] else {
        panic!("{events:?}");
    };
    assert_eq!(layout.panels(), [&id("grid")]);
    assert_eq!(last, &ALL[0]);
    assert!(rt.find("dash/pane/grid").is_some());
    assert!(rt.find("dash/restore/plan").is_some());
    // One panel fills the dashboard anyway: no button, no key, no double click.
    assert!(rt.find("dash/panel/grid/maximize").is_none());
    tab_to(&mut rt, "inside-grid");
    alt_enter(&mut rt);
    let at = title(&rt, "grid");
    double_click(&mut rt, at);
    assert!(log(&mut rt).is_empty());
}

#[test]
fn dsh035_the_host_maximizes_without_an_event() {
    let mut rt = run(app());
    let state = &mut rt.state.dashboard;
    state.maximize(Some(id("chart"))).unwrap();
    // Unknown and closed panels are refused, and nothing changes.
    assert_eq!(
        state.maximize(Some(id("map"))).unwrap_err().code(),
        "unknown_id"
    );
    assert_eq!(state.maximized(), Some(&id("chart")));
    settle(&mut rt);
    only_chart_is_shown(&mut rt);
    let state = &mut rt.state.dashboard;
    // A layout that shows the panel keeps it, one that does not ends it, a refused one neither.
    state
        .set_layout(DashboardLayout::rows([id("chart"), id("grid")]))
        .unwrap();
    assert_eq!(state.maximized(), Some(&id("chart")));
    assert!(
        state
            .set_layout(DashboardLayout::rows([id("map")]))
            .is_err()
    );
    assert_eq!(state.maximized(), Some(&id("chart")));
    state
        .set_layout(DashboardLayout::rows([id("grid"), id("plan")]))
        .unwrap();
    assert_eq!(state.maximized(), None);
    assert_eq!(
        state.maximize(Some(id("chart"))).unwrap_err().code(),
        "unknown_id"
    );
    settle(&mut rt);
    assert!(log(&mut rt).is_empty());
}

#[test]
fn dsh036_texts_come_from_the_messages() {
    let mut german = app();
    german.kit = Kit::neutral(false).with_ext(Messages {
        dashboard_maximize: "{title} maximieren".into(),
        dashboard_show_all: "Alle Bereiche zeigen".into(),
        ..Messages::default()
    });
    let mut rt = run(german);
    let names = rt.accessibility_json().to_string();
    assert!(names.contains("Revenue maximieren"));
    click(&mut rt, "dash/panel/chart/maximize");
    let names = rt.accessibility_json().to_string();
    assert!(names.contains("Alle Bereiche zeigen"));
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, rt: &mut Runtime<App>) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, SIZE, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (SIZE.0 * SIZE.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, SIZE.0, SIZE.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/dashboard-layouts");
    let png = rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &pixels);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

#[test]
fn a_maximized_panel_is_drawn_in_light_and_dark() {
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        let mut state = app();
        state.kit = Kit::neutral(dark);
        let mut rt = run(state);
        click(&mut rt, "dash/panel/chart/maximize");
        save(&format!("{mode}-maximized.png"), &mut rt);
    }
}
