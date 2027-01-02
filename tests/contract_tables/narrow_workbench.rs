//! `narrow-layouts@v1`, the stack of a dashboard, `NAR-010` to `NAR-013`, and the folded toolbar,
//! `NAR-020` to `NAR-023`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, el};
use rune_kit_extended::rune_kit::{self, Kit};
use rune_kit_extended::view::messages::{Messages, MobileMessages};
use rune_kit_extended::view::patterns::{FoldedToolbar, FoldedToolbarState, ToolChoice, ToolItem};
use rune_kit_extended::view::tokens::Design;
use rune_kit_extended::view::workbench::{
    Dashboard, DashboardEvent, DashboardLayout, DashboardState,
};

use crate::fixture::{has_state, id, ids, middle, says, ticked};
use crate::support::settle;

fn press<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn key<A: 'static>(rt: &mut Runtime<A>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::NONE,
    });
    settle(rt);
}

fn elements<A: 'static>(rt: &Runtime<A>) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|one| !one.exiting)
        .collect()
}

fn named<A: 'static>(rt: &Runtime<A>, template: &str, part: &str) -> ElementInfo {
    let found = elements(rt).into_iter().find(|one| {
        one.role == "button"
            && one
                .accessible_name
                .as_deref()
                .is_some_and(|name| says(template, name) && name.contains(part))
    });
    found.unwrap_or_else(|| panic!("no button {template} {part}"))
}

fn reach<A: 'static>(rt: &mut Runtime<A>, path: &str) {
    for _ in 0..80 {
        if elements(rt)
            .iter()
            .any(|one| one.focused && one.path == path)
        {
            return;
        }
        key(rt, Key::Tab);
    }
    panic!("Tab does not reach {path}");
}

struct Board {
    board: DashboardState,
    events: Vec<DashboardEvent>,
    size: (f32, f32),
    touch: bool,
}

const PANELS: [(&str, &str); 4] = [
    ("a", "Alpha"),
    ("b", "Beta"),
    ("c", "Gamma"),
    ("d", "Delta"),
];

fn kit(touch: bool) -> Kit {
    Kit::neutral(false).with_touch_controls(touch)
}

fn board_view(s: &Board, _: &mut Cx<Board>) -> El {
    let kit = kit(s.touch);
    let board = Dashboard::new(
        "Overview",
        |s: &Board| &s.board,
        |s: &mut Board| &mut s.board,
        |panel: &Id, _: &Kit| rune_kit_extended::rune::text(format!("Inside {}", panel.as_str())),
    );
    let board = PANELS.iter().fold(board, |board, (panel, title)| {
        board.title(id(panel), *title)
    });
    let board = board
        .stacked(200.0)
        .on_event(|s: &mut Board, event, _| s.events.push(event));
    let base = el().w(s.size.0).h(s.size.1).child(board.build(s, &kit));
    rune_kit::root(base, Vec::new())
}

