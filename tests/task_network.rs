//! The network view (`task-network@v1`) without a window, along the journeys.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "planning")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::plan::{Critical, Dependency, DependencyKind, Plan, Task};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, WheelEvent, col, el, row,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::planning::{NetworkEvent, NetworkItem, NetworkState, NetworkView};
use serde_json::Value;

const SIZE: (u32, u32) = (1000, 600);

struct App {
    network: NetworkState,
    events: Vec<NetworkEvent>,
    data: Loadable<()>,
    dark: bool,
    /// Whether the host writes its dates short, as in the pictures.
    short: bool,
    /// The width of the page around the view.
    wide: f32,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let inner = NetworkView::new("Dependencies", |a: &App| &a.network, |a| &mut a.network)
        .data(app.data.clone())
        .on_event(|a: &mut App, e, _| a.events.push(e));
    let inner = if app.short {
        inner.format_date(|date| format!("{} Mar", date.day()))
    } else {
        inner
    };
    let inner = inner.build(app, &kit);
    // Nested beside other elements, as in a page.
    col()
        .w(app.wide)
        .h(SIZE.1 as f32)
        .fill(kit.c.bg_base)
        .padding(12.0)
        .gap(8.0)
        .child(el().h(8.0))
        .child(row().grow(1.0).min_h(0.0).self_stretch().child(inner))
}

