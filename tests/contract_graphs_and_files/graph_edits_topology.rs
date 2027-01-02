//! `graph-editing@v1` in the topology view.

use rune_kit_extended::model::graph::{
    Connection, EditHistory, Health, System, SystemGroup, Topology, TopologyChange,
};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphEdit, TopologyEvent, TopologySelection, TopologyState, TopologyView,
};

use crate::support::{click, press, settle, swipe};
use crate::tools::*;

struct Desk {
    site: TopologyState,
    history: EditHistory<Topology>,
    events: Vec<TopologyEvent>,
    proposed: Vec<TopologyChange>,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    TopologyView::new("Systems", |s: &Desk| &s.site, |s: &mut Desk| &mut s.site)
        .on_event(|s: &mut Desk, event, _| s.events.push(event))
        .on_edit(|s: &mut Desk, edit, _| {
            match edit {
                GraphEdit::Proposed(change) => {
                    s.history
                        .apply(&change)
                        .expect("only what fits is proposed");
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
            s.site.show(&s.history);
        })
        .build(s, &kit())
}

/// A hall with two systems and a room in it, and two systems beside it.
fn plant() -> Topology {
    let groups = vec![
        SystemGroup::new("hall", "Hall"),
        SystemGroup::new("room", "Room").within("hall"),
    ];
    let systems = vec![
        System::new("web", "Web", Health::Ok).within("hall"),
        System::new("pay", "Payment", Health::Ok).within("hall"),
        System::new("base", "Database", Health::Ok).within("room"),
        System::new("mail", "Mail", Health::Ok),
        System::new("disk", "Disk", Health::Ok),
    ];
    let links = vec![Connection::new("c1", "web", "pay", Health::Ok)];
    Topology::new(groups, systems, links).unwrap()
}

fn desk(size: (f32, f32)) -> Runtime<Desk> {
    let history = EditHistory::new(plant());
    let mut site = TopologyState::new("site");
    site.set_overview(Some(false));
    site.show(&history);
    let desk = Desk {
        site,
        history,
        events: Vec::new(),
        proposed: Vec::new(),
    };
    start(desk, view, size)
}

fn wide() -> Runtime<Desk> {
    desk((1600.0, 1000.0))
}

fn card(rt: &Runtime<Desk>, id: &str) -> [f32; 4] {
    by_key(rt, &format!("site/node/{id}"))
        .unwrap_or_else(|| panic!("{id} has no box"))
        .rect
}

/// A place in the title of a group, where no system stands.
fn title(rt: &Runtime<Desk>, id: &str) -> (f32, f32) {
    let [x, y, width, _] = card(rt, id);
    (x + width / 2.0, y + 6.0)
}

fn part(name: &str) -> TopologySelection {
    TopologySelection::Part(id(name))
}

fn choose(rt: &mut Runtime<Desk>, what: &TopologySelection) {
    rt.state.site.select(Some(what));
    settle(rt);
}

fn within(s: &Desk, name: &str) -> Option<String> {
    let parts = s.history.now().parts();
    let item = &parts.items()[parts.position(&id(name)).expect("the part is there")];
    item.parent().map(|parent| parent.as_str().to_owned())
}

fn link<'a>(s: &'a Desk, from: &str, to: &str) -> Option<&'a Connection> {
    let all = s.history.now().connections().iter();
    let mut all = all.filter(|one| {
        let ends = [one.from().as_str(), one.to().as_str()];
        ends == [from, to] || ends == [to, from]
    });
    all.next()
}

