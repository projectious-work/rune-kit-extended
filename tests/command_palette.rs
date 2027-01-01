//! The command palette (`command-palette@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::{Button, Kit, KitExt};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState,
};
use serde_json::Value;

const SIZE: (u32, u32) = (900, 640);

struct App {
    kit: Kit,
    palette: CommandPaletteState,
    commands: Vec<Command>,
    events: Vec<CommandPaletteEvent>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let trigger = Button::new("Commands")
        .press_on_return(true)
        .on_press(|a: &mut App| a.palette.open())
        .build(&app.kit)
        .key("trigger");
    let mut layer = Vec::new();
    CommandPalette::new(
        |a: &App| &a.palette,
        |a: &mut App| &mut a.palette,
        |a: &App| &a.commands,
    )
    .on_event(|a: &mut App, event, _| a.events.push(event))
    .build(app, &app.kit, &mut layer);
    col()
        .w_full()
        .h_full()
        .fill(app.kit.c.bg_base)
        .child(col().padding(16.0).child(trigger))
        .children(layer)
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("new", "New file")
            .group("File")
            .shortcut(["Ctrl", "N"]),
        Command::new("publish", "Publish")
            .group("File")
            .disabled("Save the file first"),
        Command::new("theme", "Change theme")
            .group("View")
            .keywords(["dark", "light"]),
        Command::new("cafe", "Öffnen: Café").group("File"),
    ]
}

