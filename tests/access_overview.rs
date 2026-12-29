//! The overview of accesses (`access-overview@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{Access, AccessList, AccessState, AccessSummary};
use serde_json::Value;

const SIZE: (u32, u32) = (1120, 1240);

/// The host: what it passes to the components and what it got back.
struct App {
    kit: Kit,
    accesses: Vec<Access>,
    handlers: bool,
    log: Vec<String>,
}

fn access(id: &str, kind: &str, name: &str, allows: &str, state: AccessState) -> Access {
    Access {
        id: Id::new(id),
        kind: kind.into(),
        name: name.into(),
        allows: allows.into(),
        state,
        detail: None,
    }
}

fn app() -> App {
    let mut files = access(
        "files",
        "Folder",
        "Project files",
        "Read and change all files in it",
        AccessState::Active,
    );
    files.detail = Some("Since 09:12".into());
    App {
        kit: Kit::neutral(false),
        accesses: vec![
            files,
            access(
                "helper",
                "Agent",
                "Release helper",
                "Start builds",
                AccessState::Active,
            ),
            access(
                "mail",
                "Service",
                "Mail",
                "Send messages in your name",
                AccessState::Remembered,
            ),
            access(
                "calendar",
                "Service",
                "Calendar",
                "Read your appointments",
                AccessState::Missing,
            ),
        ],
        handlers: true,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut list = AccessList::new("access", &app.accesses);
    let mut summary = AccessSummary::new("summary", &app.accesses);
    if app.handlers {
        list = list.on_end(|a: &mut App, id: Id, _| a.log.push(format!("end {id}")));
        summary = summary.on_open(|a: &mut App, _| a.log.push("open".into()));
    }
    col()
        .padding(16.0)
        .gap(8.0)
        .fill(app.kit.c.bg_base)
        .children([summary.build(&app.kit), list.build(&app.kit)])
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (560.0, 620.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// Draws the state again, also after the test changed it.
fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

/// Presses the button by pointer, then by both keys, and gives what the host got.
fn pressed(rt: &mut Runtime<App>, key: &str) -> Vec<String> {
    click(rt, key);
    press(rt, Key::Enter);
    press(rt, Key::Text(" ".into()));
    log(rt)
}

fn log(rt: &mut Runtime<App>) -> Vec<String> {
    std::mem::take(&mut rt.state.log)
}

/// Every node of the accessibility tree.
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

fn find(rt: &mut Runtime<App>, role: &str, name: &str) -> Option<Value> {
    let all = nodes(rt);
    all.into_iter()
        .find(|n| n["role"] == role && n["name"] == name)
}

fn node(rt: &mut Runtime<App>, role: &str, name: &str) -> Value {
    let found = find(rt, role, name);
    found.unwrap_or_else(|| panic!("{role} {name} in {:#?}", nodes(rt)))
}

fn disabled(node: &Value) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == "disabled"))
}

fn shown(rt: &Runtime<App>, key: &str) -> bool {
    rt.find(key).is_some()
}

/// The buttons that end an access, by name.
fn end_buttons(rt: &mut Runtime<App>) -> Vec<String> {
    nodes(rt)
        .iter()
        .filter(|n| n["role"] == "button")
        .filter_map(|n| n["name"].as_str())
        .filter(|name| name.starts_with("End access"))
        .map(String::from)
        .collect()
}

#[test]
fn j1_every_access_shows_kind_name_rights_and_state_in_the_order_of_the_host() {
    let mut host = app();
    host.accesses[1].state = AccessState::Ending;
    let mut rt = run(host);
    node(&mut rt, "list", "Accesses");
    node(&mut rt, "status", "Active accesses: 2");
    let tree = format!("{:?}", nodes(&mut rt));
    let mut last = 0.0;
    for (id, name, allows) in [
        (
            "files",
            "Project files. Folder, active",
            "Read and change all files in it",
        ),
        ("helper", "Release helper. Agent, ending", "Start builds"),
        (
            "mail",
            "Mail. Service, remembered",
            "Send messages in your name",
        ),
        (
            "calendar",
            "Calendar. Service, missing",
            "Read your appointments",
        ),
    ] {
        node(&mut rt, "list-item", name);
        assert!(tree.contains(allows), "{allows}");
        let y = rt.find(&format!("access/access/{id}")).unwrap().1;
        assert!(y > last, "{id} follows");
        last = y;
    }
    assert!(tree.contains("Since 09:12"));
}

