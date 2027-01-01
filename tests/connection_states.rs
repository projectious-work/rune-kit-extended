//! Connection and session states (`connection-states@v1`), without a window. The host of these tests
//! holds all state (`CNS-001`); that the library reads no clock and opens no connection is the check
//! `no-ambient-access` of `cargo xtask`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    Conflict, ConflictChoice, ConflictEvent, ConflictList, ConflictVersion, ConnectionState,
    ConnectionStatus, PermissionNotice, SaveState, SaveStatus, SessionExpired,
};
use serde_json::Value;

const SIZE: (u32, u32) = (1120, 1240);

/// The host: what it passes to the components and what it got back.
struct App {
    kit: Kit,
    connection: ConnectionState,
    save: SaveState,
    conflicts: Vec<Conflict>,
    handlers: bool,
    log: Vec<String>,
}

fn conflict(id: &str, title: &str, mine: &str, theirs: &str) -> Conflict {
    let version = |value: &str, detail: &str| ConflictVersion {
        value: value.into(),
        detail: Some(detail.into()),
    };
    Conflict {
        id: Id::new(id),
        title: title.into(),
        mine: version(mine, "You, 09:14"),
        theirs: version(theirs, "Sam, 09:20"),
    }
}

fn app() -> App {
    App {
        kit: Kit::neutral(false),
        connection: ConnectionState::Offline,
        save: SaveState::Failed { count: 2 },
        conflicts: vec![
            conflict("date", "Delivery date", "12 May", "19 May"),
            conflict(
                "note",
                "Note",
                "Leave the parcel with the neighbor on the second floor, the bell does not work.",
                "Call before delivery.",
            ),
        ],
        handlers: true,
        log: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut connection = ConnectionStatus::new("connection", app.connection)
        .detail("The last answer came at 09:12.");
    let mut save = SaveStatus::new("save", app.save);
    let mut conflicts = ConflictList::new("conflicts", &app.conflicts);
    let mut session = SessionExpired::new("session").detail("Your changes are kept here.");
    if app.handlers {
        connection = connection.on_retry(|a: &mut App, _| a.log.push("reconnect".into()));
        save = save.on_retry(|a: &mut App, _| a.log.push("save".into()));
        conflicts = conflicts.on_decide(|a: &mut App, event: ConflictEvent, _| {
            let choice = match event.choice {
                ConflictChoice::KeepMine => "mine",
                ConflictChoice::TakeTheirs => "theirs",
            };
            a.log.push(format!("{} {choice}", event.id));
        });
        session = session.on_sign_in(|a: &mut App, _| a.log.push("sign in".into()));
    }
    let permission = PermissionNotice::new("permission", "Delete", "Only owners may delete.");
    col()
        .padding(16.0)
        .gap(8.0)
        .fill(app.kit.c.bg_base)
        .children([
            connection.build(&app.kit),
            save.build(&app.kit),
            conflicts.build(&app.kit),
            permission.build(&app.kit),
            session.build(&app.kit),
        ])
}

fn run(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (560.0, 760.0), Env::new(false, 1.0));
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

const SAVED: &str = "All changes saved";

#[test]
fn j1_only_offline_offers_another_try() {
    let mut rt = run(app());
    node(
        &mut rt,
        "status",
        "You are offline. The last answer came at 09:12.",
    );
    assert_eq!(pressed(&mut rt, "connection/retry"), ["reconnect"; 3]);
    for (state, name) in [
        (ConnectionState::Connecting, "Connecting"),
        (ConnectionState::Online, "Online"),
    ] {
        rt.state.connection = state;
        settle(&mut rt);
        node(
            &mut rt,
            "status",
            &format!("{name}. The last answer came at 09:12."),
        );
        assert!(!shown(&rt, "connection/retry"), "{name}");
    }
}

#[test]
fn j2_what_is_not_saved_is_never_shown_as_saved() {
    let mut rt = run(app());
    node(&mut rt, "alert", "Changes not saved: 2");
    assert_eq!(pressed(&mut rt, "save/retry"), ["save"; 3]);
    for (state, name) in [
        (SaveState::Saving { count: 3 }, "Saving changes: 3"),
        (
            SaveState::Waiting { count: 0 },
            "Changes waiting to be saved: 0",
        ),
        (SaveState::Saved, SAVED),
    ] {
        rt.state.save = state;
        settle(&mut rt);
        node(&mut rt, "status", name);
        assert!(!shown(&rt, "save/retry"), "{name}");
        let tree = format!("{:?}", nodes(&mut rt));
        assert_eq!(tree.contains(SAVED), state == SaveState::Saved, "{name}");
    }
}

#[test]
fn j3_both_sides_show_and_only_the_host_removes_a_conflict() {
    let mut rt = run(app());
    node(&mut rt, "status", "Changes in conflict: 2");
    let tree = format!("{:?}", nodes(&mut rt));
    for text in ["12 May", "19 May", "You, 09:14", "Sam, 09:20"] {
        assert!(tree.contains(text), "{text}");
    }
    let mine = rt.find("conflicts/conflict/date/mine").unwrap();
    let theirs = rt.find("conflicts/conflict/date/theirs").unwrap();
    assert!(
        mine.0 < theirs.0 && (mine.1 - theirs.1).abs() < 1.0,
        "side by side"
    );
    node(&mut rt, "button", "Keep mine: Delivery date");
    node(&mut rt, "button", "Take theirs: Note");
    assert_eq!(
        pressed(&mut rt, "conflicts/conflict/date/mine"),
        ["date mine"; 3]
    );
    assert_eq!(
        pressed(&mut rt, "conflicts/conflict/note/theirs"),
        ["note theirs"; 3]
    );
    assert!(
        shown(&rt, "conflicts/conflict/date/mine") && shown(&rt, "conflicts/conflict/note/mine")
    );
    rt.state.conflicts.clear();
    settle(&mut rt);
    assert!(!shown(&rt, "conflicts/count") && !shown(&rt, "conflicts/conflict/date/mine"));
    let tree = format!("{:?}", nodes(&mut rt));
    assert!(!tree.contains("in conflict"), "{tree}");
}

#[test]
fn j4_refusal_and_expired_session() {
    let mut rt = run(app());
    node(
        &mut rt,
        "status",
        "Delete is not available. Only owners may delete.",
    );
    node(
        &mut rt,
        "alert",
        "Your session has expired. Your changes are kept here.",
    );
    assert_eq!(pressed(&mut rt, "session/sign-in"), ["sign in"; 3]);
}

#[test]
fn cns005_without_handlers_the_buttons_are_disabled() {
    let mut rt = run(App {
        handlers: false,
        ..app()
    });
    for name in [
        "Sign in",
        "Keep mine: Delivery date",
        "Take theirs: Delivery date",
    ] {
        assert!(disabled(&node(&mut rt, "button", name)), "{name}");
    }
    let all = nodes(&mut rt);
    let retries: Vec<_> = all.iter().filter(|n| n["name"] == "Try again").collect();
    assert_eq!(retries.len(), 2);
    assert!(retries.iter().all(|n| disabled(n)));
}

#[test]
fn j5_every_text_can_be_replaced() {
    let x = |name: &str| format!("ü-{name}");
    let german = Messages {
        connection_online: x("online"),
        connection_connecting: x("connecting"),
        connection_offline: x("offline"),
        save_saved: x("saved"),
        save_saving: x("saving {count}"),
        save_waiting: x("waiting {count}"),
        save_failed: x("failed {count}"),
        retry: x("retry"),
        conflicts: x("conflicts {count}"),
        conflict_mine: x("mine"),
        conflict_theirs: x("theirs"),
        conflict_keep_mine: x("keep"),
        conflict_take_theirs: x("take"),
        conflict_decision: "{title}: {decision}".into(),
        permission_denied: x("denied {action}"),
        session_expired: x("expired"),
        sign_in: x("sign in"),
        ..Messages::default()
    };
    let english = Messages::derive(&Kit::neutral(false));
    let mut host = app();
    host.kit = host.kit.with_ext(german);
    let mut rt = run(host);
    node(&mut rt, "button", "Delivery date: ü-keep");
    let mut trees = String::new();
    for (connection, save) in [
        (ConnectionState::Online, SaveState::Saved),
        (ConnectionState::Connecting, SaveState::Saving { count: 1 }),
        (ConnectionState::Offline, SaveState::Waiting { count: 1 }),
        (ConnectionState::Offline, SaveState::Failed { count: 1 }),
    ] {
        rt.state.connection = connection;
        rt.state.save = save;
        settle(&mut rt);
        trees.push_str(&format!("{:?}", nodes(&mut rt)));
    }
    for text in [
        english.connection_online,
        english.connection_connecting,
        english.connection_offline,
        english.save_saved,
        english.retry,
        english.conflict_mine,
        english.conflict_theirs,
        english.conflict_keep_mine,
        english.conflict_take_theirs,
        english.session_expired,
        english.sign_in,
        "Saving changes".into(),
        "waiting to be saved".into(),
        "not saved".into(),
        "in conflict".into(),
        "not available".into(),
    ] {
        assert!(!trees.contains(&text), "{text} remains");
    }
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

/// Which pixels of the sign before the text of a notice are drawn, without their colors.
fn sign(rt: &mut Runtime<App>, notice: &str) -> Vec<bool> {
    let all = rt.elements();
    let top = all
        .iter()
        .find(|e| e.key.as_deref() == Some(notice))
        .unwrap();
    let found = all
        .iter()
        .filter(|e| e.path.starts_with(&top.path) && e.path != top.path)
        .find(|e| (e.rect[2] - e.rect[3]).abs() < 0.1)
        .unwrap();
    let [x, y, w, h] = found.rect.map(|v| (v * 2.0).round() as usize);
    let pixels = picture(rt);
    let at = |x: usize, y: usize| {
        let i = (y * SIZE.0 as usize + x) * 4;
        &pixels[i..i + 3]
    };
    let ground = at(x - 2, y).to_vec();
    (y..y + h)
        .flat_map(|y| (x..x + w).map(move |x| (x, y)))
        .map(|(x, y)| at(x, y) != ground)
        .collect()
}

#[test]
fn cns003_the_signs_of_the_states_differ_in_shape() {
    let drawn = |connection, save| {
        let app = App {
            connection,
            save,
            ..app()
        };
        let mut rt = Runtime::new(app, view, (560.0, 760.0), Env::new(false, 2.0));
        settle(&mut rt);
        rt
    };
    let connections = [
        ConnectionState::Online,
        ConnectionState::Connecting,
        ConnectionState::Offline,
    ]
    .map(|state| sign(&mut drawn(state, SaveState::Saved), "connection"));
    let saves = [
        SaveState::Saved,
        SaveState::Saving { count: 1 },
        SaveState::Waiting { count: 1 },
        SaveState::Failed { count: 1 },
    ]
    .map(|state| sign(&mut drawn(ConnectionState::Online, state), "save"));
    for signs in [&connections[..], &saves[..]] {
        for (i, one) in signs.iter().enumerate() {
            assert!(one.iter().any(|on| *on), "sign {i} is drawn");
            for other in &signs[..i] {
                let differs = one.iter().zip(other).filter(|(a, b)| a != b).count();
                assert!(
                    differs > one.len() / 20,
                    "sign {i}: {differs} of {}",
                    one.len()
                );
            }
        }
    }
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_states_are_drawn_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/connection-states");
    let quiet = |dark| App {
        connection: ConnectionState::Connecting,
        save: SaveState::Waiting { count: 3 },
        conflicts: Vec::new(),
        handlers: false,
        kit: Kit::neutral(dark),
        ..app()
    };
    let loud = |dark| App {
        kit: Kit::neutral(dark),
        ..app()
    };
    for (mode, dark) in [("light", false), ("dark", true)] {
        for (name, state) in [("problems", loud(dark)), ("waiting", quiet(dark))] {
            let mut rt = Runtime::new(state, view, (560.0, 760.0), Env::new(dark, 2.0));
            for _ in 0..40 {
                rt.frame(1.0 / 60.0);
            }
            let png =
                rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &picture(&mut rt));
            save(&folder, &format!("{name}-{mode}.png"), &png.unwrap());
        }
    }
}

#[test]
fn a_conflict_may_have_any_identity() {
    let mut app = app();
    app.conflicts[0].id = Id::new("count");
    app.conflicts[1].id = Id::new("count/mine");
    let rt = run(app);
    let keys = rt.elements().into_iter().filter_map(|e| e.key);
    let mut seen = std::collections::BTreeSet::new();
    let twice: Vec<_> = keys
        .filter(|k| k.starts_with("conflicts/") && !seen.insert(k.clone()))
        .collect();
    assert_eq!(twice, Vec::<String>::new());
}
