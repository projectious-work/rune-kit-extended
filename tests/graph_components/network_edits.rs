//! `graph-editing@v1` in a large network: nodes and links by dragging, by keys and from a list.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Arrangement, Direction, EditHistory, Network, NetworkChange, NetworkNode,
};
use rune_kit_extended::rune::{El, Key, Mods, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{GraphEdit, NetworkMapState, NetworkMapView};

use super::{
    App, PHONE, WINDOW, click, command, drag, hold, pictures, press, press_with, rect, run, save,
    settle, shows, spoken, tap, write,
};

struct Own {
    map: NetworkMapState,
    history: EditHistory<Network>,
}

fn own() -> Own {
    let node = |id: &str, name: &str, group: &str| NetworkNode::new(id, name).group(group);
    let link = |a: &str, b: &str| (Id::new(a), Id::new(b));
    let nodes = vec![
        node("web", "Web shop", "Front"),
        node("app", "Phone app", "Front"),
        node("api", "Order API", "Back"),
        node("db", "Database", "Back"),
        node("mail", "Mail", "Other"),
    ];
    let links = [
        link("web", "api"),
        link("app", "api"),
        link("api", "db"),
        link("api", "mail"),
    ];
    let how = Arrangement::Layers(Direction::Right);
    let history = EditHistory::new(Network::new(nodes, &links, how).unwrap());
    let mut map = NetworkMapState::new("net");
    map.show(&history);
    Own { map, history }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    NetworkMapView::new(
        "Packages",
        |a: &App<Own>| &a.own.map,
        |a: &mut App<Own>| &mut a.own.map,
    )
    .on_edit(|a: &mut App<Own>, edit: GraphEdit<NetworkChange>, _| {
        match edit {
            GraphEdit::Proposed(change) => a.own.history.apply(&change).unwrap(),
            GraphEdit::Undo => assert!(a.own.history.undo()),
            GraphEdit::Redo => assert!(a.own.history.redo()),
            _ => {}
        }
        a.own.map.show(&a.own.history);
    })
    .build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

fn network(rt: &Runtime<App<Own>>) -> &Network {
    rt.state.own.history.now()
}

/// The dot of a node in the window: above its name.
fn dot(rt: &Runtime<App<Own>>, id: &str) -> [f32; 2] {
    let at = network(rt).position(&Id::new(id)).unwrap();
    let [x, y, w, _] = rect(rt, &format!("net/name/{at}"));
    [x + w / 2.0, y - 8.0]
}

fn choose(rt: &mut Runtime<App<Own>>, id: &str) {
    let at = dot(rt, id);
    tap(rt, at, 1);
    assert_eq!(rt.state.own.map.selected(), Some(&Id::new(id)));
}

fn has(rt: &Runtime<App<Own>>, from: &str, to: &str) -> bool {
    let network = network(rt);
    let at = |id: &str| network.position(&Id::new(id)).unwrap();
    network.directions(at(from), at(to))[0]
}

#[test]
fn gre_032_a_node_follows_the_pointer_and_the_others_stay() {
    let mut rt = start();
    let (from, still) = (dot(&rt, "mail"), dot(&rt, "api"));
    let to = [from[0] + 60.0, from[1] + 90.0];
    hold(&mut rt, from, to);
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 3.0;
    assert!(near(dot(&rt, "mail"), to), "while it is held");
    assert!(!rt.state.own.history.can_undo());
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert!(near(dot(&rt, "mail"), to) && near(dot(&rt, "api"), still));
    assert_eq!(rt.state.own.map.selected(), Some(&Id::new("mail")));
    command(&mut rt, 'z', false);
    assert!(near(dot(&rt, "mail"), from) && near(dot(&rt, "api"), still));
    assert!(!rt.state.own.history.can_undo(), "one drag is one step");
}

#[test]
fn gre_033_a_link_is_drawn_from_the_handle() {
    let mut rt = start();
    // Only what is linked with the selected node keeps its name.
    let (own, to) = (dot(&rt, "web"), dot(&rt, "db"));
    choose(&mut rt, "web");
    let [x, y, w, h] = rect(&rt, "net/link-handle");
    let handle = [x + w / 2.0, y + h / 2.0];
    drag(&mut rt, handle, to);
    assert!(has(&rt, "web", "db"));
    // Into the empty, to itself or once more is no link.
    let count = network(&rt).links().len();
    for to in [[to[0], to[1] + 200.0], own, to] {
        drag(&mut rt, handle, to);
    }
    assert_eq!(network(&rt).links().len(), count);
}

#[test]
fn gre_033_links_come_and_go_from_a_list() {
    let mut rt = start();
    choose(&mut rt, "web");
    click(&mut rt, "net/edit/link");
    let said = spoken(&rt);
    assert!(said.contains("Link Web shop with") && said.contains("Mail, Other"));
    assert!(!shows(&rt, "net/choice/to/api"), "it is linked already");
    write(&mut rt, "data");
    press(&mut rt, Key::Enter);
    assert!(has(&rt, "web", "db"));
    if shows(&rt, "net/edit/unlink") {
        click(&mut rt, "net/edit/unlink");
    } else {
        click(&mut rt, "net/edit/tools/more");
        click(&mut rt, "net/edit/tools/menu/unlink");
    }
    assert!(!shows(&rt, "net/choice/to/mail"));
    click(&mut rt, "net/choice/to/db");
    assert!(!has(&rt, "web", "db"));
}

#[test]
fn gre_024_nodes_are_named_added_moved_and_deleted_by_keys() {
    let mut rt = start();
    choose(&mut rt, "mail");
    press(&mut rt, Key::Function(2));
    write(&mut rt, "Letters");
    press(&mut rt, Key::Enter);
    let at = network(&rt).position(&Id::new("mail")).unwrap();
    assert_eq!(network(&rt).nodes()[at].name(), "Letters");
    assert_eq!(network(&rt).nodes()[at].group_name(), Some("Other"));
    press(&mut rt, Key::Insert);
    write(&mut rt, "Queue");
    press(&mut rt, Key::Enter);
    assert!(has(&rt, "mail", "node-1"));
    assert_eq!(rt.state.own.map.selected(), Some(&Id::new("node-1")));
    let before = network(&rt).middle(5).unwrap();
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Down, alt);
    assert!(network(&rt).middle(5).unwrap()[1] > before[1]);
    press(&mut rt, Key::Delete);
    assert_eq!(network(&rt).nodes().len(), 5);
    assert_eq!(rt.state.own.map.selected(), None);
}

/// A group that lost its last node is not picked out any more: nothing stays pale because of it, also
/// when a node of that group comes back.
#[test]
fn gre_015_a_group_without_nodes_is_not_picked_out_any_more() {
    let mut rt = start();
    click(&mut rt, "net/group/2");
    choose(&mut rt, "mail");
    click(&mut rt, "net/edit/delete");
    assert!(!shows(&rt, "net/group/2"));
    let picked = |rt: &Runtime<App<Own>>, at: usize| {
        let all = spoken(rt);
        let (_, entry) = all.split_once(&format!("\"net/group/{at}\"")).unwrap();
        entry.split('}').next().unwrap().contains("\"checked\"")
    };
    assert!(!picked(&rt, 0) && !picked(&rt, 1));
    // One that is still there stays picked out.
    click(&mut rt, "net/group/1");
    choose(&mut rt, "db");
    click(&mut rt, "net/edit/delete");
    assert!(picked(&rt, 1));
}

/// Undoing an arrangement shows all of the network again, like the arrangement itself.
#[test]
fn gre_032_an_arrangement_that_is_undone_fits_the_pane() {
    let mut rt = start();
    let before = dot(&rt, "web");
    let own = &mut rt.state.own;
    let rings = own.history.now().rearrange(Arrangement::Rings).unwrap();
    let change = NetworkChange::Arrange(rings.finish().places());
    own.history.apply(&change).unwrap();
    own.map.show(&own.history);
    settle(&mut rt);
    choose(&mut rt, "api");
    click(&mut rt, "net/in");
    rt.state.own.map.select(None);
    settle(&mut rt);
    click(&mut rt, "net/edit/undo");
    let after = dot(&rt, "web");
    let near = |i: usize| (before[i] - after[i]).abs() < 2.0;
    assert!(near(0) && near(1), "{before:?} {after:?}");
}

#[test]
fn the_pictures_of_editing_a_network() {
    let select = |rt: &mut Runtime<App<Own>>, id: &str| {
        let [x, y, _, h] = rect(rt, "net/pane");
        tap(rt, [x + 2.0, y + h - 2.0], 1);
        rt.state.own.map.select(Some(&Id::new(id)));
        settle(rt);
    };
    pictures("network-edit", own, build, |rt| select(rt, "api"));
    pictures("network-edit-name", own, build, |rt| {
        select(rt, "db");
        press(rt, Key::Function(2));
    });
    let mut rt = run(own(), build, false, WINDOW);
    let to = dot(&rt, "db");
    choose(&mut rt, "web");
    let [x, y, w, h] = rect(&rt, "net/link-handle");
    hold(&mut rt, [x + w / 2.0, y + h / 2.0], to);
    save(&mut rt, "network-edit-link-light", WINDOW);
    let mut rt = run(own(), build, true, PHONE);
    select(&mut rt, "mail");
    click(&mut rt, "net/edit/tools/more");
    save(&mut rt, "network-edit-menu-phone-dark", PHONE);
}
