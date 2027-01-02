//! `graph-editing@v1` in the topology view.

use rune_kit_extended::model::graph::{
    Connection, EditHistory, Health, System, SystemGroup, Topology, TopologyChange,
};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphEdit, TopologyEvent, TopologySelection, TopologyState, TopologyView,
};
use rune_kit_extended::view::messages::GraphMessages;

use crate::support::{click, press, settle, swipe};
use crate::tools::*;

struct Desk {
    site: TopologyState,
    history: EditHistory<Topology>,
    events: Vec<TopologyEvent>,
    proposed: Vec<TopologyChange>,
    /// Whether the application makes the changes that are proposed.
    takes: bool,
    editing: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let view = TopologyView::new("Systems", |s: &Desk| &s.site, |s: &mut Desk| &mut s.site)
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
    desk_of(plant(), size)
}

fn desk_of(topology: Topology, size: (f32, f32)) -> Runtime<Desk> {
    let history = EditHistory::new(topology);
    let mut site = TopologyState::new("site");
    site.set_overview(Some(false));
    site.show(&history);
    let desk = Desk {
        site,
        history,
        events: Vec::new(),
        proposed: Vec::new(),
        takes: true,
        editing: true,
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

/// `GRE-020`: without editing there are no buttons, no field for a name and no marks, and no key and no
/// drag changes anything.
#[test]
fn gre020_without_editing_nothing_of_it_shows() {
    let mut rt = wide();
    rt.state.editing = false;
    settle(&mut rt);
    let from = middle(card(&rt, "mail"));
    enter_pane(&mut rt);
    choose(&mut rt, &part("mail"));
    hold(&mut rt, from, (from.0 + 30.0, from.1 + 90.0));
    let marks = ["site/landing", "site/link-handle"];
    assert!(marks.iter().all(|mark| by_key(&rt, mark).is_none()));
    rt.pointer_up(from.0 + 30.0, from.1 + 90.0);
    settle(&mut rt);
    choose(&mut rt, &part("mail"));
    for key in [Key::Insert, Key::Delete, Key::Backspace, Key::Function(2)] {
        press(&mut rt, key);
    }
    assert!(rt.state.proposed.is_empty());
    let keys = live(&rt).into_iter().filter_map(|e| e.key);
    let of_editing: Vec<String> = keys
        .filter(|key| key.starts_with("site/edit") || key.starts_with("site/name"))
        .collect();
    assert!(of_editing.is_empty(), "{of_editing:?}");
}

/// `GRE-040`: on a phone the line of buttons stands below the drawing, and the boxes for a name and a
/// target stay in the window.
#[test]
fn gre040_the_boxes_stay_in_a_phone() {
    let mut rt = desk((390.0, 844.0));
    choose(&mut rt, &part("mail"));
    let drawing = pane(&rt).visible;
    let line = live(&rt).into_iter().filter(|e| {
        let key = e.key.as_deref().unwrap_or("");
        e.role == "button" && e.visible[2] > 1.0 && key.starts_with("site/edit/")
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
        edit_tool(&mut rt, "site", tool);
        let area = by_key(&rt, &format!("site/{part}"))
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

/// `GRE-021`: when the application does not make a change, the view shows what was there and says so.
#[test]
fn gre021_a_refusal_is_shown_and_said() {
    let mut rt = wide();
    rt.state.takes = false;
    let (from, to) = (middle(card(&rt, "mail")), title(&rt, "hall"));
    announced(&mut rt);
    drag(&mut rt, from, to);
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(heard(&mut rt, &GraphMessages::default().refused));
    let (mail, hall) = (middle(card(&rt, "mail")), card(&rt, "hall"));
    let within = mail.0 > hall[0]
        && mail.0 < hall[0] + hall[2]
        && mail.1 > hall[1]
        && mail.1 < hall[1] + hall[3];
    assert!(!within, "the mail still stands beside the hall");
}

/// `GRE-022`: while a system is dragged over a group, the view says in words that it would land there.
#[test]
fn gre022_the_landing_place_is_said() {
    let mut rt = wide();
    let (from, to) = (middle(card(&rt, "mail")), title(&rt, "hall"));
    let before = words(&mut rt);
    announced(&mut rt);
    hold(&mut rt, from, to);
    let mut told = announced(&mut rt);
    let now = words(&mut rt).into_iter();
    told.extend(now.filter(|text| !before.contains(text)));
    assert!(told.iter().any(|text| text.contains("Hall")), "{told:?}");
    rt.cancel_pointer();
}

/// `GRE-034`, `GRE-024`: nothing goes into a group that it is connected with: the group is not offered,
/// and a drop on it proposes nothing.
#[test]
fn gre034_a_connected_group_is_not_offered() {
    let groups = vec![
        SystemGroup::new("hall", "Hall"),
        SystemGroup::new("lab", "Lab"),
    ];
    let systems = vec![
        System::new("web", "Web", Health::Ok).within("hall"),
        System::new("base", "Database", Health::Ok).within("lab"),
        System::new("mail", "Mail", Health::Ok),
    ];
    let links = vec![Connection::new("c1", "mail", "hall", Health::Ok)];
    let topology = Topology::new(groups, systems, links).unwrap();
    let mut rt = desk_of(topology, (1600.0, 1000.0));
    let (from, to) = (middle(card(&rt, "mail")), title(&rt, "hall"));
    drag(&mut rt, from, to);
    assert!(rt.state.proposed.is_empty());
    choose(&mut rt, &part("mail"));
    edit_tool(&mut rt, "site", "place");
    assert!(by_key(&rt, "site/choice/to/lab").is_some());
    assert!(by_key(&rt, "site/choice/to/hall").is_none());
}

/// `GRE-024`: while the other end of a connection is asked for, a press in the drawing chooses it.
#[test]
fn gre024_the_end_of_a_connection_is_chosen_in_the_drawing() {
    let mut rt = wide();
    choose(&mut rt, &part("mail"));
    edit_tool(&mut rt, "site", "link");
    let cover = by_key(&rt, "site/choice").expect("the list of parts").rect;
    let beside = |(x, y): (f32, f32)| {
        x < cover[0] || x > cover[0] + cover[2] || y < cover[1] || y > cover[1] + cover[3]
    };
    let all = ["disk", "web", "pay", "base"].map(|name| (name, middle(card(&rt, name))));
    let free = all.into_iter().find(|(_, at)| beside(*at));
    let (name, at) = free.expect("a system beside the list");
    click_at(&mut rt, at);
    assert!(link(&rt.state, "mail", name).is_some(), "{name}");
}
