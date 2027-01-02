//! `graph-editing@v1` in the network map.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Arrangement, Direction, EditHistory, Network, NetworkChange, NetworkNode,
};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{GraphEdit, NetworkMapEvent, NetworkMapState, NetworkMapView};
use rune_kit_extended::view::messages::GraphMessages;

use crate::support::{click, press, press_with, settle, swipe};
use crate::tools::*;

struct Desk {
    map: NetworkMapState,
    history: EditHistory<Network>,
    events: Vec<NetworkMapEvent>,
    proposed: Vec<NetworkChange>,
    /// Whether the application makes the changes that are proposed.
    takes: bool,
    editing: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let view = NetworkMapView::new("Packages", |s: &Desk| &s.map, |s: &mut Desk| &mut s.map)
        .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if !s.editing {
        return view.build(s, &kit());
    }
    view.on_edit(|s: &mut Desk, edit, _| {
        match edit {
            GraphEdit::Proposed(change) => {
                if s.takes {
                    s.history
                        .apply(&change)
                        .expect("only what fits is proposed");
                }
                s.proposed.push(change);
            }
            GraphEdit::Undo => {
                s.history.undo();
            }
            GraphEdit::Redo => {
                s.history.redo();
            }
            _ => {}
        }
        s.map.show(&s.history);
    })
    .build(s, &kit())
}

/// `app` to `log` to `cat` to `net`.
fn packages() -> Network {
    let node = |id: &str, name: &str, group: &str| NetworkNode::new(id, name).group(group);
    let nodes = vec![
        node("app", "Application", "Programs"),
        node("log", "Logger", "Tools"),
        node("cat", "Catalog", "Tools"),
        node("net", "Transport", "Base"),
    ];
    let pair = |a: &str, b: &str| (id(a), id(b));
    let links = [pair("app", "log"), pair("log", "cat"), pair("cat", "net")];
    Network::new(nodes, &links, Arrangement::Layers(Direction::Right)).unwrap()
}

fn desk(size: (f32, f32)) -> Runtime<Desk> {
    let history = EditHistory::new(packages());
    let mut map = NetworkMapState::new("map");
    map.set_overview(Some(false));
    map.show(&history);
    let desk = Desk {
        map,
        history,
        events: Vec::new(),
        proposed: Vec::new(),
        takes: true,
        editing: true,
    };
    start(desk, view, size)
}

fn chosen(s: &Desk) -> Option<&str> {
    s.map.selected().map(Id::as_str)
}

/// A place in the window where a press hits this node. The nodes have no elements of their own.
fn place(rt: &mut Runtime<Desk>, name: &str) -> (f32, f32) {
    rt.state.map.select(None);
    settle(rt);
    let area = pane(rt).visible;
    let found = hunt(rt, area, 8.0, |s| chosen(s) == Some(name));
    found.unwrap_or_else(|| panic!("no place hits {name}"))
}

fn choose(rt: &mut Runtime<Desk>, name: &str) {
    rt.state.map.select(Some(&id(name)));
    settle(rt);
}

fn middle_of(s: &Desk, name: &str) -> [f32; 2] {
    let now = s.history.now();
    now.middle(now.position(&id(name)).unwrap()).unwrap()
}

/// Whether `name` went by this way in the window; the grip may be anywhere within the node, so that
/// a third of the smaller distance is allowed for.
fn went(s: &Desk, before: [f32; 2], name: &str, way: [f32; 2]) -> bool {
    let after = middle_of(s, name);
    let scale = s.map.scale();
    (0..2).all(|axis| close(after[axis] - before[axis], way[axis] / scale, 25.0 / scale))
}

/// `GRE-032`, GJ3.1: a dragged node stays where it is dropped, and no other one moves.
#[test]
fn gre032_a_node_stays_where_it_is_dropped() {
    let mut rt = desk((1000.0, 700.0));
    let at = place(&mut rt, "log");
    let others = ["app", "cat", "net"];
    let before = middle_of(&rt.state, "log");
    let rest = others.map(|name| middle_of(&rt.state, name));
    drag(&mut rt, at, (at.0 + 20.0, at.1 + 120.0));
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(went(&rt.state, before, "log", [20.0, 120.0]));
    assert_eq!(others.map(|name| middle_of(&rt.state, name)), rest);
    // `GRE-026`: the picture does not jump, so that a press there hits the node.
    rt.state.map.select(None);
    settle(&mut rt);
    click_at(&mut rt, (at.0 + 20.0, at.1 + 120.0));
    assert_eq!(chosen(&rt.state), Some("log"));
}

