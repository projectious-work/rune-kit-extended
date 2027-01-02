//! `command-palette@v1` (`CMD-001` to `CMD-031`) and its journeys J1 to J6.

use rune_kit_extended::rune::{Cx, El, Key, Runtime, Tx, col};
use rune_kit_extended::rune_kit::{Button, Kit};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::patterns::{
    Command, CommandPalette, CommandPaletteEvent, CommandPaletteState, StatePanel, rank,
};

use crate::common::{
    Picture, bounds, click_at, drawn, focus_in, has_state, is_there, keyed, light, like, middle,
    mods, of_role, only_replaced, page, presses, replaced, said, says, told, window, words,
};
use crate::support::{click, press, press_with, rect, settle, type_text};

struct App {
    state: CommandPaletteState,
    commands: Vec<Command>,
    events: Vec<CommandPaletteEvent>,
    kit: Kit,
}

fn commands() -> Vec<Command> {
    vec![
        Command::new("open", "Open file")
            .group("File")
            .shortcut(["Ctrl", "O"]),
        Command::new("close", "Close window").group("View"),
        Command::new("print", "Print")
            .group("File")
            .disabled("No printer is set up"),
        Command::new("cafe", "Café finder").keywords(["espresso", "drink"]),
        Command::new("reopen", "Reopen closed tab").group("View"),
    ]
}

impl App {
    fn new(commands: Vec<Command>) -> Self {
        Self {
            state: CommandPaletteState::new("cp"),
            commands,
            events: Vec::new(),
            kit: light(),
        }
    }

    fn runs(&self) -> Vec<&str> {
        let all = self.events.iter().filter_map(|event| match event {
            CommandPaletteEvent::Run(id) => Some(id.as_str()),
            _ => None,
        });
        all.collect()
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    CommandPalette::new(
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
        |app: &App| &app.commands,
    )
    .on_event(|app: &mut App, event, _| app.events.push(event))
    .build(app, &app.kit, &mut layer);
    let button = Button::new("Commands").build(&app.kit);
    let other = Button::new("Other").build(&app.kit);
    let body = col().child(other.key("other")).child(
        button
            .key("opener")
            .on_press(|app: &mut App, _: &mut Tx| app.state.open()),
    );
    page(body, layer)
}

const SIZE: (f32, f32) = (900.0, 700.0);

fn show(app: App) -> Runtime<App> {
    window(app, view, SIZE)
}

/// Opens the palette from its button, which has the focus then.
fn open(app: App) -> Runtime<App> {
    let mut rt = show(app);
    crate::common::tab_into(&mut rt, "opener");
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_open());
    rt
}

/// The identity of the command that the search field names as its active one.
fn active(rt: &mut Runtime<App>) -> String {
    let node = keyed(rt, "cp/search");
    let named = words(&node["activeDescendant"]);
    assert!(!named.is_empty(), "no active descendant: {node}");
    named.rsplit("cp/command/").next().unwrap().to_owned()
}

fn listed(rt: &mut Runtime<App>, all: &[&str]) -> Vec<String> {
    let mut rows: Vec<_> = all
        .iter()
        .filter(|id| is_there(rt, &format!("cp/command/{id}")))
        .map(|id| (rect(rt, &format!("cp/command/{id}"))[1], (*id).to_owned()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, id)| id).collect()
}

const IDS: [&str; 5] = ["open", "close", "print", "cafe", "reopen"];

/// `CMD-001`: closed it draws nothing; open it is a modal dialog with a name.
#[test]
fn cmd001_it_is_a_modal_dialog() {
    let mut rt = show(App::new(commands()));
    assert!(!is_there(&rt, "cp") && !is_there(&rt, "cp/search"));
    assert!(!says(&mut rt, "Close window"));
    let mut rt = open(App::new(commands()));
    let node = of_role(&mut rt, "dialog");
    assert!(has_state(&node, "modal") || node["modal"] == true, "{node}");
    assert_eq!(node["name"], Messages::default().command_palette.as_str());
    // What lies below does not get a press.
    let before = rt.state.events.len();
    crate::common::tab_into(&mut rt, "cp");
    assert!(!focus_in(&rt, "other") && rt.state.events.len() == before);
}

/// `CMD-002`: of two commands with one identity only the first is listed.
#[test]
fn cmd002_an_identity_is_listed_once() {
    let twice = vec![
        Command::new("a", "First one"),
        Command::new("b", "Between"),
        Command::new("a", "Second one"),
    ];
    assert_eq!(rank(&twice, ""), [0, 1]);
    assert!(!rank(&twice, "second").contains(&0));
    let mut rt = open(App::new(twice));
    assert!(says(&mut rt, "First one") && !says(&mut rt, "Second one"));
}