fn id(text: &str) -> Id {
    Id::new(text)
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

fn task(name: &str, title: &str, from: i8, to: i8) -> Task {
    Task::days(id(name), title, march(from), march(to))
}

fn link(name: &str, from: &str, to: &str) -> Dependency {
    Dependency::new(id(name), id(from), id(to))
}

fn plan() -> Plan {
    let tasks = vec![
        Task::group(id("design"), "Design"),
        task("research", "Research", 2, 7)
            .parent(id("design"))
            .progress(1.0),
        task("sketches", "Sketches", 9, 14)
            .parent(id("design"))
            .progress(0.6),
        task("copy", "Copy text", 9, 11).parent(id("design")),
        task("api", "Interface", 16, 24),
        task("docs", "Documentation", 16, 27),
        Task::milestone(id("release"), "Release", march(30)),
    ];
    let links = vec![
        link("1", "research", "sketches"),
        link("2", "research", "copy"),
        link("3", "sketches", "api"),
        link("4", "copy", "docs")
            .kind(DependencyKind::StartToStart)
            .lag_minutes(2 * 24 * 60),
        link("5", "api", "release"),
        link("6", "docs", "release"),
        link("7", "research", "release"),
    ];
    Plan::new(tasks, links).unwrap()
}

fn critical() -> Critical {
    Critical {
        tasks: ["research", "sketches", "api", "release"]
            .into_iter()
            .map(id)
            .collect(),
        links: ["1", "3", "5"].into_iter().map(id).collect(),
    }
}

fn app() -> App {
    App {
        network: NetworkState::new("net", plan(), Zone::utc()).unwrap(),
        events: Vec::new(),
        data: Loadable::Ready(()),
        dark: false,
        short: false,
        wide: SIZE.0 as f32,
    }
}

fn marked() -> App {
    let mut app = app();
    app.network.set_critical(critical()).unwrap();
    app
}

fn settle(rt: &mut Runtime<App>) {
    for _ in 0..4 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
}

fn run(app: App) -> Runtime<App> {
    let size = (SIZE.0 as f32, SIZE.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn typed(rt: &mut Runtime<App>, text: &str) {
    press(rt, Key::Text(text.into()));
}

fn events(rt: &mut Runtime<App>) -> Vec<NetworkEvent> {
    std::mem::take(&mut rt.state.events)
}

fn said(rt: &mut Runtime<App>) -> String {
    let all = rt.take_announcements();
    all.into_iter().map(|(t, _)| t).next().unwrap_or_default()
}

/// The names of all nodes of a role.
fn names(rt: &Runtime<App>, role: &str) -> Vec<String> {
    fn walk(value: &Value, role: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if value["role"] == role {
                    out.push(value["name"].as_str().unwrap_or_default().to_owned());
                }
                map.values().for_each(|v| walk(v, role, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, role, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, role, &mut out);
    out
}

fn named(rt: &Runtime<App>, start: &str) -> String {
    let all = names(rt, "list-box-option");
    let found = all.iter().find(|n| n.starts_with(start));
    found
        .unwrap_or_else(|| panic!("no {start} in {all:#?}"))
        .clone()
}

fn selected_task(name: &str) -> NetworkEvent {
    NetworkEvent::Selected(Some(NetworkItem::Task(id(name))))
}

fn selected_link(name: &str) -> NetworkEvent {
    NetworkEvent::Selected(Some(NetworkItem::Link(id(name))))
}

fn focus(rt: &mut Runtime<App>) {
    click(rt, "net/task/research");
    events(rt);
    said(rt);
}

/// The rectangle of an element on the screen.
fn rect(rt: &Runtime<App>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("no element {key}"))
        .0
}

#[test]
fn tnw002_tnw010_tnw050_the_boxes_stand_in_layers_and_say_their_links() {
    let rt = run(app());
    let names = names(&rt, "list-box-option");
    assert_eq!(
        names.len(),
        6,
        "the summary without a dependency has no box: {names:#?}"
    );
    let copy = named(&rt, "Copy text");
    for part in [
        "9 Mar 2026 to 10 Mar 2026",
        "part of Design",
        "predecessors: Research (finish to start)",
        "successors: Documentation (start to start, lag 2 days)",
    ] {
        assert!(copy.contains(part), "{copy}");
    }
    let left = |key: &str| rect(&rt, &format!("net/task/{key}"))[0];
    assert!(left("research") < left("sketches"));
    assert!(left("sketches") < left("api"));
    assert!(left("api") < left("release"));
}

#[test]
fn tnw023_tnw024_tnw040_the_arrows_walk_along_the_links_and_each_step_is_one_event() {
    let mut rt = run(app());
    focus(&mut rt);
    let mut seen = Vec::new();
    // Research has three links out, the one to the highest row first.
    for key in [
        Key::Right,
        Key::Down,
        Key::Up,
        Key::Right,
        Key::Left,
        Key::Left,
    ] {
        press(&mut rt, key);
        let got = events(&mut rt);
        assert_eq!(got.len(), 1, "{got:?}");
        seen.extend(got);
    }
    assert!(matches!(
        &seen[0],
        NetworkEvent::Selected(Some(NetworkItem::Link(_)))
    ));
    assert_ne!(seen[0], seen[1]);
    assert_eq!(seen[0], seen[2]);
    assert!(matches!(
        &seen[3],
        NetworkEvent::Selected(Some(NetworkItem::Task(_)))
    ));
    assert_eq!(seen[5], selected_task("research"));
    let heard = said(&mut rt);
    // A polite announcement replaces the one before it.
    assert!(heard.starts_with("Research, task"), "{heard}");
    press(&mut rt, Key::Enter);
    let asked = NetworkEvent::Activated(NetworkItem::Task(id("research")));
    assert_eq!(events(&mut rt), [asked]);
    press(&mut rt, Key::Escape);
    assert_eq!(events(&mut rt), [NetworkEvent::Selected(None)]);
    press(&mut rt, Key::Escape);
    assert!(events(&mut rt).is_empty());
}

#[test]
fn tnw024_tnw041_a_press_selects_a_box_or_a_line_and_the_host_can_follow() {
    let mut rt = run(app());
    click(&mut rt, "net/task/sketches");
    assert_eq!(events(&mut rt), [selected_task("sketches")]);
    assert_eq!(rt.state.network.current(), Some(&id("sketches")));
    click(&mut rt, "net/task/sketches");
    let again = NetworkEvent::Activated(NetworkItem::Task(id("sketches")));
    assert_eq!(events(&mut rt), [again]);
    // The line from research to sketches, halfway across the gap.
    let [ax, ay, aw, ah] = rect(&rt, "net/task/research");
    let [bx, ..] = rect(&rt, "net/task/sketches");
    // Research has three links out; the one to the next box in its row leaves from the middle.
    let y = ay + ah / 2.0;
    rt.pointer_down(ax + aw + 3.0, y);
    rt.pointer_up(ax + aw + 3.0, y);
    settle(&mut rt);
    assert!(bx > ax + aw);
    assert_eq!(events(&mut rt), [selected_link("1")]);
    assert_eq!(rt.state.network.current(), None);
    assert!(rt.state.network.go_to(&id("api")));
    assert!(!rt.state.network.go_to(&id("design")), "no box");
    assert!(events(&mut rt).is_empty());
    assert_eq!(rt.state.network.current(), Some(&id("api")));
}

#[test]
fn tnw031_tnw032_tnw033_critical_tasks_are_marked_filtered_and_stepped_through() {
    let mut rt = run(marked());
    assert!(named(&rt, "Research").contains(", critical,"));
    assert!(!named(&rt, "Copy text").contains("critical"));
    focus(&mut rt);
    let mut steps = Vec::new();
    for _ in 0..3 {
        typed(&mut rt, "n");
        steps.extend(events(&mut rt));
    }
    assert_eq!(
        steps,
        [
            selected_link("1"),
            selected_task("sketches"),
            selected_link("3")
        ]
    );
    typed(&mut rt, "p");
    assert_eq!(events(&mut rt), [selected_task("sketches")]);
    typed(&mut rt, "o");
    assert_eq!(events(&mut rt), [NetworkEvent::FilterChanged(true)]);
    assert_eq!(names(&rt, "list-box-option").len(), 4);
    click(&mut rt, "net/toolbar/only");
    assert_eq!(events(&mut rt), [NetworkEvent::FilterChanged(false)]);
    assert_eq!(names(&rt, "list-box-option").len(), 6);
    click(&mut rt, "net/toolbar/next");
    assert_eq!(events(&mut rt).len(), 1);
}

#[test]
fn tnw030_without_marks_nothing_can_be_filtered_and_unknown_marks_are_refused() {
    let mut rt = run(app());
    focus(&mut rt);
    for key in ["o", "n", "p"] {
        typed(&mut rt, key);
    }
    assert!(events(&mut rt).is_empty());
    let mut wrong = critical();
    wrong.links.insert(id("nothing"));
    let refused = rt.state.network.set_critical(wrong);
    assert_eq!(refused, Err(ModelError::UnknownId { id: id("nothing") }));
    assert!(rt.state.network.critical().tasks.is_empty());
}

fn chain(count: usize) -> Plan {
    let tasks = (0..count)
        .map(|i| task(&format!("t{i}"), &format!("T{i}"), 2, 3))
        .collect();
    let links = (1..count)
        .map(|i| link(&format!("d{i}"), &format!("t{}", i - 1), &format!("t{i}")))
        .collect();
    Plan::new(tasks, links).unwrap()
}

#[test]
fn tnw022_tnw040_zoom_fit_and_pan_by_keys_buttons_wheel_and_drag() {
    let mut rt = run(app());
    focus(&mut rt);
    let width = |rt: &Runtime<App>| rect(rt, "net/task/research")[2];
    // The view opens fitted; the steps below start from full size.
    assert!(rt.state.network.zoom() < 1.0);
    while rt.state.network.zoom() < 1.0 {
        typed(&mut rt, "+");
    }
    events(&mut rt);
    let full = width(&rt);
    typed(&mut rt, "+");
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(width(&rt) > full);
    typed(&mut rt, "+");
    events(&mut rt);
    typed(&mut rt, "+");
    assert!(events(&mut rt).is_empty(), "already at the nearest");
    let before = rect(&rt, "net/task/sketches")[0];
    press_with(
        &mut rt,
        Key::Right,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(rect(&rt, "net/task/sketches")[0] < before);
    typed(&mut rt, "f");
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(width(&rt) <= full);
    click(&mut rt, "net/toolbar/zoom-in");
    click(&mut rt, "net/toolbar/zoom-in");
    events(&mut rt);
    // The wheel belongs to the page around until the focus is in the picture.
    let [x, y, ..] = rect(&rt, "net/surface");
    rt.wheel_event(WheelEvent::new(-60.0, 0.0).at(x + 300.0, y + 100.0));
    settle(&mut rt);
    assert!(events(&mut rt).is_empty());
    click(&mut rt, "net/task/sketches");
    events(&mut rt);
    let at = rect(&rt, "net/task/sketches")[0];
    rt.wheel_event(WheelEvent::new(-60.0, 0.0).at(x + 300.0, y + 100.0));
    settle(&mut rt);
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(rect(&rt, "net/task/sketches")[0] < at);
    // A drag to the right brings back what is left of the view; one event at its end.
    let at = rect(&rt, "net/task/sketches")[0];
    rt.pointer_down(x + 300.0, y + 300.0);
    rt.pointer_move(x + 340.0, y + 300.0);
    settle(&mut rt);
    assert!(events(&mut rt).is_empty());
    rt.pointer_up(x + 340.0, y + 300.0);
    settle(&mut rt);
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(rect(&rt, "net/task/sketches")[0] > at);
}

#[test]
fn tnw040_a_cancelled_drag_puts_the_view_back_and_reports_nothing() {
    let mut rt = run(app());
    focus(&mut rt);
    for _ in 0..2 {
        click(&mut rt, "net/toolbar/zoom-in");
    }
    events(&mut rt);
    let [x, y, ..] = rect(&rt, "net/surface");
    let at = rect(&rt, "net/task/sketches")[0];
    rt.pointer_down(x + 300.0, y + 300.0);
    rt.pointer_move(x + 200.0, y + 300.0);
    settle(&mut rt);
    assert!(rect(&rt, "net/task/sketches")[0] < at);
    press(&mut rt, Key::Escape);
    rt.pointer_up(x + 200.0, y + 300.0);
    settle(&mut rt);
    assert!(events(&mut rt).is_empty());
    assert_eq!(rect(&rt, "net/task/sketches")[0], at);
}

#[test]
fn tnw051_the_list_reaches_every_task_without_the_picture() {
    let mut rt = run(app());
    focus(&mut rt);
    typed(&mut rt, "l");
    assert_eq!(events(&mut rt), [NetworkEvent::ListChanged(true)]);
    let mut all = names(&rt, "list-item");
    assert_eq!(all.len(), 5);
    click(&mut rt, "net/list-more");
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    all.extend(names(&rt, "list-item"));
    assert_eq!(all.len(), 6);
    assert!(
        all.iter()
            .any(|n| n.starts_with("Release, milestone") && n.contains("predecessors: "))
    );
    click(&mut rt, "net/list/release");
    assert_eq!(events(&mut rt), [selected_task("release")]);
    click(&mut rt, "net/toolbar/list");
    assert_eq!(events(&mut rt), [NetworkEvent::ListChanged(false)]);
    for listed in [true, false] {
        typed(&mut rt, "l");
        assert_eq!(events(&mut rt), [NetworkEvent::ListChanged(listed)]);
    }
}

/// Whether the box of `key` is wholly inside the picture.
fn inside(rt: &Runtime<App>, key: &str) -> bool {
    let [x, y, w, h] = rect(rt, "net/graph");
    let [bx, by, bw, bh] = rect(rt, &format!("net/task/{key}"));
    bx >= x && by >= y && bx + bw <= x + w && by + bh <= y + h
}

/// Makes the page around the view another width.
fn widen(rt: &mut Runtime<App>, wide: f32) {
    rt.state.wide = wide;
    settle(rt);
}

#[test]
fn tnw026_a_new_view_is_fitted_and_follows_its_pane_until_the_user_moves_it() {
    let mut rt = run(app());
    let opened = rt.state.network.zoom();
    assert!((0.6..1.0).contains(&opened), "{opened}");
    for key in ["research", "release"] {
        assert!(inside(&rt, key), "{key}");
    }
    // A narrower and a wider pane are fitted anew, without an event.
    widen(&mut rt, 700.0);
    let narrow = rt.state.network.zoom();
    assert!(narrow <= opened);
    widen(&mut rt, 1000.0);
    assert_eq!(rt.state.network.zoom(), opened);
    assert!(events(&mut rt).is_empty());
    // A selection in view keeps it fitted; a zoom of the user ends that.
    click(&mut rt, "net/task/copy");
    widen(&mut rt, 700.0);
    assert_eq!(rt.state.network.zoom(), narrow);
    click(&mut rt, "net/toolbar/zoom-in");
    let chosen = rt.state.network.zoom();
    widen(&mut rt, 1000.0);
    assert_eq!(rt.state.network.zoom(), chosen);
}

#[test]
fn tnw026_a_small_network_is_not_drawn_above_full_size() {
    let mut app = app();
    app.network.set_plan(chain(2)).unwrap();
    let rt = run(app);
    assert_eq!(rt.state.network.zoom(), 1.0);
}

#[test]
fn tnw026_a_network_too_wide_to_read_opens_at_its_start_with_titles() {
    let mut app = app();
    app.network.set_plan(chain(40)).unwrap();
    let mut rt = run(app);
    assert_eq!(rt.state.network.zoom(), 0.6);
    assert!(inside(&rt, "t0"));
    assert!(rt.find("net/task/t30").is_none());
    // The host asks for all of it, without an event; the view then keeps it.
    assert!(rt.state.network.fit());
    settle(&mut rt);
    assert_eq!(rt.state.network.zoom(), 0.25);
    widen(&mut rt, 900.0);
    assert_eq!(rt.state.network.zoom(), 0.25);
    assert!(events(&mut rt).is_empty());
}

#[test]
fn tnw026_a_selection_out_of_view_and_a_pan_end_the_fitting() {
    let long = || {
        let mut app = app();
        app.network.set_plan(chain(40)).unwrap();
        app
    };
    let kept = |rt: &mut Runtime<App>, key: &str| {
        let at = rect(rt, &format!("net/task/{key}"))[0];
        widen(rt, 900.0);
        widen(rt, 1000.0);
        rect(rt, &format!("net/task/{key}"))[0] == at
    };
    // Selected before the first layout, and later.
    let mut early = long();
    assert!(early.network.go_to(&id("t30")));
    let mut rt = run(early);
    assert!(inside(&rt, "t30"));
    assert!(kept(&mut rt, "t30"));
    let mut rt = run(long());
    assert!(rt.state.network.go_to(&id("t30")));
    settle(&mut rt);
    assert!(kept(&mut rt, "t30"));
    let mut rt = run(long());
    let [x, y, ..] = rect(&rt, "net/graph");
    // A drag that is given up leaves the view fitted; one that moves it does not.
    rt.pointer_down(x + 500.0, y + 300.0);
    rt.pointer_move(x + 300.0, y + 300.0);
    settle(&mut rt);
    press(&mut rt, Key::Escape);
    rt.pointer_up(x + 300.0, y + 300.0);
    settle(&mut rt);
    assert!(inside(&rt, "t0"));
    rt.pointer_down(x + 500.0, y + 300.0);
    rt.pointer_move(x + 300.0, y + 300.0);
    rt.pointer_up(x + 300.0, y + 300.0);
    settle(&mut rt);
    assert_eq!(events(&mut rt), [NetworkEvent::ViewChanged]);
    assert!(kept(&mut rt, "t2"));
}

#[test]
fn tnw003_tnw025_a_large_network_builds_what_is_shown_and_keeps_its_plan_on_refusal() {
    let mut app = app();
    app.network.set_plan(chain(2_000)).unwrap();
    let refused = app.network.set_plan(chain(2_001));
    let limit = ModelError::LimitExceeded {
        limit: "network_tasks",
    };
    assert_eq!(refused, Err(limit));
    assert_eq!(app.network.plan().tasks().len(), 2_000);
    let mut rt = run(app);
    assert!(names(&rt, "list-box-option").len() < 12);
    assert!(rt.state.network.go_to(&id("t1500")));
    settle(&mut rt);
    assert!(rect(&rt, "net/task/t1500")[0] < SIZE.0 as f32);
}

#[test]
fn tnw052_loading_empty_and_failed_show_presets() {
    let mut rt = run(app());
    for data in [
        Loadable::Loading,
        Loadable::Empty,
        Loadable::Failed("no plan".to_owned()),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(names(&rt, "list-box-option").is_empty());
    }
    assert!(events(&mut rt).is_empty());
}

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
    // Without these nothing that scrolls is clipped.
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
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn pictures_of_the_network_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/task-network");
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        for name in ["plain", "selected", "link", "only", "list", "far", "near"] {
            let mut app = marked();
            (app.dark, app.short) = (dark, true);
            // A finished task is not critical.
            let mut marks = critical();
            marks.tasks.remove(&id("research"));
            marks.links.remove(&id("1"));
            app.network.set_critical(marks).unwrap();
            let mut rt = run(app);
            match name {
                "selected" => click(&mut rt, "net/task/copy"),
                "link" => {
                    click(&mut rt, "net/task/copy");
                    press(&mut rt, Key::Right);
                }
                "only" => click(&mut rt, "net/toolbar/only"),
                "list" => click(&mut rt, "net/toolbar/list"),
                "near" => (0..1).for_each(|_| click(&mut rt, "net/toolbar/zoom-in")),
                "far" => (0..3).for_each(|_| click(&mut rt, "net/toolbar/zoom-out")),
                _ => {}
            }
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let pixels = picture(&mut rt);
            let png = encode_png_rgba8(SIZE.0, SIZE.1, &pixels).unwrap();
            save(&folder, &format!("{name}-{theme}.png"), &png);
        }
    }
}