/// `GRE-024`: the buttons with arrows and Alt with an arrow move a node too.
#[test]
fn gre024_a_node_moves_without_a_drag() {
    for (tool, key, axis, later) in [
        ("left", Key::Left, 0, false),
        ("right", Key::Right, 0, true),
        ("up", Key::Up, 1, false),
        ("down", Key::Down, 1, true),
    ] {
        let mut rt = desk((1000.0, 700.0));
        enter_pane(&mut rt);
        choose(&mut rt, "log");
        let first = middle_of(&rt.state, "log");
        edit_tool(&mut rt, "map", tool);
        let second = middle_of(&rt.state, "log");
        enter_pane(&mut rt);
        choose(&mut rt, "log");
        press_with(&mut rt, key, ALT);
        let third = middle_of(&rt.state, "log");
        for (from, to) in [(first, second), (second, third)] {
            assert_eq!(to[axis] > from[axis], later, "{tool}");
            assert!((to[axis] - from[axis]).abs() > 0.1, "{tool}");
            assert!(close(to[1 - axis], from[1 - axis], 0.01), "{tool}");
        }
    }
}

/// `GRE-033`, GJ3.1: a link is drawn from the handle beside the selected node to another node.
#[test]
fn gre033_a_link_is_drawn_from_the_handle() {
    let mut rt = desk((1000.0, 700.0));
    let to = place(&mut rt, "net");
    choose(&mut rt, "app");
    let handle = by_key(&rt, "map/link-handle").expect("a handle beside the node");
    drag(&mut rt, middle(handle.rect), to);
    assert_eq!(rt.state.proposed.len(), 1);
    assert_eq!(
        rt.state
            .history
            .now()
            .links_between(&id("app"), &id("net"))
            .len(),
        1
    );
    assert_eq!(rt.state.history.now().links().len(), 4);
}

/// `GRE-024`, `GRE-033`: a link is made and removed with buttons and a list of nodes.
#[test]
fn gre033_links_are_made_and_removed_with_buttons() {
    let mut rt = desk((1000.0, 700.0));
    choose(&mut rt, "app");
    edit_tool(&mut rt, "map", "link");
    assert!(by_key(&rt, "map/choice/to/net").is_some());
    assert!(
        by_key(&rt, "map/choice/to/app").is_none(),
        "no link to itself"
    );
    click(&mut rt, "map/choice/to/net");
    assert_eq!(
        rt.state
            .history
            .now()
            .links_between(&id("app"), &id("net"))
            .len(),
        1
    );
    choose(&mut rt, "app");
    edit_tool(&mut rt, "map", "unlink");
    assert!(
        by_key(&rt, "map/choice/to/log").is_some(),
        "both neighbours are offered"
    );
    assert!(
        by_key(&rt, "map/choice/to/cat").is_none(),
        "no link leads there"
    );
    click(&mut rt, "map/choice/to/net");
    let now = rt.state.history.now();
    assert!(now.links_between(&id("app"), &id("net")).is_empty());
    assert_eq!(now.links_between(&id("app"), &id("log")).len(), 1);
}

/// `GRE-025`: a node gets its name in place.
#[test]
fn gre025_a_node_is_named_in_place() {
    let mut rt = desk((1000.0, 700.0));
    enter_pane(&mut rt);
    choose(&mut rt, "cat");
    press(&mut rt, Key::Function(2));
    write_over(&mut rt, "map/name/0", "Index");
    press(&mut rt, Key::Enter);
    let now = rt.state.history.now();
    let node = &now.nodes()[now.position(&id("cat")).unwrap()];
    assert_eq!((node.name(), node.group_name()), ("Index", Some("Tools")));
    let at = place(&mut rt, "app");
    double_at(&mut rt, at);
    assert!(by_key(&rt, "map/name/0").is_some());
    let opened = |event: &NetworkMapEvent| matches!(event, NetworkMapEvent::Activated(_));
    assert!(!rt.state.events.iter().any(opened));
}

/// `GRE-027`: after a node is deleted, one that is still there is selected, or the view reports that
/// none is.
#[test]
fn gre027_a_deleted_node_leaves_a_selection() {
    let mut rt = desk((1000.0, 700.0));
    enter_pane(&mut rt);
    choose(&mut rt, "log");
    rt.state.events.clear();
    press(&mut rt, Key::Delete);
    let now = rt.state.history.now();
    assert!(now.position(&id("log")).is_none());
    // Two of the three links led to the logger.
    assert_eq!((now.nodes().len(), now.links().len()), (3, 1));
    match rt.state.map.selected() {
        Some(name) => assert!(now.position(name).is_some()),
        None => assert!(rt.state.events.contains(&NetworkMapEvent::Selected(None))),
    }
}