/// `CMD-003`: opening empties the search, chooses the first command and focuses the search.
#[test]
fn cmd003_opening_starts_anew() {
    let mut rt = open(App::new(commands()));
    assert!(focus_in(&rt, "cp/search"));
    type_text(&mut rt, "c");
    press(&mut rt, Key::End);
    assert_eq!(rt.state.state.query(), "c");
    assert!(rt.state.state.active() > 0);
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_open());
    assert_eq!((rt.state.state.query(), rt.state.state.active()), ("", 0));
    assert!(focus_in(&rt, "cp/search"));
    assert_eq!(active(&mut rt), "open");
}

/// `CMD-004`, `CMD-005`, `CMD-010`, J1: found without an accent, chosen with the arrows, run.
#[test]
fn cmd005_j1_find_and_run() {
    let mut rt = open(App::new(commands()));
    type_text(&mut rt, "cafe");
    assert_eq!(listed(&mut rt, &IDS), ["cafe"]);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.runs(), ["cafe"]);
    assert_eq!(rt.state.events.len(), 1, "one event");
    assert!(!rt.state.state.is_open() && focus_in(&rt, "opener"));
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "close");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    // "Close window" starts with it, a word of "Reopen closed tab" does.
    assert_eq!(rt.state.runs(), ["cafe", "reopen"]);
}

/// `CMD-004`, `CMD-006`, J5: Escape, a press outside and the host close it; the focus returns.
#[test]
fn cmd006_j5_leave() {
    for way in 0..3 {
        let mut rt = open(App::new(commands()));
        match way {
            0 => press(&mut rt, Key::Escape),
            1 => click_at(&mut rt, (4.0, SIZE.1 - 4.0)),
            _ => {
                rt.state.state.close();
                settle(&mut rt);
            }
        }
        assert!(!rt.state.state.is_open(), "{way}");
        assert!(!is_there(&rt, "cp/search"), "{way}");
        assert!(focus_in(&rt, "opener"), "{way}");
        let closed = matches!(rt.state.events[..], [CommandPaletteEvent::Closed]);
        // The host knows of its own closing; the event is for the user's (`CMD-006`).
        assert!(closed || (way == 2 && rt.state.events.is_empty()), "{way}");
    }
}

/// `CMD-010`: each word in title, group or keywords; case ignored; accents only one way.
#[test]
fn cmd010_every_word_has_to_match() {
    let all = commands();
    assert_eq!(rank(&all, "FILE"), [0, 2]);
    assert_eq!(rank(&all, "file pri"), [2], "group and title");
    assert_eq!(rank(&all, "drink espresso"), [3], "keywords");
    assert_eq!(rank(&all, "finder drink"), [3]);
    assert!(rank(&all, "file drink").is_empty());
    assert_eq!(rank(&all, "cafe"), [3]);
    assert_eq!(rank(&all, "CAFÉ"), [3]);
    let plain = vec![Command::new("a", "Cafe"), Command::new("b", "Café")];
    assert_eq!(
        rank(&plain, "café"),
        [1],
        "an accent matches only an accent"
    );
    assert_eq!(rank(&plain, "cafe"), [0, 1]);
}

/// `CMD-011`: five classes, and the order of the host within each.
#[test]
fn cmd011_matches_are_ordered_by_class() {
    let all = vec![
        Command::new("5a", "Unrelated").keywords(["new tab"]),
        Command::new("4a", "Tab that is new"),
        Command::new("3a", "Renew table"),
        Command::new("2a", "Open new tab"),
        Command::new("1a", "New tab"),
        Command::new("5b", "Tab").group("New"),
        Command::new("4b", "Table, renewed"),
        Command::new("3b", "Renew tab"),
        Command::new("2b", "A new tab here"),
        Command::new("1b", "New table"),
    ];
    let order: Vec<_> = rank(&all, "new tab")
        .iter()
        .map(|at| all[*at].id.as_str().to_owned())
        .collect();
    assert_eq!(
        order,
        ["1a", "1b", "2a", "2b", "3a", "3b", "4a", "4b", "5a", "5b"]
    );
    let same: Vec<_> = (0..10).collect();
    assert_eq!(rank(&all, ""), same);
    assert_eq!(rank(&all, "  "), same, "no word");
}

fn panel(build: fn(&Kit) -> El) -> Vec<String> {
    struct Panel(fn(&Kit) -> El);
    fn view(app: &Panel, _: &mut Cx<Panel>) -> El {
        page((app.0)(&light()), Vec::new())
    }
    drawn(&mut window(Panel(build), view, SIZE))
}