#[test]
fn j2_only_the_host_ends_an_access() {
    let mut rt = run(app());
    assert_eq!(
        end_buttons(&mut rt),
        [
            "End access: Project files, Folder",
            "End access: Release helper, Agent"
        ]
    );
    assert_eq!(
        pressed(&mut rt, "access/access/files/end"),
        ["end files"; 3]
    );
    node(&mut rt, "list-item", "Project files. Folder, active");

    rt.state.accesses[0].state = AccessState::Ending;
    settle(&mut rt);
    node(&mut rt, "list-item", "Project files. Folder, ending");
    // It can still be used, so it still counts.
    node(&mut rt, "status", "Active accesses: 2");
    assert!(disabled(&node(
        &mut rt,
        "button",
        "End access: Project files, Folder"
    )));
    assert!(pressed(&mut rt, "access/access/files/end").is_empty());

    // Ending failed: the host says so, and the user can try again.
    rt.state.accesses[0].state = AccessState::Active;
    rt.state.accesses[0].detail = Some("Still in use by a build".into());
    settle(&mut rt);
    assert!(format!("{:?}", nodes(&mut rt)).contains("Still in use by a build"));
    assert_eq!(
        pressed(&mut rt, "access/access/files/end"),
        ["end files"; 3]
    );

    rt.state.accesses[0].state = AccessState::Remembered;
    settle(&mut rt);
    node(&mut rt, "status", "Active accesses: 1");
    assert_eq!(end_buttons(&mut rt), ["End access: Release helper, Agent"]);
}

#[test]
fn j3_the_summary_names_the_active_accesses_only() {
    let mut rt = run(app());
    node(
        &mut rt,
        "status",
        "Active accesses: 2. Project files, Release helper",
    );
    assert_eq!(pressed(&mut rt, "summary/show"), ["open"; 3]);
    rt.state.accesses[0].name = "A very long name ".repeat(12);
    settle(&mut rt);
    let show = rt.find("summary/show").unwrap();
    assert!(show.0 < 544.0, "the button stays inside: {show:?}");
    let all = rt.state.accesses[0].name.clone();
    let name = format!("Active accesses: 2. {all}, Release helper");
    node(&mut rt, "status", &name);
    rt.state.accesses.retain(|a| !a.state.is_active());
    settle(&mut rt);
    let all = nodes(&mut rt);
    let none = all
        .iter()
        .filter(|n| n["name"] == "Active accesses: 0")
        .count();
    assert!(none >= 2, "list and summary: {all:#?}");
}

#[test]
fn j4_an_application_without_accesses_says_so() {
    let mut rt = run(App {
        accesses: Vec::new(),
        ..app()
    });
    node(&mut rt, "status", "Active accesses: 0");
    let tree = format!("{:?}", nodes(&mut rt));
    assert!(tree.contains("This application has asked for no access"));
    assert!(find(&mut rt, "list", "Accesses").is_none());
}

#[test]
fn acc005_without_handlers_nothing_can_be_pressed() {
    let mut rt = run(App {
        handlers: false,
        ..app()
    });
    assert!(disabled(&node(
        &mut rt,
        "button",
        "End access: Project files, Folder"
    )));
    assert!(!shown(&rt, "summary/show"));
}

#[test]
fn j5_every_text_can_be_replaced() {
    let x = |name: &str| format!("ü-{name}");
    let german = Messages {
        access_list: x("list"),
        access_count: x("count {count}"),
        access_none: x("none"),
        access_active: x("in use"),
        access_ending: x("stopping"),
        access_remembered: x("kept"),
        access_missing: x("absent"),
        access_facts: "{state}: {kind}".into(),
        access_end: x("stop"),
        access_end_name: "{name} ({kind}): {end}".into(),
        access_show: x("show"),
        ..Messages::default()
    };
    let english = Messages::derive(&Kit::neutral(false));
    let mut host = app();
    host.kit = host.kit.with_ext(german);
    host.accesses[1].state = AccessState::Ending;
    let mut rt = run(host);
    node(&mut rt, "button", "Project files (Folder): ü-stop");
    node(&mut rt, "list-item", "Mail. ü-kept: Service");
    let mut trees = format!("{:?}", nodes(&mut rt));
    rt.state.accesses.clear();
    settle(&mut rt);
    trees.push_str(&format!("{:?}", nodes(&mut rt)));
    for text in [
        english.access_list,
        english.access_none,
        english.access_active,
        english.access_ending,
        english.access_remembered,
        english.access_missing,
        english.access_end,
        english.access_show,
    ] {
        assert!(!trees.contains(&format!("\"{text}\"")), "{text} remains");
        assert!(!trees.contains(&format!(", {text}")), "{text} remains");
    }
}

#[test]
fn acc007_no_name_or_identity_can_pose_as_another_part() {
    let mut app = app();
    app.accesses[0].id = Id::new("helper/end");
    app.accesses[0].name = "{kind} {end}".into();
    let mut rt = run(app);
    node(&mut rt, "button", "End access: {kind} {end}, Folder");
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let mut seen = std::collections::BTreeSet::new();
    let twice: Vec<_> = keys
        .filter(|k| k.starts_with("access/") && !seen.insert(k.clone()))
        .collect();
    assert_eq!(twice, Vec::<String>::new());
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
fn the_overview_is_drawn_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/access-overview");
    for (mode, dark) in [("light", false), ("dark", true)] {
        let mut state = App {
            kit: Kit::neutral(dark),
            ..app()
        };
        state.accesses[1].state = AccessState::Ending;
        let mut rt = Runtime::new(state, view, (560.0, 620.0), Env::new(dark, 2.0));
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
        let png =
            rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &picture(&mut rt));
        save(&folder, &format!("list-{mode}.png"), &png.unwrap());
    }
}