/// `GRE-023`: a finger moves the selected node only; elsewhere it moves the picture.
#[test]
fn gre023_a_finger_moves_only_the_selected_node() {
    let mut rt = desk((1000.0, 700.0));
    let at = place(&mut rt, "log");
    rt.state.map.select(None);
    settle(&mut rt);
    let to = (at.0 + 30.0, at.1 + 100.0);
    swipe(&mut rt, at, to, 10.0);
    settle(&mut rt);
    assert!(rt.state.proposed.is_empty());
    let mut rt = desk((1000.0, 700.0));
    choose(&mut rt, "log");
    let before = middle_of(&rt.state, "log");
    swipe(&mut rt, at, to, 20.0);
    settle(&mut rt);
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(went(&rt.state, before, "log", [30.0, 100.0]));
}

/// The strongest color near a place of the picture, without a pointer and a selection.
fn color(rt: &mut Runtime<Desk>, at: (f32, f32)) -> [u8; 3] {
    rt.state.map.select(None);
    rt.pointer_move(2.0, 2.0);
    settle(rt);
    let all = picture(rt, 1000, 700);
    let (x, y) = (at.0 as usize, at.1 as usize);
    let near =
        (y - 4..=y + 4).flat_map(|row| (x - 4..=x + 4).map(move |column| row * 1000 + column));
    let strength = |c: &[u8; 3]| c.iter().max().unwrap() - c.iter().min().unwrap();
    near.map(|place| all[place]).max_by_key(strength).unwrap()
}

/// `GRE-015`: when a node of a new group comes in, the groups that were there keep their colors. The
/// new group stands first in the alphabet and in the list of nodes.
#[test]
fn gre015_groups_keep_their_colors() {
    let mut rt = desk((1000.0, 700.0));
    let at = place(&mut rt, "net");
    let before = color(&mut rt, at);
    let far = middle_of(&rt.state, "app");
    let change = {
        let now = rt.state.history.now();
        now.added(
            "Archive",
            Some("Archives".into()),
            None,
            [far[0], far[1] + 60.0],
        )
    };
    let NetworkChange::Add { mut nodes, links } = change else {
        panic!("a node is added")
    };
    nodes[0].at = 0;
    rt.state
        .history
        .apply(&NetworkChange::Add { nodes, links })
        .unwrap();
    rt.state.map.show(&rt.state.history);
    settle(&mut rt);
    let at = place(&mut rt, "net");
    let after = color(&mut rt, at);
    let apart = (0..3)
        .map(|part| before[part].abs_diff(after[part]))
        .max()
        .unwrap();
    assert!(apart <= 12, "{before:?} {after:?}");
}

/// `GRE-028`: while a node is held near the edge of the pane, the picture follows, so that the node
/// lands beyond what the way of the pointer alone would give.
#[test]
fn gre028_the_picture_follows_at_the_edge() {
    let mut rt = desk((1000.0, 700.0));
    let at = place(&mut rt, "cat");
    let before = middle_of(&rt.state, "cat");
    let area = pane(&rt).visible;
    let edge = (at.0, area[1] + area[3] - 5.0);
    hold(&mut rt, at, edge);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(edge.0, edge.1);
    settle(&mut rt);
    let way = (edge.1 - at.1) / rt.state.map.scale();
    let went = middle_of(&rt.state, "cat")[1] - before[1];
    assert!(went > way + 15.0, "{went} for a way of {way}");
}

/// `GRE-040`: a phone has every button of the network, in the line or in its menu.
#[test]
fn gre040_a_phone_has_all_buttons() {
    let needed = [
        "undo", "redo", "add", "rename", "link", "unlink", "delete", "left", "right", "up", "down",
    ];
    for size in [(1000.0, 700.0), (390.0, 844.0)] {
        let mut rt = desk(size);
        choose(&mut rt, "log");
        let there = edit_tools(&mut rt, "map");
        for tool in needed {
            assert!(there.iter().any(|one| one == tool), "{tool} in {there:?}");
        }
        assert_fits(&rt, size.0);
    }
}