/// `CMD-012`, J3: the presets for no match and for no commands; Enter does nothing.
#[test]
fn cmd012_j3_nothing_found() {
    let nothing = panel(|kit| StatePanel::no_results("x").build(kit));
    let empty = panel(|kit| StatePanel::empty("x").build(kit));
    assert!(!nothing.is_empty() && !empty.is_empty() && nothing[0] != empty[0]);
    let mut rt = open(App::new(commands()));
    type_text(&mut rt, "zzz");
    let all = drawn(&mut rt);
    assert!(nothing.iter().all(|t| all.contains(t)), "{all:?}");
    assert!(is_there(&rt, "cp/empty"));
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert!(rt.state.events.is_empty() && rt.state.state.is_open());
    let mut rt = open(App::new(Vec::new()));
    let all = drawn(&mut rt);
    assert!(empty.iter().all(|t| all.contains(t)), "{all:?}");
    assert!(is_there(&rt, "cp/empty"));
}

/// `CMD-020`, `CMD-024`: the keys choose without wrapping, and the focus stays in the search.
#[test]
fn cmd020_the_keys_choose() {
    let mut rt = open(App::new(commands()));
    let steps = [
        (Key::Up, "open"),
        (Key::Down, "close"),
        (Key::Down, "print"),
        (Key::End, "reopen"),
        (Key::Down, "reopen"),
        (Key::Up, "cafe"),
        (Key::Home, "open"),
    ];
    for (key, wanted) in steps {
        press(&mut rt, key.clone());
        assert_eq!(active(&mut rt), wanted, "{key:?}");
        assert!(focus_in(&rt, "cp/search"));
        let node = keyed(&mut rt, &format!("cp/command/{wanted}"));
        assert!(has_state(&node, "selected"), "{node}");
    }
}

/// `CMD-020`: with a modifier Home and End act on the text.
#[test]
fn cmd020_modifiers_act_on_the_text() {
    let mut rt = open(App::new(commands()));
    type_text(&mut rt, "ose");
    assert_eq!(listed(&mut rt, &IDS).len(), 2);
    press_with(&mut rt, Key::Home, mods(|m| m.shift = true));
    assert_eq!(rt.state.state.active(), 0);
    // The whole text is selected now: typing replaces it.
    type_text(&mut rt, "pri");
    assert_eq!(rt.state.state.query(), "pri");
    type_text(&mut rt, "x");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.state.query(), "pr");
}

/// `CMD-021`: a press runs a command, too.
#[test]
fn cmd021_a_press_runs() {
    let mut rt = open(App::new(commands()));
    click(&mut rt, "cp/command/close");
    assert_eq!(rt.state.runs(), ["close"]);
    assert_eq!(rt.state.events.len(), 1);
    assert!(!rt.state.state.is_open());
}

/// `CMD-022`, J2: a disabled command is reached and read, but neither key nor press runs it.
#[test]
fn cmd022_j2_disabled() {
    let mut rt = open(App::new(commands()));
    presses(&mut rt, &Key::Down, 2);
    assert_eq!(active(&mut rt), "print");
    assert!(
        drawn(&mut rt)
            .iter()
            .any(|t| t.contains("No printer is set up"))
    );
    let node = keyed(&mut rt, "cp/command/print");
    assert!(has_state(&node, "disabled"), "{node}");
    press(&mut rt, Key::Enter);
    let at = middle(bounds(&node));
    click_at(&mut rt, at);
    assert!(rt.state.events.is_empty() && rt.state.state.is_open());
}

/// `CMD-023`: the shortcut stands beside its command and is not handled.
#[test]
fn cmd023_shortcuts_are_shown_only() {
    let mut rt = open(App::new(commands()));
    let [_, top, _, height] = rect(&rt, "cp/command/open");
    let inside: String = rt
        .elements()
        .iter()
        .filter(|e| e.rect[1] >= top - 1.0 && e.rect[1] + e.rect[3] <= top + height + 1.0)
        .filter_map(|e| e.text.clone())
        .collect();
    assert!(inside.contains("Ctrl") && inside.contains('O'), "{inside}");
    crate::common::command(&mut rt, 'o');
    assert!(rt.state.events.is_empty() && rt.state.state.is_open());
}