fn app() -> App {
    App {
        kit: Kit::neutral(false),
        palette: CommandPaletteState::new("cmd"),
        commands: commands(),
        events: Vec::new(),
    }
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

/// The host with the palette opened from its button, so that the button had the focus.
fn opened(app: App) -> Runtime<App> {
    let mut rt = Runtime::new(app, view, (900.0, 640.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt.click("trigger");
    settle(&mut rt);
    rt
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for c in text.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

fn run_of(id: &str) -> CommandPaletteEvent {
    CommandPaletteEvent::Run(Id::new(id))
}

fn events(rt: &mut Runtime<App>) -> Vec<CommandPaletteEvent> {
    std::mem::take(&mut rt.state.events)
}

fn shown(rt: &Runtime<App>, key: &str) -> bool {
    rt.find(key).is_some()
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

fn node(rt: &mut Runtime<App>, role: &str, name: &str) -> Value {
    let all = nodes(rt);
    let found = all.iter().find(|n| n["role"] == role && n["name"] == name);
    found
        .unwrap_or_else(|| panic!("{role} {name} in {all:#?}"))
        .clone()
}

fn has_state(node: &Value, state: &str) -> bool {
    node["states"]
        .as_array()
        .is_some_and(|all| all.iter().any(|s| s == state))
}

fn chosen(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt);
    let found = all
        .iter()
        .find(|n| n["role"] == "list-box-option" && has_state(n, "selected"));
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap().to_string())
}

/// `CMD-001`, `CMD-003` to `CMD-005`, `CMD-021`.
#[test]
fn j1_find_and_run_by_keyboard() {
    let mut rt = opened(app());
    assert_eq!(rt.presented_focus_key(), Some("input"));
    node(&mut rt, "dialog", "Command palette");
    write(&mut rt, "cafe");
    assert_eq!(rt.state.palette.query(), "cafe");
    assert_eq!(chosen(&mut rt), "Öffnen: Café");
    press(&mut rt, Key::Enter);
    assert_eq!(events(&mut rt), [run_of("cafe")]);
    assert!(!rt.state.palette.is_open() && !shown(&rt, "cmd/search"));
    assert_eq!(rt.presented_focus_key(), Some("trigger"));
    // Opening again starts with an empty search.
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.palette.query(), "");
    assert_eq!(chosen(&mut rt), "New file");
}

/// `CMD-004`, `CMD-005`, `CMD-021`.
#[test]
fn j1_the_keys_choose_and_the_pointer_runs() {
    let mut rt = opened(app());
    let mut seen = vec![chosen(&mut rt)];
    for key in [Key::Up, Key::Down, Key::End, Key::Down, Key::Up, Key::Home] {
        press(&mut rt, key);
        seen.push(chosen(&mut rt));
    }
    assert_eq!(
        seen,
        [
            "New file",
            "New file",
            "Publish",
            "Öffnen: Café",
            "Öffnen: Café",
            "Change theme",
            "New file",
        ]
    );
    assert_eq!(rt.presented_focus_key(), Some("input"));
    rt.click("cmd/command/theme");
    settle(&mut rt);
    assert_eq!(events(&mut rt), [run_of("theme")]);
    assert_eq!(rt.presented_focus_key(), Some("trigger"));
}

/// `CMD-022`.
#[test]
fn j2_a_disabled_command_says_why_and_does_not_run() {
    let mut rt = opened(app());
    press(&mut rt, Key::Down);
    let publish = node(&mut rt, "list-box-option", "Publish");
    assert!(has_state(&publish, "disabled") && has_state(&publish, "selected"));
    assert_eq!(publish["description"], "Save the file first");
    press(&mut rt, Key::Enter);
    rt.click("cmd/command/publish");
    settle(&mut rt);
    assert!(events(&mut rt).is_empty() && rt.state.palette.is_open());
    assert_eq!(
        node(&mut rt, "list-box-option", "New file")["description"],
        "Ctrl+N"
    );
}

#[test]
fn cmd023_the_keys_of_a_command_are_shown_and_not_handled() {
    let mut rt = opened(app());
    let shown: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("cmd%2Fcommand%2Fnew"))
        .filter_map(|e| e.text)
        .collect();
    assert!(shown.iter().any(|t| t == "N"), "{shown:?}");
    for mods in [
        Mods {
            ctrl: true,
            ..Mods::default()
        },
        Mods {
            cmd: true,
            ..Mods::default()
        },
    ] {
        rt.key(KeyEvent {
            key: Key::Text("n".into()),
            mods,
        });
        settle(&mut rt);
    }
    assert!(events(&mut rt).is_empty() && rt.state.palette.is_open());
}

#[test]
fn cmd024_the_field_names_the_chosen_option_of_the_list() {
    let mut rt = opened(app());
    for place in 0..2 {
        let all = nodes(&mut rt);
        let options: Vec<_> = all
            .iter()
            .filter(|n| n["role"] == "list-box-option")
            .collect();
        assert_eq!(options.len(), 4);
        for (i, option) in options.iter().enumerate() {
            assert_eq!(option["position"], i + 1, "{option:#?}");
        }
        assert_eq!(node(&mut rt, "list-box", "Commands")["setSize"], 4);
        let field = node(&mut rt, "text-input", "Search commands");
        assert_eq!(field["activeDescendant"], options[place]["key"]);
        press(&mut rt, Key::Down);
    }
}

/// `CMD-012`.
#[test]
fn j3_nothing_found_and_nothing_there() {
    let mut rt = opened(app());
    write(&mut rt, "zebra");
    assert!(shown(&rt, "cmd/empty") && !shown(&rt, "cmd/list"));
    node(&mut rt, "status", "No results");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(events(&mut rt).is_empty() && rt.state.palette.is_open());
    let mut none = app();
    none.commands.clear();
    let mut rt = opened(none);
    node(&mut rt, "status", "Nothing here yet");
}

#[test]
fn cmd025_a_search_announces_the_number_of_matches() {
    let mut rt = opened(app());
    let _ = rt.take_announcements();
    let said = |rt: &mut Runtime<App>, text: &str| {
        write(rt, text);
        let all = rt.take_announcements();
        all.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    let template = Messages::default().command_count;
    let count = |n: &str| template.replace("{count}", n);
    assert!(said(&mut rt, "theme").contains(&count("1")));
    assert!(said(&mut rt, "zebra").contains(&count("0")));
}

/// `CMD-030`.
#[test]
fn j4_only_the_rows_in_view_are_built() {
    let mut many = app();
    many.commands = (0..5000)
        .map(|i| Command::new(format!("c{i}"), format!("Command {i}")))
        .collect();
    let mut rt = opened(many);
    let built = |rt: &mut Runtime<App>| {
        let all = nodes(rt);
        all.iter()
            .filter(|n| n["role"] == "list-box-option")
            .count()
    };
    assert!(shown(&rt, "cmd/command/c0") && !shown(&rt, "cmd/command/c4999"));
    let first = built(&mut rt);
    assert!((1..60).contains(&first), "{first}");
    press(&mut rt, Key::End);
    assert!(shown(&rt, "cmd/command/c4999"), "the last one is in view");
    assert_eq!(chosen(&mut rt), "Command 4999");
    assert!(built(&mut rt) < 60);
    press(&mut rt, Key::Home);
    assert!(shown(&rt, "cmd/command/c0"));
    for _ in 0..15 {
        press(&mut rt, Key::Down);
    }
    assert!(shown(&rt, "cmd/command/c15"));
    write(&mut rt, "4321");
    assert_eq!(chosen(&mut rt), "Command 4321");
}

/// `CMD-004`, `CMD-006`.
#[test]
fn j5_escape_and_a_press_outside_close_and_return_the_focus() {
    let mut rt = opened(app());
    write(&mut rt, "new");
    press(&mut rt, Key::Escape);
    assert_eq!(events(&mut rt), [CommandPaletteEvent::Closed]);
    assert!(!shown(&rt, "cmd/search"));
    assert_eq!(rt.presented_focus_key(), Some("trigger"));
    press(&mut rt, Key::Enter);
    rt.pointer_down(8.0, 600.0);
    rt.pointer_up(8.0, 600.0);
    settle(&mut rt);
    assert_eq!(events(&mut rt), [CommandPaletteEvent::Closed]);
    assert!(!rt.state.palette.is_open());
    assert_eq!(rt.presented_focus_key(), Some("trigger"));
}

/// `CMD-031`; the check `no-literal-color` of `cargo xtask` covers its colors.
#[test]
fn j6_every_text_can_be_replaced() {
    let mut german = app();
    german.kit = german.kit.with_ext(Messages {
        command_palette: "Befehle".into(),
        command_search: "Befehl suchen".into(),
        command_list: "Liste".into(),
        command_count: "Gefunden: {count}".into(),
        no_results: "Kein Treffer".into(),
        empty: "Noch leer".into(),
        ..Messages::default()
    });
    let mut rt = opened(german);
    node(&mut rt, "dialog", "Befehle");
    node(&mut rt, "list-box", "Liste");
    let mut tree = format!("{:?}", nodes(&mut rt));
    let _ = rt.take_announcements();
    write(&mut rt, "zz");
    let said = rt.take_announcements();
    assert!(!said.is_empty());
    assert!(
        said.iter().all(|(text, _)| text == "Gefunden: 0"),
        "{said:?}"
    );
    node(&mut rt, "status", "Kein Treffer");
    tree += &format!("{:?}", nodes(&mut rt));
    rt.state.commands.clear();
    settle(&mut rt);
    node(&mut rt, "status", "Noch leer");
    tree += &format!("{:?}", nodes(&mut rt));
    let english = Messages::derive(&Kit::neutral(false));
    for text in [
        english.command_palette,
        english.command_search,
        english.command_list,
        english.no_results,
        english.empty,
    ] {
        assert!(!tree.contains(&format!("\"{text}\"")), "{text} remains");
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

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn the_palette_is_drawn_in_light_and_dark() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/command-palette");
    for (name, dark) in [("light", false), ("dark", true)] {
        for (state, query) in [("list", ""), ("empty", "zebra")] {
            let mut host = app();
            host.kit = Kit::neutral(dark);
            let mut rt = opened(host);
            press(&mut rt, Key::Down);
            write(&mut rt, query);
            let png =
                rune_kit_extended::rune::image::encode_png_rgba8(SIZE.0, SIZE.1, &picture(&mut rt));
            save(&folder, &format!("{state}-{name}.png"), &png.unwrap());
        }
    }
}