/// `GRE-034`, GJ4.1: a drop on a group puts a system or a group into it, a drop beside all groups
/// takes it out.
#[test]
fn gre034_systems_and_groups_go_in_and_out() {
    let mut rt = wide();
    let (from, to) = (middle(card(&rt, "mail")), title(&rt, "hall"));
    hold(&mut rt, from, to);
    assert!(
        by_key(&rt, "site/landing").is_some(),
        "`GRE-022`: the landing place is marked"
    );
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(within(&rt.state, "mail").as_deref(), Some("hall"));
    for name in ["web", "room"] {
        let mut rt = wide();
        let from = if name == "room" {
            title(&rt, name)
        } else {
            middle(card(&rt, name))
        };
        let area = pane(&rt).visible;
        let boxes = ["hall", "mail", "disk"].map(|one| card(&rt, one));
        let free = |x: f32, y: f32| {
            boxes.iter().all(|b| {
                x < b[0] - 15.0
                    || x > b[0] + b[2] + 15.0
                    || y < b[1] - 15.0
                    || y > b[1] + b[3] + 15.0
            })
        };
        // Places beside everything, forty points away from the edges of the pane.
        let columns = (0..20_u8).map(|at| area[0] + 40.0 + (area[2] - 80.0) * f32::from(at) / 19.0);
        let places = columns.flat_map(|x| {
            (0..20_u8).map(move |at| (x, area[1] + 40.0 + (area[3] - 80.0) * f32::from(at) / 19.0))
        });
        let to = places
            .into_iter()
            .find(|(x, y)| free(*x, *y))
            .expect("a free place");
        drag(&mut rt, from, to);
        assert_eq!(within(&rt.state, name), None, "{name}");
        assert_eq!(rt.state.proposed.len(), 1);
    }
    assert_eq!(within(&rt.state, "base").as_deref(), Some("room"));
}

/// `GRE-034`, `GRE-022`: a group does not go into itself or into a group in it.
#[test]
fn gre034_a_group_does_not_go_into_itself() {
    let mut rt = wide();
    let (from, to) = (title(&rt, "hall"), title(&rt, "room"));
    drag(&mut rt, from, to);
    assert!(rt.state.proposed.is_empty());
    choose(&mut rt, &part("hall"));
    edit_tool(&mut rt, "site", "place");
    for name in ["hall", "room", "web"] {
        assert!(
            by_key(&rt, &format!("site/choice/to/{name}")).is_none(),
            "{name} is offered"
        );
    }
}

/// `GRE-024`, `GRE-034`: a system goes into a group and out of it with buttons and a list.
#[test]
fn gre024_systems_are_placed_without_a_drag() {
    let mut rt = wide();
    choose(&mut rt, &part("mail"));
    edit_tool(&mut rt, "site", "place");
    assert!(
        by_key(&rt, "site/choice/to/web").is_none(),
        "nothing stands in a system"
    );
    click(&mut rt, "site/choice/to/room");
    assert_eq!(within(&rt.state, "mail").as_deref(), Some("room"));
    choose(&mut rt, &part("mail"));
    edit_tool(&mut rt, "site", "place");
    click(&mut rt, "site/choice/top");
    assert_eq!(within(&rt.state, "mail"), None);
    assert_eq!(rt.state.proposed.len(), 2);
}

/// `GRE-035`, `GRE-036`, GJ4.1: a connection is drawn from the handle, gets a name and is deleted. Its
/// state is unknown.
#[test]
fn gre035_connections_are_drawn_named_and_deleted() {
    let mut rt = wide();
    choose(&mut rt, &part("mail"));
    let handle = by_key(&rt, "site/link-handle")
        .expect("a handle beside the system")
        .rect;
    let to = middle(card(&rt, "disk"));
    drag(&mut rt, middle(handle), to);
    let made = link(&rt.state, "mail", "disk").expect("a connection");
    assert_eq!((made.health(), made.title()), (Health::Unknown, None));
    let line = TopologySelection::Connection(made.id().clone());
    enter_pane(&mut rt);
    choose(&mut rt, &line);
    press(&mut rt, Key::Function(2));
    write_over(&mut rt, "site/name/0", "Stores");
    press(&mut rt, Key::Enter);
    assert_eq!(
        link(&rt.state, "mail", "disk").unwrap().title(),
        Some("Stores")
    );
    enter_pane(&mut rt);
    choose(&mut rt, &line);
    press(&mut rt, Key::Delete);
    assert!(link(&rt.state, "mail", "disk").is_none());
    assert!(link(&rt.state, "web", "pay").is_some());
    assert_eq!(rt.state.proposed.len(), 3);
}

/// `GRE-024`, `GRE-035`: a connection is made, named and deleted with buttons.
#[test]
fn gre035_connections_need_no_drag() {
    let mut rt = wide();
    choose(&mut rt, &part("mail"));
    edit_tool(&mut rt, "site", "link");
    click(&mut rt, "site/choice/to/web");
    let made = link(&rt.state, "mail", "web")
        .expect("a connection")
        .id()
        .clone();
    let line = TopologySelection::Connection(made);
    choose(&mut rt, &line);
    edit_tool(&mut rt, "site", "rename");
    write_over(&mut rt, "site/name/0", "Sends");
    press(&mut rt, Key::Enter);
    assert_eq!(
        link(&rt.state, "mail", "web").unwrap().title(),
        Some("Sends")
    );
    choose(&mut rt, &line);
    edit_tool(&mut rt, "site", "delete");
    assert!(link(&rt.state, "mail", "web").is_none());
}

