//! Docking (`docking@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "workbench")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, col, text};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::workbench::{
    Docking, DockingEvent, DockingLayout, DockingNode, DockingState, FloatPlace, FloatingGroup,
    GroupId, PanelAxis, PanelGroup, PanelTarget,
};

const PANELS: [(&str, &str); 4] = [
    ("files", "Files"),
    ("text", "Text"),
    ("notes", "Notes"),
    ("log", "Log"),
];

struct App {
    kit: Kit,
    docking: DockingState,
    size: (f32, f32),
    /// The group whose window is drawn in place of the area.
    window: Option<GroupId>,
    log: Vec<DockingEvent>,
}

fn id(name: &str) -> Id {
    Id::new(name)
}

/// `files` beside `text` and `notes`; `log` floats.
fn start() -> DockingLayout {
    let mut layout = DockingLayout::new(Some(DockingNode::split(
        PanelAxis::Horizontal,
        0.4,
        PanelGroup::new(1, id("files"), []).into(),
        PanelGroup::new(2, id("text"), [id("notes")]).into(),
    )));
    layout.floating.push(FloatingGroup {
        group: PanelGroup::new(3, id("log"), []),
        place: FloatPlace {
            x: 500.0,
            y: 250.0,
            width: 300.0,
            height: 200.0,
        },
    });
    layout
}