/// `GRE-020`: without editing there are no buttons, no field for a name and no marks, and no key and no
/// drag changes anything.
#[test]
fn gre020_without_editing_nothing_of_it_shows() {
    let mut rt = desk((1000.0, 700.0));
    rt.state.editing = false;
    settle(&mut rt);
    let from = place(&mut rt, "log");
    enter_pane(&mut rt);
    choose(&mut rt, "log");
    hold(&mut rt, from, (from.0 + 30.0, from.1 + 90.0));
    let marks = ["map/landing", "map/link-handle"];
    assert!(marks.iter().all(|mark| by_key(&rt, mark).is_none()));
    rt.pointer_up(from.0 + 30.0, from.1 + 90.0);
    settle(&mut rt);
    choose(&mut rt, "log");
    for key in [Key::Insert, Key::Delete, Key::Backspace, Key::Function(2)] {
        press(&mut rt, key);
    }
    assert!(rt.state.proposed.is_empty());
    let keys = live(&rt).into_iter().filter_map(|e| e.key);
    let of_editing: Vec<String> = keys
        .filter(|key| key.starts_with("map/edit") || key.starts_with("map/name"))
        .collect();
    assert!(of_editing.is_empty(), "{of_editing:?}");
}

/// `GRE-040`: on a phone the line of buttons stands below the drawing, and the boxes for a name and a
/// target stay in the window.
#[test]
fn gre040_the_boxes_stay_in_a_phone() {
    let mut rt = desk((390.0, 844.0));
    choose(&mut rt, "log");
    let drawing = pane(&rt).visible;
    let line = live(&rt).into_iter().filter(|e| {
        let key = e.key.as_deref().unwrap_or("");
        e.role == "button" && e.visible[2] > 1.0 && key.starts_with("map/edit/")
    });
    let mut seen = 0;
    for button in line {
        seen += 1;
        let area = button.rect;
        assert!(area[1] >= drawing[1] + drawing[3] - 1.0, "{area:?}");
        assert!(area[0] >= -0.5 && area[0] + area[2] <= 390.5, "{area:?}");
    }
    assert!(seen > 0, "a line of buttons");
    for (tool, part) in [("rename", "name"), ("link", "choice")] {
        edit_tool(&mut rt, "map", tool);
        let area = by_key(&rt, &format!("map/{part}"))
            .expect("the box is open")
            .rect;
        assert!(
            area[0] >= -0.5 && area[0] + area[2] <= 390.5,
            "{part}: {area:?}"
        );
        assert!(
            area[1] >= -0.5 && area[1] + area[3] <= 844.5,
            "{part}: {area:?}"
        );
        press(&mut rt, Key::Escape);
    }
}

/// `GRE-021`: when the application does not move a node, the view says so and shows it where it was.
#[test]
fn gre021_a_refusal_is_shown_and_said() {
    let mut rt = desk((1000.0, 700.0));
    let at = place(&mut rt, "log");
    rt.state.takes = false;
    announced(&mut rt);
    drag(&mut rt, at, (at.0 + 20.0, at.1 + 120.0));
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(heard(&mut rt, &GraphMessages::default().refused));
    rt.state.map.select(None);
    settle(&mut rt);
    click_at(&mut rt, at);
    assert_eq!(chosen(&rt.state), Some("log"));
}

/// `GRE-012`: Ctrl as well as Cmd with Z and Y takes a change back and makes it again.
#[test]
fn gre012_both_keys_go_back_and_forth() {
    for mac in [false, true] {
        let mut rt = desk((1000.0, 700.0));
        enter_pane(&mut rt);
        choose(&mut rt, "log");
        press(&mut rt, Key::Delete);
        let count = |rt: &Runtime<Desk>| rt.state.history.now().nodes().len();
        assert_eq!(count(&rt), 3);
        enter_pane(&mut rt);
        command_on(&mut rt, mac, 'z', false);
        assert_eq!(count(&rt), 4, "on a Mac: {mac}");
        command_on(&mut rt, mac, 'y', false);
        assert_eq!(count(&rt), 3, "on a Mac: {mac}");
    }
}

/// `GRE-024`: while the other end of a link is asked for, a press in the drawing chooses it.
#[test]
fn gre024_the_end_of_a_link_is_chosen_in_the_drawing() {
    let mut rt = desk((1000.0, 700.0));
    let places = ["net", "cat"].map(|name| (name, place(&mut rt, name)));
    choose(&mut rt, "app");
    edit_tool(&mut rt, "map", "link");
    let cover = by_key(&rt, "map/choice").expect("the list of nodes").rect;
    let beside = |(x, y): (f32, f32)| {
        x < cover[0] || x > cover[0] + cover[2] || y < cover[1] || y > cover[1] + cover[3]
    };
    let free = places.into_iter().find(|(_, at)| beside(*at));
    let (name, at) = free.expect("a node beside the list");
    click_at(&mut rt, at);
    let now = rt.state.history.now();
    assert_eq!(now.links_between(&id("app"), &id(name)).len(), 1, "{name}");
}