/// `CMD-024`, `CMD-025`: a list box of options with their places; each search tells the number.
#[test]
fn cmd024_places_and_numbers_are_told() {
    let texts = Messages::default();
    let mut rt = open(App::new(commands()));
    let list = keyed(&mut rt, "cp/list");
    assert_eq!(list["role"], "list-box");
    assert_eq!(list["name"], texts.command_list.as_str());
    assert_eq!(
        keyed(&mut rt, "cp/search")["name"],
        texts.command_search.as_str()
    );
    let option = keyed(&mut rt, "cp/command/print");
    assert_eq!(option["role"], "list-box-option");
    // The third of five, whether places count from 0 or from 1.
    let place = option["position"].as_u64().or(option["posInSet"].as_u64());
    assert!(place == Some(3) || place == Some(2), "{option}");
    let size = option["setSize"].as_u64().or(list["setSize"].as_u64());
    assert_eq!(size, Some(5), "{option}");
    told(&mut rt);
    for (typed, number) in [("f", "3"), ("i", "3"), ("l", "2")] {
        // "f": "Open file", "Print" by its group "File", "Café finder"; "fil": the first two.
        type_text(&mut rt, typed);
        let all = told(&mut rt);
        if typed == "i" {
            continue;
        }
        let fits = |t: &String| like(&texts.command_count, t) && t.contains(number);
        assert!(all.iter().any(fits), "{typed}: {all:?}");
    }
}

/// `CMD-030`, J4: of 5,000 commands only the near ones are built, and End reaches the last.
#[test]
fn cmd030_j4_thousands() {
    let many = (0..5_000).map(|at| Command::new(format!("c{at}"), format!("Command {at}")));
    let mut rt = open(App::new(many.collect()));
    let built = |rt: &mut Runtime<App>| {
        let all = drawn(rt);
        all.iter().filter(|t| t.starts_with("Command ")).count()
    };
    let count = built(&mut rt);
    // 700 points have at most 88 rows of 8; as many again may stand ready.
    assert!((1..=176).contains(&count), "{count}");
    press(&mut rt, Key::End);
    assert_eq!(active(&mut rt), "c4999");
    let [_, top, _, height] = rect(&rt, "cp/command/c4999");
    let list = rect(&rt, "cp/list");
    assert!(
        top >= list[1] - 1.0 && top + height <= list[1] + list[3] + 1.0,
        "in view"
    );
    assert!((1..=176).contains(&built(&mut rt)));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.runs(), ["c4999"]);
}

/// `CMD-031`, J6: with other messages no English text is left.
#[test]
fn cmd031_j6_translated() {
    let mut texts = Messages::default();
    let before = replaced!(
        texts,
        command_palette,
        command_search,
        command_list,
        command_count,
        no_results
    );
    for typed in ["", "file", "zzz"] {
        let mut app = App::new(commands());
        app.kit = light().with_ext(texts.clone());
        let mut rt = open(app);
        type_text(&mut rt, typed);
        only_replaced(&mut rt, &before);
        assert!(said(&mut rt).iter().any(|t| t.contains('ж')));
    }
}

/// `CMD-031`: the colors follow the kit: the palette is light in a light one and dark in a dark
/// one.
#[test]
fn cmd031_colors_come_from_the_kit() {
    let ground = |dark: bool| {
        let mut app = App::new(commands());
        app.kit = Kit::neutral(dark);
        let mut rt = open(app);
        let [left, top, ..] = rect(&rt, "cp/command/close");
        let picture = Picture::of(&mut rt, SIZE);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let at = picture.at((left * 2.0) as usize + 1, (top * 2.0) as usize + 1);
        at.iter().map(|c| u32::from(*c)).sum::<u32>() / 3
    };
    let (light, dark) = (ground(false), ground(true));
    assert!(light > 150 && dark < 105, "{light} {dark}");
}

/// The catalog: the host may set the search.
#[test]
fn cmd003_the_host_sets_the_search() {
    let mut rt = open(App::new(commands()));
    rt.state.state.set_query("espresso");
    settle(&mut rt);
    assert_eq!(listed(&mut rt, &IDS), ["cafe"]);
}

/// `CMD-004`: after a run by the pointer the focus is where it was, too, on whatever that is.
#[test]
fn cmd004_the_focus_returns_after_a_run() {
    let mut rt = show(App::new(commands()));
    crate::common::tab_into(&mut rt, "other");
    // The host opens it by a shortcut of its own, with the focus elsewhere.
    rt.state.state.open();
    settle(&mut rt);
    assert!(focus_in(&rt, "cp/search"));
    click(&mut rt, "cp/command/close");
    assert!(!rt.state.state.is_open() && focus_in(&rt, "other"));
}

/// `CMD-025`: a change of the search announces the number of matches.
#[test]
fn cmd025_a_search_tells_the_number() {
    let count = Messages::default().command_count;
    let mut rt = open(App::new(commands()));
    told(&mut rt);
    type_text(&mut rt, "clo");
    let all = told(&mut rt);
    // "Close window" and "Reopen closed tab".
    let fits = |t: &String| like(&count, t) && t.contains('2');
    assert!(all.iter().any(fits), "{all:?}");
}
