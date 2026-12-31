//! `graph-editing@v1` in a topology: systems change their group, connections are drawn and named.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Connection, EditHistory, Health, System, SystemGroup, Topology, TopologyChange,
};
use rune_kit_extended::rune::{El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{GraphEdit, TopologySelection, TopologyState, TopologyView};

use super::{
    App, WINDOW, click, command, drag, hold, middle, pictures, press, rect, run, save, settle,
    shows, spoken, tap, write,
};

struct Own {
    map: TopologyState,
    history: EditHistory<Topology>,
}

fn shop(database: Health) -> Topology {
    let system = |id: &str, name: &str, of: &str, health| System::new(id, name, health).within(of);
    Topology::new(
        vec![
            SystemGroup::new("apps", "Applications"),
            SystemGroup::new("data", "Data"),
        ],
        vec![
            system("web", "Website", "apps", Health::Ok),
            system("api", "Orders API", "apps", Health::Warning),
            system("db", "Orders", "data", database),
            System::new("mail", "Mail", Health::Ok),
        ],
        vec![
            Connection::new("1", "web", "api", Health::Ok).name("grpc"),
            Connection::new("2", "api", "db", Health::Ok).name("sql"),
        ],
    )
    .unwrap()
}

fn own() -> Own {
    let history = EditHistory::new(shop(Health::Ok));
    let mut map = TopologyState::new("map");
    map.show(&history);
    Own { map, history }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    TopologyView::new(
        "Shop",
        |a: &App<Own>| &a.own.map,
        |a: &mut App<Own>| &mut a.own.map,
    )
    .on_edit(|a: &mut App<Own>, edit: GraphEdit<TopologyChange>, _| {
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

fn topology(rt: &Runtime<App<Own>>) -> &Topology {
    rt.state.own.history.now()
}

fn group(rt: &Runtime<App<Own>>, id: &str) -> Option<String> {
    let parts = topology(rt).parts();
    let item = &parts.items()[parts.position(&Id::new(id)).unwrap()];
    item.parent().map(ToString::to_string)
}

fn choose(rt: &mut Runtime<App<Own>>, id: &str) {
    let at = middle(rt, &format!("map/node/{id}"));
    tap(rt, at, 1);
    let part = TopologySelection::Part(Id::new(id));
    assert_eq!(rt.state.own.map.selected(), Some(part));
}

/// A point in the title of an open group.
fn title(rt: &Runtime<App<Own>>, id: &str) -> [f32; 2] {
    let [x, y, w, _] = rect(rt, &format!("map/node/{id}"));
    [x + w / 2.0, y + 8.0]
}

#[test]
fn gre_034_a_system_dropped_in_a_group_belongs_to_it() {
    let mut rt = start();
    let (from, to) = (middle(&rt, "map/node/mail"), title(&rt, "data"));
    drag(&mut rt, from, to);
    assert_eq!(group(&rt, "mail").as_deref(), Some("data"));
    // On a system it goes into the group of that system.
    let (from, to) = (middle(&rt, "map/node/mail"), middle(&rt, "map/node/web"));
    drag(&mut rt, from, to);
    assert_eq!(group(&rt, "mail").as_deref(), Some("apps"));
    // Beside all groups it has none.
    let from = middle(&rt, "map/node/mail");
    let [x, y, _, h] = rect(&rt, "map/pane");
    drag(&mut rt, from, [x + 6.0, y + h - 6.0]);
    assert_eq!(group(&rt, "mail"), None);
    for _ in 0..3 {
        command(&mut rt, 'z', false);
    }
    assert_eq!(*topology(&rt), shop(Health::Ok));
}

#[test]
fn gre_035_a_connection_is_drawn_named_and_deleted() {
    let mut rt = start();
    choose(&mut rt, "mail");
    let handle = middle(&rt, "map/link-handle");
    let to = middle(&rt, "map/node/db");
    drag(&mut rt, handle, to);
    let link = topology(&rt).connections().last().unwrap().clone();
    assert_eq!((link.from().as_str(), link.to().as_str()), ("mail", "db"));
    assert_eq!(link.health(), Health::Unknown);
    let entry = "map/entry/link/2";
    click(&mut rt, entry);
    click(&mut rt, "map/edit/rename");
    write(&mut rt, "smtp");
    press(&mut rt, Key::Enter);
    assert!(spoken(&rt).contains("Mail to Orders, smtp"));
    click(&mut rt, "map/edit/delete");
    assert_eq!(topology(&rt).connections().len(), 2);
}

#[test]
fn gre_034_a_group_cannot_go_into_itself_or_into_a_system_it_is_linked_with() {
    let mut rt = start();
    choose(&mut rt, "apps");
    click(&mut rt, "map/edit/place");
    assert!(shows(&rt, "map/choice/to/data") && !shows(&rt, "map/choice/to/apps"));
    assert!(!shows(&rt, "map/choice/top"), "it is there already");
    click(&mut rt, "map/choice/to/data");
    assert_eq!(group(&rt, "apps").as_deref(), Some("data"));
    // Mail gets a connection with the group, and so cannot be in it.
    choose(&mut rt, "mail");
    click(&mut rt, "map/edit/link");
    click(&mut rt, "map/choice/to/data");
    click(&mut rt, "map/edit/place");
    assert!(!shows(&rt, "map/choice/to/apps") && !shows(&rt, "map/choice/to/data"));
    press(&mut rt, Key::Escape);
    let (from, to) = (middle(&rt, "map/node/mail"), title(&rt, "data"));
    hold(&mut rt, from, to);
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert_eq!(group(&rt, "mail"), None);
}

#[test]
fn gre_036_groups_and_systems_are_added_and_a_report_keeps_them() {
    let mut rt = start();
    click(&mut rt, "map/edit/add-group");
    write(&mut rt, "Cloud");
    press(&mut rt, Key::Enter);
    click(&mut rt, "map/edit/add");
    write(&mut rt, "Cache");
    press(&mut rt, Key::Enter);
    assert_eq!(group(&rt, "system-1").as_deref(), Some("group-1"));
    let place = rect(&rt, "map/node/system-1");
    let own = &mut rt.state.own;
    let report = shop(Health::Failed);
    own.history.revise(|now| now.take_report(&report));
    own.map.show(&own.history);
    settle(&mut rt);
    assert!(spoken(&rt).contains("Orders, Failed"));
    assert_eq!(rect(&rt, "map/node/system-1"), place);
    command(&mut rt, 'z', false);
    assert_eq!(topology(&rt).parts().items().len(), 7);
}

#[test]
fn the_pictures_of_editing_a_topology() {
    pictures("topology-edit", own, build, |rt| {
        let part = TopologySelection::Part(Id::new("api"));
        rt.state.own.map.select(Some(&part));
        settle(rt);
    });
    let mut rt = run(own(), build, false, WINDOW);
    let (from, to) = (middle(&rt, "map/node/mail"), title(&rt, "data"));
    hold(&mut rt, from, to);
    save(&mut rt, "topology-edit-into-light", WINDOW);
    let mut rt = run(own(), build, true, WINDOW);
    choose(&mut rt, "mail");
    let handle = middle(&rt, "map/link-handle");
    let to = middle(&rt, "map/node/web");
    hold(&mut rt, handle, to);
    save(&mut rt, "topology-edit-link-dark", WINDOW);
}