/// `GRE-036`, `GRE-027`: new systems and groups are added with buttons; a new system has an unknown
/// state. After one is deleted, a part that is there is selected, or the view reports that none is.
#[test]
fn gre036_parts_are_added_and_deleted() {
    let mut rt = wide();
    rt.state.site.select(None);
    settle(&mut rt);
    edit_tool(&mut rt, "site", "add");
    let new = {
        let now = rt.state.history.now();
        let items = now.parts().items();
        let old = ["hall", "room", "web", "pay", "base", "mail", "disk"];
        let at = items
            .iter()
            .position(|item| !old.contains(&item.id().as_str()));
        let at = at.expect("a new system");
        assert!(!now.is_group(at));
        assert_eq!(now.health(at), Health::Unknown);
        items[at].id().clone()
    };
    press(&mut rt, Key::Escape);
    edit_tool(&mut rt, "site", "add-group");
    let now = rt.state.history.now();
    let groups = (0..now.parts().items().len())
        .filter(|at| now.is_group(*at))
        .count();
    assert_eq!(groups, 3);
    press(&mut rt, Key::Escape);
    enter_pane(&mut rt);
    choose(&mut rt, &TopologySelection::Part(new.clone()));
    rt.state.events.clear();
    press(&mut rt, Key::Delete);
    let now = rt.state.history.now();
    assert!(now.parts().position(&new).is_none());
    match rt.state.site.selected() {
        Some(TopologySelection::Part(one)) => assert!(now.parts().position(&one).is_some()),
        Some(TopologySelection::Connection(one)) => {
            assert!(now.connections().iter().any(|link| *link.id() == one));
        }
        None => assert!(rt.state.events.contains(&TopologyEvent::Selected(None))),
    }
}

/// `GRE-023`: a finger moves the selected system only; elsewhere it moves the picture.
#[test]
fn gre023_a_finger_moves_only_the_selected_system() {
    let mut rt = wide();
    let (from, to) = (middle(card(&rt, "mail")), title(&rt, "hall"));
    swipe(&mut rt, from, to, 10.0);
    settle(&mut rt);
    assert!(rt.state.proposed.is_empty());
    let mut rt = wide();
    choose(&mut rt, &part("mail"));
    swipe(&mut rt, from, to, 20.0);
    settle(&mut rt);
    assert_eq!(within(&rt.state, "mail").as_deref(), Some("hall"));
}

/// `GRE-040`: a phone has every button of the topology, in the line or in its menu.
#[test]
fn gre040_a_phone_has_all_buttons() {
    let needed = [
        "undo",
        "redo",
        "add",
        "add-group",
        "rename",
        "link",
        "place",
        "delete",
    ];
    for size in [(1600.0, 1000.0), (390.0, 844.0)] {
        let mut rt = desk(size);
        choose(&mut rt, &part("web"));
        let there = edit_tools(&mut rt, "site");
        for tool in needed {
            assert!(there.iter().any(|one| one == tool), "{tool} in {there:?}");
        }
    }
}

/// `GRE-029`, `GRE-025`: a double press gives a name, Enter opens the system in the application.
#[test]
fn gre029_enter_still_opens() {
    let mut rt = wide();
    enter_pane(&mut rt);
    choose(&mut rt, &part("mail"));
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert!(rt.state.events == [TopologyEvent::Activated(part("mail"))]);
    rt.state.events.clear();
    let at = middle(card(&rt, "disk"));
    double_at(&mut rt, at);
    write_over(&mut rt, "site/name/0", "Store");
    press(&mut rt, Key::Enter);
    let parts = rt.state.history.now().parts();
    assert_eq!(
        parts.items()[parts.position(&id("disk")).unwrap()].name(),
        "Store"
    );
    assert!(
        !rt.state
            .events
            .contains(&TopologyEvent::Activated(part("disk")))
    );
}