fn open_board(layout: DashboardLayout, width: f32) -> Runtime<Board> {
    let board = Board {
        board: DashboardState::new("dash", PANELS.map(|(panel, _)| id(panel)), layout).unwrap(),
        events: Vec::new(),
        size: (width, 1_000.0),
        touch: false,
    };
    let mut rt = Runtime::new(board, board_view, (1_000.0, 1_000.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn four(width: f32) -> Runtime<Board> {
    open_board(
        DashboardLayout::grid(PANELS.map(|(panel, _)| id(panel)), 2),
        width,
    )
}

/// Where the title of a panel stands.
fn title(rt: &Runtime<Board>, words: &str) -> Option<[f32; 4]> {
    let all = elements(rt).into_iter();
    let found = all
        .into_iter()
        .find(|one| one.text.as_deref() == Some(words));
    found.map(|one| one.rect)
}

fn inside(rt: &Runtime<Board>, panel: &str) -> bool {
    let words = format!("Inside {panel}");
    elements(rt)
        .iter()
        .any(|one| one.text.as_deref() == Some(words.as_str()))
}

fn mobile(touch: bool) -> MobileMessages {
    kit(touch).ext::<MobileMessages>().into_owned()
}

/// `NAR-010`, `NAR-011`, J2.1: the panels stand below each other in the order of the layout, each
/// 200 points high; the layout and the host notice nothing.
#[test]
fn nar010_panels_stand_below_each_other() {
    let mut rt = four(390.0);
    let before = serde_json::to_string(rt.state.board.layout()).unwrap();
    let places: Vec<_> = PANELS
        .iter()
        .map(|(_, name)| title(&rt, name).unwrap())
        .collect();
    for pair in places.windows(2) {
        assert!((pair[0][0] - pair[1][0]).abs() < 1.0, "one below the other");
        // The height of a panel and a gap.
        let step = pair[1][1] - pair[0][1];
        assert!((200.0..=232.0).contains(&step), "{step}");
    }
    rt.state.size.0 = 900.0;
    settle(&mut rt);
    let (first, second) = (title(&rt, "Alpha").unwrap(), title(&rt, "Beta").unwrap());
    assert!(
        (first[1] - second[1]).abs() < 1.0 && second[0] > first[0],
        "beside each other"
    );
    rt.state.size.0 = 390.0;
    settle(&mut rt);
    assert_eq!(
        serde_json::to_string(rt.state.board.layout()).unwrap(),
        before
    );
    assert!(rt.state.events.is_empty());
}

/// `NAR-011`: the order goes from left to right and from top to bottom, here the main panel first
/// and then the ones at its side.
#[test]
fn nar011_the_order_is_that_of_the_layout() {
    let rt = open_board(
        DashboardLayout::main_and_side(id("c"), ids(&["a", "d", "b"])),
        390.0,
    );
    let mut all: Vec<_> = PANELS
        .iter()
        .map(|(_, name)| (title(&rt, name).unwrap()[1], *name))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let all: Vec<_> = all.into_iter().map(|(_, name)| name).collect();
    assert_eq!(all, ["Gamma", "Alpha", "Delta", "Beta"]);
}

/// `NAR-010`: without a narrow width, 640 points and more, nothing is stacked; the stack scrolls.
#[test]
fn nar010_the_stack_scrolls() {
    let rt = four(640.0);
    let (first, second) = (title(&rt, "Alpha").unwrap(), title(&rt, "Beta").unwrap());
    assert!((first[1] - second[1]).abs() < 1.0);
    let mut rt = four(639.0);
    rt.state.size.1 = 400.0;
    settle(&mut rt);
    let before = title(&rt, "Alpha").unwrap()[1];
    rt.pointer_move(200.0, 300.0);
    rt.wheel_xy(200.0, 300.0, 0.0, -250.0);
    settle(&mut rt);
    let after = title(&rt, "Beta").unwrap()[1];
    // Beta stood at least 200 points below Alpha and is moved up by 250.
    assert!(after < before + 10.0, "{before} {after}");
}

/// `NAR-012`, J2.2: a button folds a panel to its title, by a tap and by Enter; it stays folded.
#[test]
fn nar012_panels_fold_to_their_title() {
    let mut rt = four(390.0);
    let words = mobile(false);
    let start = title(&rt, "Beta").unwrap()[1];
    let fold = named(&rt, &words.panel_fold, "Alpha");
    press(&mut rt, middle(fold.rect));
    assert!(!inside(&rt, "a") && title(&rt, "Alpha").is_some());
    let folded = title(&rt, "Beta").unwrap()[1];
    assert!(folded < start - 120.0, "{start} {folded}");
    let fold = named(&rt, &words.panel_fold, "Gamma");
    reach(&mut rt, &fold.path);
    key(&mut rt, Key::Enter);
    assert!(!inside(&rt, "c") && !inside(&rt, "a") && inside(&rt, "b"));
    let unfold = named(&rt, &words.panel_unfold, "Gamma");
    reach(&mut rt, &unfold.path);
    key(&mut rt, Key::Enter);
    assert!(inside(&rt, "c") && !inside(&rt, "a"), "a stays folded");
    let unfold = named(&rt, &words.panel_unfold, "Alpha");
    press(&mut rt, middle(unfold.rect));
    assert!(inside(&rt, "a"));
    assert!(rt.state.events.is_empty());
}

/// `NAR-013`, J2.2: filling the stack with a panel and closing one send the events of the wide
/// dashboard.
#[test]
fn nar013_panels_are_maximized_and_closed() {
    for width in [390.0, 900.0] {
        let mut rt = four(width);
        crate::support::click(&mut rt, "dash/panel/b/maximize");
        let events = std::mem::take(&mut rt.state.events);
        assert!(
            matches!(&events[..], [DashboardEvent::MaximizedChanged(Some(panel))] if *panel == id("b"))
        );
        assert!(inside(&rt, "b") && !inside(&rt, "a") && !inside(&rt, "c"));
        crate::support::click(&mut rt, "dash/panel/b/maximize");
        let events = std::mem::take(&mut rt.state.events);
        assert!(matches!(
            &events[..],
            [DashboardEvent::MaximizedChanged(None)]
        ));
        assert!(inside(&rt, "a"));
        let words = kit(false).ext::<Messages>().into_owned();
        let close = named(&rt, &words.dashboard_close, "Gamma");
        press(&mut rt, middle(close.visible));
        let events = std::mem::take(&mut rt.state.events);
        assert!(
            matches!(&events[..], [DashboardEvent::LayoutChanged(_)]),
            "at {width}"
        );
        assert_eq!(rt.state.board.closed(), [&id("c")]);
        assert!(!inside(&rt, "c"));
    }
}

/// `NAR-030`: with touch controls the buttons of the stack are large enough and have names.
#[test]
fn nar030_buttons_of_the_stack_are_large() {
    let mut rt = four(390.0);
    rt.state.touch = true;
    settle(&mut rt);
    let touch = kit(true).ext::<Design>().size.touch;
    let all: Vec<_> = elements(&rt)
        .into_iter()
        .filter(|one| one.role == "button")
        .collect();
    assert!(
        all.len() >= 3 * PANELS.len(),
        "fold, fill and close for each: {}",
        all.len()
    );
    for one in all {
        assert!(
            one.accessible_name.is_some_and(|name| !name.is_empty()),
            "{}",
            one.path
        );
        assert!(
            one.rect[2] >= touch - 0.01 && one.rect[3] >= touch - 0.01,
            "{}",
            one.path
        );
    }
}

struct Tools {
    state: FoldedToolbarState,
    width: f32,
    touch: bool,
    items: fn(&Tools) -> Vec<ToolItem>,
    chosen: Vec<String>,
    grid: bool,
}

fn tools_view(s: &Tools, _: &mut Cx<Tools>) -> El {
    let kit = kit(s.touch);
    let mut layer = Vec::new();
    let bar = FoldedToolbar::new("Tools", |s: &Tools| &s.state, |s: &mut Tools| &mut s.state);
    let bar = (s.items)(s).into_iter().fold(bar, FoldedToolbar::item);
    let bar = bar.on_choose(|s: &mut Tools, tool, _| {
        s.chosen.push(tool.as_str().to_owned());
        if tool.as_str() == "grid" {
            s.grid = !s.grid;
        }
    });
    let bar = bar.build(s, &kit, &mut layer);
    rune_kit::root(el().w(s.width).child(bar), layer)
}

fn open_tools(items: fn(&Tools) -> Vec<ToolItem>, width: f32) -> Runtime<Tools> {
    let tools = Tools {
        state: FoldedToolbarState::new("tools"),
        width,
        touch: false,
        items,
        chosen: Vec::new(),
        grid: false,
    };
    let mut rt = Runtime::new(tools, tools_view, (900.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn action(name: &str) -> ToolItem {
    ToolItem::action(id(&name.to_lowercase()), name)
}

fn six(s: &Tools) -> Vec<ToolItem> {
    vec![
        action("Cut"),
        action("Copy"),
        action("Paste"),
        action("Undo"),
        action("Redo"),
        ToolItem::switch(id("grid"), "Grid lines", s.grid),
    ]
}

const SIX: [&str; 6] = ["Cut", "Copy", "Paste", "Undo", "Redo", "Grid lines"];

/// The tools of the line with this name, without those of a menu.
fn in_line(rt: &Runtime<Tools>, names: &[&str]) -> Vec<(String, [f32; 4])> {
    let all = elements(rt).into_iter().filter(|one| {
        !one.role.starts_with("menuitem")
            && !one.path.contains("menu/")
            && matches!(one.role, "button" | "switch" | "checkbox")
            && one.visible[2] > 0.0
    });
    let mut all: Vec<_> = all
        .filter_map(|one| {
            let name = one.accessible_name?;
            names.contains(&name.as_str()).then_some((name, one.rect))
        })
        .collect();
    all.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    all
}

/// The button at the end that opens the menu.
fn more(rt: &Runtime<Tools>, names: &[&str]) -> Option<ElementInfo> {
    elements(rt).into_iter().find(|one| {
        one.role == "button"
            && one.path.contains("tools")
            && !one
                .accessible_name
                .as_deref()
                .is_some_and(|name| names.contains(&name))
    })
}

/// The items of the open menu.
fn menu(rt: &Runtime<Tools>) -> Vec<ElementInfo> {
    let all = elements(rt).into_iter();
    all.filter(|one| one.role.starts_with("menuitem")).collect()
}

fn item(rt: &Runtime<Tools>, name: &str) -> ElementInfo {
    let all = menu(rt);
    let found = all.into_iter().find(|one| {
        one.accessible_name
            .as_deref()
            .is_some_and(|said| said.starts_with(name))
    });
    found.unwrap_or_else(|| panic!("no item {name}"))
}

/// `NAR-021`, `NAR-020`, J3.1: what has no room stands in the menu at the end; with room for all the
/// button is gone. The line never wraps and is never cut off.
#[test]
fn nar021_tools_without_room_go_to_the_menu() {
    let mut last = 0;
    for width in [120.0, 200.0, 280.0, 360.0, 440.0, 600.0] {
        let mut rt = open_tools(six, width);
        let line = in_line(&rt, &SIX);
        let names: Vec<_> = line.iter().map(|one| one.0.as_str()).collect();
        assert_eq!(
            names,
            SIX[..names.len()],
            "the last ones go first at {width}"
        );
        assert!(names.len() >= last, "more room, more tools");
        last = names.len();
        for (name, [left, top, width_of, _]) in &line {
            assert!(
                *left >= -0.5 && left + width_of <= width + 0.5,
                "{name} at {width}"
            );
            assert!(
                (top - line[0].1[1]).abs() < 4.0,
                "{name} at {width}: one line"
            );
        }
        let Some(button) = more(&rt, &SIX) else {
            assert_eq!(names.len(), 6, "{width}");
            continue;
        };
        assert!(names.len() < 6, "no button while all have room: {width}");
        assert!(button.rect[0] + button.rect[2] <= width + 0.5);
        assert!(
            line.iter().all(|(_, rect)| rect[0] < button.rect[0]),
            "at the end"
        );
        let count = names.len();
        press(&mut rt, middle(button.rect));
        for name in &SIX[count..] {
            item(&rt, name);
        }
        assert_eq!(menu(&rt).len(), 6 - count, "{width}");
    }
    assert_eq!(last, 6, "all show at 600");
}

/// `NAR-020`: the lowest rank goes first, of the same rank the last one.
#[test]
fn nar020_ranks_say_what_stays() {
    const NAMES: [&str; 5] = ["Alpha", "Bravo", "Carol", "Delta", "Essen"];
    // Ranks 0, 1, 0, 2, 0: they go in the order Essen, Carol, Alpha, Bravo, Delta.
    const GOING: [&str; 5] = ["Essen", "Carol", "Alpha", "Bravo", "Delta"];
    let items = |_: &Tools| {
        let ranks = [0, 1, 0, 2, 0];
        let all = NAMES.iter().zip(ranks);
        all.map(|(name, rank)| action(name).keep(rank)).collect()
    };
    let mut counts = Vec::new();
    for step in 0..12_u8 {
        let width = 90.0 + 40.0 * f32::from(step);
        let rt = open_tools(items, width);
        let shown: Vec<_> = in_line(&rt, &NAMES).into_iter().map(|one| one.0).collect();
        let gone = &GOING[..5 - shown.len()];
        let expected: Vec<_> = NAMES.iter().filter(|name| !gone.contains(name)).collect();
        assert!(shown.iter().eq(expected), "{shown:?} at {width}");
        counts.push(shown.len());
    }
    assert!(
        counts.contains(&5) && counts.iter().any(|one| (1..5).contains(one)),
        "{counts:?}"
    );
}

/// `NAR-022`, J3.2: an item of the menu reports the same as its button and says its state.
#[test]
fn nar022_items_of_the_menu_work_like_buttons() {
    let mut rt = open_tools(six, 200.0);
    let open_menu = |rt: &mut Runtime<Tools>| {
        let button = more(rt, &SIX).expect("the menu");
        press(rt, middle(button.rect));
    };
    open_menu(&mut rt);
    let redo = item(&rt, "Redo");
    press(&mut rt, middle(redo.rect));
    assert_eq!(rt.state.chosen, ["redo"]);
    let state = |rt: &mut Runtime<Tools>| {
        let all = crate::support::nodes(rt);
        let found = all.into_iter().find(|one| {
            one["role"]
                .as_str()
                .is_some_and(|role| role.starts_with("menu-item"))
                && one["name"]
                    .as_str()
                    .is_some_and(|name| name.starts_with("Grid lines"))
        });
        found
            .as_ref()
            .and_then(ticked)
            .expect("the switch in the menu")
    };
    open_menu(&mut rt);
    let off = state(&mut rt);
    let grid = item(&rt, "Grid lines");
    press(&mut rt, middle(grid.rect));
    assert_eq!(rt.state.chosen, ["redo", "grid"]);
    if menu(&rt).is_empty() {
        open_menu(&mut rt);
    }
    assert_ne!(state(&mut rt), off, "the menu shows the state");
    let mut rt = open_tools(six, 600.0);
    let (_, rect) = in_line(&rt, &SIX)[4];
    press(&mut rt, middle(rect));
    assert_eq!(rt.state.chosen, ["redo"], "the button in the line");
}

/// `NAR-020`, catalog *tool_item*: a menu of the line reports its choice, and what is disabled does
/// not.
#[test]
fn nar020_menus_and_disabled_tools() {
    let items = |_: &Tools| {
        let choices = [
            ToolChoice::new(id("small"), "Small"),
            ToolChoice::new(id("large"), "Large"),
        ];
        vec![
            ToolItem::menu(id("size"), "Size", choices),
            action("Undo").disabled(true),
        ]
    };
    let mut rt = open_tools(items, 600.0);
    let size = named(&rt, "Size", "");
    press(&mut rt, middle(size.rect));
    let large = item(&rt, "Large");
    press(&mut rt, middle(large.rect));
    assert_eq!(rt.state.chosen, ["large"]);
    let undo = named(&rt, "Undo", "");
    press(&mut rt, middle(undo.rect));
    assert_eq!(rt.state.chosen, ["large"]);
}

/// `NAR-023`: an item with `in_menu` stands in the menu at every width, with its shortcut.
#[test]
fn nar023_some_tools_stand_in_the_menu() {
    let items = |_: &Tools| vec![action("Cut"), action("Help").in_menu().shortcut("Ctrl+K")];
    let mut rt = open_tools(items, 600.0);
    assert_eq!(in_line(&rt, &["Cut", "Help"]).len(), 1);
    let button = more(&rt, &["Cut", "Help"]).expect("the menu");
    press(&mut rt, middle(button.rect));
    let help = item(&rt, "Help");
    let shown = elements(&rt).into_iter().any(|one| {
        one.text
            .as_deref()
            .is_some_and(|text| text.contains("Ctrl+K"))
            && (middle(one.rect).1 - middle(help.rect).1).abs() < help.rect[3]
    });
    assert!(shown, "its keys stand beside it");
}

const NOTES: [&str; 2] = ["Three changes are not saved", "Everything is saved"];

/// Whether a node that tells its changes has this text in it.
fn live(rt: &Runtime<Tools>, words: &str) -> bool {
    fn find(node: &serde_json::Value, words: &str) -> bool {
        let here = has_state(node, "live-polite") || has_state(node, "live-assertive");
        if here && node.to_string().contains(words) {
            return true;
        }
        let below = node["children"].as_array();
        below.is_some_and(|all| all.iter().any(|one| find(one, words)))
    }
    let tree = rt.accessibility_json().to_string();
    find(&serde_json::from_str(&tree).unwrap(), words)
}

/// `NAR-023`: a note shows its text in the line, tells changes to assistive technology and is left
/// out where it has no room.
#[test]
fn nar023_a_note_is_told_and_left_out() {
    let items = |s: &Tools| {
        let note = ToolItem::note(id("note"), NOTES[usize::from(s.grid)]);
        vec![action("Cut"), action("Copy"), note]
    };
    let mut rt = open_tools(items, 600.0);
    let note = |rt: &Runtime<Tools>| {
        let all = elements(rt).into_iter();
        all.into_iter()
            .any(|one| one.text.as_deref() == Some(NOTES[0]) && one.visible[2] > 0.0)
    };
    assert!(note(&rt) && live(&rt, NOTES[0]));
    rt.state.grid = true;
    settle(&mut rt);
    assert!(live(&rt, NOTES[1]) && !live(&rt, NOTES[0]), "it is told");
    let mut rt = open_tools(items, 180.0);
    assert!(!note(&rt));
    if let Some(button) = more(&rt, &["Cut", "Copy"]) {
        press(&mut rt, middle(button.rect));
        assert!(menu(&rt).iter().all(|one| {
            !one.accessible_name
                .as_deref()
                .is_some_and(|name| name.contains("Three"))
        }));
    }
}

/// `NAR-030`: the toolbar works by keyboard, its menu has a name, and with touch controls each tool
/// is large enough.
#[test]
fn nar030_tools_are_large_and_work_by_keyboard() {
    let mut rt = open_tools(six, 200.0);
    let button = more(&rt, &SIX).expect("the menu");
    let name = button.accessible_name.clone().unwrap_or_default();
    let words = mobile(false);
    assert!(
        says(&words.tools, &name) || says(&words.more, &name),
        "{name}"
    );
    for _ in 0..12 {
        if elements(&rt)
            .iter()
            .any(|one| one.focused && one.path == button.path)
        {
            break;
        }
        // In a toolbar the arrow keys go from tool to tool.
        let inside = elements(&rt)
            .iter()
            .any(|one| one.focused && one.path.contains("tools"));
        key(&mut rt, if inside { Key::Right } else { Key::Tab });
    }
    key(&mut rt, Key::Enter);
    assert!(!menu(&rt).is_empty());
    for _ in 0..8 {
        if item(&rt, "Redo").focused {
            break;
        }
        key(&mut rt, Key::Down);
    }
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.chosen, ["redo"]);
    let mut rt = open_tools(six, 390.0);
    rt.state.touch = true;
    settle(&mut rt);
    let touch = kit(true).ext::<Design>().size.touch;
    let button = more(&rt, &SIX).map(|one| one.rect);
    let all = in_line(&rt, &SIX)
        .into_iter()
        .map(|one| one.1)
        .chain(button);
    for rect in all {
        assert!(
            rect[2] >= touch - 0.01 && rect[3] >= touch - 0.01,
            "{rect:?}"
        );
    }
}