fn app(dark: bool) -> App {
    let panels = PANELS.map(|(name, _)| id(name));
    App {
        kit: Kit::neutral(dark),
        docking: DockingState::new("dock", panels, start()).unwrap(),
        size: (900.0, 600.0),
        window: None,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut docking = Docking::new(
        "Workspace",
        |a: &App| &a.docking,
        |a: &mut App| &mut a.docking,
        |panel, kit| {
            let row = |n: usize| text(format!("{panel} {n}")).color(kit.c.text_base);
            let rows = (0..60).map(|n| row(n).key(format!("row-{panel}-{n}")));
            col()
                .key(format!("list-{panel}"))
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .scroll(ScrollSpec::default())
                .children(rows)
        },
    )
    .windows(true)
    .on_event(|a: &mut App, event, _| a.log.push(event));
    for (name, title) in PANELS {
        docking = docking.title(id(name), title);
    }
    let mut layer = Vec::new();
    let area = match app.window {
        Some(group) => docking.build_window(group, app, &app.kit, &mut layer),
        None => docking.build(app, &app.kit, &mut layer),
    };
    let page = col().size(app.size.0, app.size.1).child(area);
    rune_kit::root(page, layer)
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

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

fn drag(rt: &mut Runtime<App>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    for step in 1..=10 {
        let part = step as f32 / 10.0;
        let at = |a: f32, b: f32| a + (b - a) * part;
        rt.pointer_move(at(from.0, to.0), at(from.1, to.1));
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.unwrap_or_else(|| panic!("{key} is not shown")).rect
}

fn middle(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    let [x, y, w, h] = rect(rt, key);
    (x + w / 2.0, y + h / 2.0)
}

fn is_shown(rt: &Runtime<App>, key: &str) -> bool {
    let all = rt.elements();
    let found = all.iter().find(|e| e.key.as_deref() == Some(key));
    found.is_some_and(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0)
}

fn focused(rt: &Runtime<App>) -> Option<String> {
    let all = rt.elements();
    let found = all.into_iter().find(|e| e.focused)?;
    found.key.map(|key| key.to_string())
}

fn log(rt: &mut Runtime<App>) -> Vec<DockingEvent> {
    std::mem::take(&mut rt.state.log)
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, rt: &mut Runtime<App>) {
    let size = (rt.state.size.0 as u32, rt.state.size.1 as u32);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/docking");
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png.unwrap()).unwrap();
}

/// The place of the element that assistive technology finds by its role and name.
fn named(rt: &Runtime<App>, role: &str, name: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all.iter().find(|e| {
        let same = e.accessible_name.as_deref() == Some(name);
        same && e.role == role && e.rect[2] > 0.0
    });
    let names: Vec<_> = all.iter().filter(|e| e.role == role).collect();
    let names: Vec<_> = names.iter().map(|e| e.accessible_name.as_deref()).collect();
    found
        .unwrap_or_else(|| panic!("no {role} {name}: {names:?}"))
        .rect
}

fn tab(rt: &Runtime<App>, name: &str) -> (f32, f32) {
    let [x, y, w, h] = named(rt, "tab", name);
    (x + w / 2.0, y + h / 2.0)
}

fn press_at(rt: &mut Runtime<App>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

/// Opens the menu of a group and chooses an entry.
fn choose(rt: &mut Runtime<App>, group: u32, entry: &str) {
    click(rt, &format!("dock/menu/{group}"));
    let [x, y, w, h] = named(rt, "menuitem", entry);
    // A long menu near the lower edge scrolls.
    let below = (y + h - rt.state.size.1 + 20.0).max(0.0);
    rt.wheel(x + w / 2.0, rt.state.size.1 - 40.0, -below);
    settle(rt);
    let [x, y, w, h] = named(rt, "menuitem", entry);
    press_at(rt, (x + w / 2.0, y + h / 2.0));
}

/// The panels of each group: docked, floating, in windows. The one that shows is marked.
fn shape(rt: &Runtime<App>) -> String {
    let layout = rt.state.docking.layout();
    let name = |g: &PanelGroup| {
        let mark = |p: &Id| format!("{p}{}", if *p == g.active { "*" } else { "" });
        g.panels.iter().map(mark).collect::<Vec<_>>().join("+")
    };
    let line = |groups: Vec<&PanelGroup>| groups.into_iter().map(name).collect::<Vec<_>>();
    let parts = [
        line(layout.docked()),
        line(layout.floating.iter().map(|f| &f.group).collect()),
        line(layout.windows.iter().collect()),
    ];
    parts.map(|p| p.join(" ")).join(" | ")
}

/// The changes of the layout that were reported, and that the last one is the layout now.
fn changes(rt: &mut Runtime<App>) -> usize {
    let now = rt.state.docking.layout().clone();
    let all: Vec<DockingLayout> = log(rt)
        .into_iter()
        .filter_map(|event| match event {
            DockingEvent::LayoutChanged(layout) => Some(layout),
            _ => None,
        })
        .collect();
    if let Some(last) = all.last() {
        assert_eq!(*last, now);
    }
    all.len()
}

const NONE: Mods = Mods {
    shift: false,
    ctrl: false,
    alt: false,
    cmd: false,
    logo: false,
};
const ALT: Mods = Mods { alt: true, ..NONE };

#[test]
fn j1_a_tab_shows_its_panel_and_the_other_keeps_its_place() {
    let mut rt = run(app(false));
    let [x, y, ..] = rect(&rt, "list-text");
    let top = rect(&rt, "row-text-20");
    rt.wheel(x + 40.0, y + 40.0, -200.0);
    settle(&mut rt);
    let scrolled = rect(&rt, "row-text-20");
    assert!(scrolled[1] < top[1]);
    let at = tab(&rt, "Notes");
    press_at(&mut rt, at);
    assert_eq!(shape(&rt), "files* text+notes* | log* | ");
    assert_eq!(changes(&mut rt), 1);
    assert!(is_shown(&rt, "dock/panel/notes") && !is_shown(&rt, "dock/panel/text"));
    let at = tab(&rt, "Text");
    press_at(&mut rt, at);
    assert_eq!(rect(&rt, "row-text-20"), scrolled);
}

#[test]
fn j2_dragged_tabs_join_split_and_change_their_order() {
    let mut rt = run(app(false));
    let (from, to) = (tab(&rt, "Text"), tab(&rt, "Files"));
    drag(&mut rt, from, (to.0 + 30.0, to.1));
    assert_eq!(shape(&rt), "files+text* notes* | log* | ");
    assert_eq!(changes(&mut rt), 1);
    // The left half of a tab puts it before.
    let (from, to) = (tab(&rt, "Text"), tab(&rt, "Files"));
    drag(&mut rt, from, (to.0 - 20.0, to.1));
    assert_eq!(shape(&rt), "text*+files notes* | log* | ");
    // The lower edge of another group splits it.
    let [x, y, w, h] = rect(&rt, "dock/panel/notes");
    let from = tab(&rt, "Files");
    drag(&mut rt, from, (x + w * 0.3, y + h * 0.9));
    assert_eq!(shape(&rt), "text* notes* files* | log* | ");
    // The middle of a group adds to its tabs.
    let [x, y, w, h] = rect(&rt, "dock/panel/text");
    let from = tab(&rt, "Log");
    drag(&mut rt, from, (x + w * 0.5, y + h * 0.5));
    assert_eq!(shape(&rt), "text+log* notes* files* |  | ");
    // Pressing `Files` showed it before it was dragged away.
    assert_eq!(changes(&mut rt), 4);
}

#[test]
fn j2_a_tab_dropped_where_it_is_changes_nothing() {
    let mut rt = run(app(false));
    let from = tab(&rt, "Files");
    let at = middle(&rt, "dock/panel/files");
    drag(&mut rt, from, at);
    assert_eq!(rt.state.docking.layout(), &start());
    // Escape ends a drag without a change.
    let to = middle(&rt, "dock/panel/text");
    rt.pointer_down(from.0, from.1);
    rt.pointer_move(to.0, to.1);
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Escape, NONE);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(rt.state.docking.layout(), &start());
    assert_eq!(changes(&mut rt), 0);
}

#[test]
fn j3_the_menu_does_all_without_a_drag() {
    for (group, entry, after) in [
        (2, "Split: Left", "files* text* notes* | log* | "),
        (2, "Split: Right", "files* notes* text* | log* | "),
        (2, "Split: Above", "files* text* notes* | log* | "),
        (2, "Split: Below", "files* notes* text* | log* | "),
        (1, "Dock at an edge: Right", "text*+notes files* | log* | "),
        (1, "Add to the tabs of Text", "text+notes+files* | log* | "),
        (1, "Add to the tabs of Log", "text*+notes | log+files* | "),
        (2, "Float", "files* notes* | log* text* | "),
        (3, "Dock", "files* text*+notes log* |  | "),
        (3, "Dock at an edge: Left", "log* files* text*+notes |  | "),
        (2, "Move to a new window", "files* notes* | log* | text*"),
        (2, "Close Text", "files* notes* | log* | "),
    ] {
        let mut rt = run(app(false));
        choose(&mut rt, group, entry);
        assert_eq!(shape(&rt), after, "{entry}");
        assert_eq!(changes(&mut rt), 1, "{entry}");
        assert!(!rt.elements().iter().any(|e| e.role == "menu"), "{entry}");
    }
}

#[test]
fn j3_the_focus_follows_a_panel_that_is_moved_with_keys() {
    let mut rt = run(app(false));
    for _ in 0..30 {
        if focused(&rt).as_deref() == Some("dock/menu/2") {
            break;
        }
        press(&mut rt, Key::Tab, NONE);
    }
    assert_eq!(focused(&rt).as_deref(), Some("dock/menu/2"));
    press(&mut rt, Key::Enter, NONE);
    // The first entry splits to the left.
    press(&mut rt, Key::Enter, NONE);
    assert_eq!(shape(&rt), "files* text* notes* | log* | ");
    let group = rt.state.docking.layout().group_of(&id("text")).unwrap().id;
    let button = format!("dock/menu/{}", group.0);
    assert_eq!(focused(&rt), Some(button));
}

#[test]
fn j4_a_floating_group_is_moved_and_resized_inside_the_area() {
    let mut rt = run(app(false));
    let place = |rt: &Runtime<App>| rect(rt, "dock/group/3");
    let before = place(&rt);
    let from = middle(&rt, "dock/group/3/move");
    drag(&mut rt, from, (from.0 - 200.0, from.1 - 100.0));
    let after = place(&rt);
    assert_eq!([before[0] - 200.0, before[1] - 100.0], [after[0], after[1]]);
    assert_eq!(changes(&mut rt), 1);
    let from = middle(&rt, "dock/group/3/resize");
    drag(&mut rt, from, (from.0 + 50.0, from.1 + 30.0));
    let larger = place(&rt);
    assert_eq!([after[2] + 50.0, after[3] + 30.0], [larger[2], larger[3]]);
    // Far outside it stops at the edge.
    let from = middle(&rt, "dock/group/3/move");
    drag(&mut rt, from, (5000.0, 5000.0));
    let [x, y, w, h] = place(&rt);
    assert_eq!((x + w, y + h), (900.0, 600.0));
    changes(&mut rt);
    // Escape puts it back.
    let from = middle(&rt, "dock/group/3/move");
    rt.pointer_down(from.0, from.1);
    rt.pointer_move(from.0 - 90.0, from.1 - 90.0);
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Escape, NONE);
    rt.pointer_up(from.0 - 90.0, from.1 - 90.0);
    settle(&mut rt);
    assert_eq!(place(&rt), [x, y, w, h]);
    assert_eq!(changes(&mut rt), 0);
}

#[test]
fn j4_the_arrow_keys_move_and_resize_a_floating_group() {
    let mut rt = run(app(false));
    let place = |rt: &Runtime<App>| rect(rt, "dock/group/3");
    let [x, y, w, h] = place(&rt);
    for (handle, after) in [
        ("move", [x + 16.0, y - 16.0, w, h]),
        ("resize", [x + 16.0, y - 16.0, w + 16.0, h - 16.0]),
    ] {
        let handle = format!("dock/group/3/{handle}");
        for _ in 0..40 {
            if focused(&rt).as_ref() == Some(&handle) {
                break;
            }
            press(&mut rt, Key::Tab, NONE);
        }
        press(&mut rt, Key::Right, NONE);
        press(&mut rt, Key::Up, NONE);
        assert_eq!(focused(&rt), Some(handle));
        assert_eq!(place(&rt), after);
        assert_eq!(changes(&mut rt), 2);
    }
}

#[test]
fn j5_one_group_fills_the_area_and_escape_brings_all_back() {
    for group in [2, 3] {
        let mut rt = run(app(false));
        choose(&mut rt, group, "Maximize");
        let id = GroupId(group);
        assert_eq!(log(&mut rt), [DockingEvent::MaximizedChanged(Some(id))]);
        assert_eq!(
            rect(&rt, &format!("dock/group/{group}")),
            [0.0, 0.0, 900.0, 600.0]
        );
        let other = format!("dock/group/{}", 5 - group);
        assert!(!is_shown(&rt, &other) && !is_shown(&rt, "dock/group/1"));
        press(&mut rt, Key::Escape, NONE);
        assert_eq!(log(&mut rt), [DockingEvent::MaximizedChanged(None)]);
        assert_eq!(rt.state.docking.layout(), &start());
        // Alt+Enter does both from inside the group.
        press(&mut rt, Key::Enter, ALT);
        assert_eq!(rt.state.docking.maximized(), Some(id));
        press(&mut rt, Key::Enter, ALT);
        assert_eq!(rt.state.docking.maximized(), None);
    }
}

#[test]
fn j6_a_closed_panel_is_offered_above_and_comes_back() {
    let mut rt = run(app(false));
    let [x, y, w, h] = named(&rt, "button", "Close Files");
    press_at(&mut rt, (x + w / 2.0, y + h / 2.0));
    assert_eq!(shape(&rt), "text*+notes | log* | ");
    click(&mut rt, "dock/open/files");
    assert_eq!(rt.state.docking.layout(), &start());
    assert_eq!(changes(&mut rt), 2);
}

#[test]
fn j7_a_window_is_opened_drawn_and_closed_by_the_host() {
    let mut rt = run(app(false));
    choose(&mut rt, 3, "Move to a new window");
    let layout = rt.state.docking.layout().clone();
    let window = GroupId(3);
    assert_eq!(
        log(&mut rt),
        [
            DockingEvent::LayoutChanged(layout),
            DockingEvent::WindowOpened(window)
        ]
    );
    assert!(!is_shown(&rt, "dock/panel/log"));
    rt.state.window = Some(window);
    settle(&mut rt);
    assert_eq!(rect(&rt, "dock/group/3"), [0.0, 0.0, 900.0, 600.0]);
    choose(&mut rt, 3, "Dock");
    assert_eq!(shape(&rt), "files* text*+notes log* |  | ");
    assert_eq!(log(&mut rt)[1..], [DockingEvent::WindowClosed(window)]);
    // The window of a group that is in no window is empty.
    assert!(!is_shown(&rt, "dock/panel/log"));
}

#[test]
fn j8_a_narrow_area_has_one_row_of_tabs_and_keeps_the_layout() {
    let mut narrow = app(false);
    narrow.size = (360.0, 640.0);
    let mut rt = run(narrow);
    let at = tab(&rt, "Notes");
    press_at(&mut rt, at);
    assert!(is_shown(&rt, "dock/panel/notes") && !is_shown(&rt, "dock/panel/files"));
    assert_eq!(rt.state.docking.layout(), &start());
    assert_eq!(changes(&mut rt), 0);
    let [x, _, w, _] = rect(&rt, "dock/panel/notes");
    assert!(x >= 0.0 && x + w <= 360.0);
    // Turned to its side there is room again, and all is where it was.
    rt.state.size = (900.0, 600.0);
    rt.set_viewport((900.0, 600.0), 1.0);
    settle(&mut rt);
    settle(&mut rt);
    assert!(is_shown(&rt, "dock/group/3") && is_shown(&rt, "dock/panel/files"));
}

#[test]
fn dkg010_every_control_is_large_enough_for_a_finger() {
    for size in [(900.0, 600.0), (360.0, 640.0)] {
        let mut touch = app(false);
        touch.kit = Kit::neutral(false).with_touch_controls(true);
        touch.size = size;
        let mut rt = run(touch);
        save(&format!("touch-{}.png", size.0), &mut rt);
        for e in rt.elements() {
            let control = ["button", "tab"].contains(&e.role) && e.visible[2] > 0.0;
            let small = e.rect[2] < 43.9 || e.rect[3] < 43.9;
            assert!(
                !(control && small),
                "{:?} {:?} {:?}",
                e.key,
                e.accessible_name,
                e.rect
            );
        }
    }
}

#[test]
fn dkg008_the_host_moves_a_panel_without_an_event() {
    let mut rt = run(app(false));
    let to = PanelTarget::Tab(GroupId(1), 0);
    rt.state.docking.move_panel(&id("log"), to).unwrap();
    settle(&mut rt);
    assert_eq!(shape(&rt), "log*+files text*+notes |  | ");
    assert!(log(&mut rt).is_empty() && is_shown(&rt, "dock/panel/log"));
}

#[test]
fn the_pictures_of_docking() {
    for (dark, mode) in [(false, "light"), (true, "dark")] {
        let mut rt = run(app(dark));
        save(&format!("{mode}-area.png"), &mut rt);
        click(&mut rt, "dock/menu/2");
        save(&format!("{mode}-menu.png"), &mut rt);
        let mut narrow = app(dark);
        narrow.size = (360.0, 640.0);
        save(&format!("{mode}-narrow.png"), &mut run(narrow));
    }
}

#[test]
fn dkg018_an_arrow_key_changes_nothing_while_the_handle_is_dragged() {
    let mut rt = run(app(false));
    let [x, y, ..] = rect(&rt, "dock/group/3");
    let from = middle(&rt, "dock/group/3/move");
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(from.0 - 60.0, from.1);
    rt.frame(1.0 / 60.0);
    press(&mut rt, Key::Down, NONE);
    assert_eq!(changes(&mut rt), 0);
    rt.pointer_move(from.0 - 61.0, from.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(from.0 - 61.0, from.1);
    settle(&mut rt);
    let [to_x, to_y, ..] = rect(&rt, "dock/group/3");
    assert_eq!((to_x - x, to_y - y), (-61.0, 0.0));
    assert_eq!(changes(&mut rt), 1);
}

#[test]
fn dkg014_a_double_click_on_a_tab_floats_its_panel_and_docks_a_group() {
    let mut rt = run(app(false));
    for (title, floating) in [("Notes", 2), ("Log", 1)] {
        let at = tab(&rt, title);
        for _ in 0..2 {
            rt.pointer_move(at.0, at.1);
            rt.pointer_down(at.0, at.1);
            rt.pointer_up(at.0, at.1);
        }
        settle(&mut rt);
        assert_eq!(rt.state.docking.layout().floating.len(), floating);
    }
}

#[test]
fn dkg007_a_huge_place_is_drawn_small_from_the_first_picture_on() {
    let mut app = app(false);
    let mut layout = start();
    let most = f32::MAX;
    layout.floating[0].place = FloatPlace {
        x: most,
        y: -most,
        width: most,
        height: most,
    };
    app.docking.set_layout(layout).unwrap();
    let mut rt = Runtime::new(app, view, (900.0, 600.0), Env::new(false, 1.0));
    rt.frame(1.0 / 60.0);
    assert!(
        rect(&rt, "dock/group/3")
            .iter()
            .all(|side| *side < 20_000.0)
    );
    settle(&mut rt);
    let [x, y, w, h] = rect(&rt, "dock/group/3");
    assert!(x >= 0.0 && y >= 0.0 && x + w <= 900.0 && y + h <= 600.0);
}
