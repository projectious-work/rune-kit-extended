//! `network-layouts@v1`: the view of a large network.

use rune_kit_extended::model::base::{Id, Loadable, ModelError};
use rune_kit_extended::model::graph::{ArrangeWork, Arrangement, Direction, Network, NetworkNode};
use rune_kit_extended::rune::{El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{NetworkMapEvent, NetworkMapState, NetworkMapView};

use super::{App, WINDOW, click, pictures, press, rect, run, settle, shows, spoken, tap, typed};

const TEAMS: [&str; 7] = [
    "Checkout", "Search", "Accounts", "Delivery", "Billing", "Reports", "Platform",
];

struct Own {
    map: NetworkMapState,
    events: Vec<NetworkMapEvent>,
    data: Loadable<()>,
}

/// Packages of teams: most links stay within a team.
fn packages(count: usize, how: Arrangement) -> Network {
    let nodes = (0..count).map(|i| {
        let team = TEAMS[i % TEAMS.len()];
        NetworkNode::new(
            format!("p{i}"),
            format!("{} {}", team.to_lowercase(), i / 7),
        )
        .group(team)
    });
    let mut links = Vec::new();
    for i in 7..count {
        let own = i % 7 + 7 * ((i / 7) / 3);
        links.push((i, if own == i { i - 7 } else { own }));
        if i % 5 == 0 {
            links.push((i, (i * 31) % (i / 2 + 1)));
        }
    }
    let id = |i: usize| Id::new(format!("p{i}"));
    let links: Vec<_> = links.into_iter().map(|(a, b)| (id(a), id(b))).collect();
    Network::new(nodes.collect(), &links, how).unwrap()
}

fn small() -> Network {
    let node = |id: &str, name: &str| NetworkNode::new(id, name);
    let link = |a: &str, b: &str| (Id::new(a), Id::new(b));
    let nodes = vec![
        node("web", "Web shop").group("Front"),
        node("api", "Order API").group("Back"),
        node("db", "Database").group("Back"),
        node("alone", "Archive"),
    ];
    let links = [link("web", "api"), link("api", "db"), link("db", "db")];
    Network::new(nodes, &links, Arrangement::Layers(Direction::Right)).unwrap()
}

fn own(network: Network) -> Own {
    let mut map = NetworkMapState::new("net");
    map.set_network(network);
    Own {
        map,
        events: Vec::new(),
        data: Loadable::Ready(()),
    }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    NetworkMapView::new(
        "Packages",
        |a: &App<Own>| &a.own.map,
        |a: &mut App<Own>| &mut a.own.map,
    )
    .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
    .data(app.own.data.clone())
    .build(app, kit)
}

fn start(network: Network) -> Runtime<App<Own>> {
    run(own(network), build, false, WINDOW)
}

fn selected(rt: &Runtime<App<Own>>) -> String {
    let id = rt.state.own.map.selected();
    id.map_or_else(String::new, ToString::to_string)
}

/// The pane, focused without a selection.
fn focus(rt: &mut Runtime<App<Own>>) {
    let [x, y, _, h] = rect(rt, "net/pane");
    tap(rt, [x + 4.0, y + h - 4.0], 1);
}

#[test]
fn nwl_020_a_press_selects_once_and_a_double_press_opens() {
    let mut rt = start(small());
    let [x, y, w, _] = rect(&rt, "net/name/1");
    // The dot stands above its name.
    let dot = [x + w / 2.0, y - 6.0];
    tap(&mut rt, dot, 1);
    let api = Id::new("api");
    assert_eq!(selected(&rt), "api");
    let chosen = NetworkMapEvent::Selected(Some(api.clone()));
    assert_eq!(rt.state.own.events, [chosen]);
    tap(&mut rt, dot, 2);
    assert_eq!(rt.state.own.events[1..], [NetworkMapEvent::Activated(api)]);
    focus(&mut rt);
    assert_eq!(selected(&rt), "");
}

#[test]
fn nwl_021_the_keyboard_reaches_every_node_and_opens_it() {
    let mut rt = start(small());
    focus(&mut rt);
    for (key, want) in [
        (Key::Home, "web"),
        (Key::Right, "api"),
        (Key::Right, "db"),
        (Key::Left, "api"),
        (Key::End, "alone"),
    ] {
        press(&mut rt, key);
        assert_eq!(selected(&rt), want);
    }
    press(&mut rt, Key::Enter);
    let last = rt.state.own.events.last();
    assert_eq!(last, Some(&NetworkMapEvent::Activated(Id::new("alone"))));
    press(&mut rt, Key::Escape);
    assert_eq!(selected(&rt), "");
    let scale = rt.state.own.map.scale();
    press(&mut rt, typed("+"));
    assert!(rt.state.own.map.scale() > scale);
    press(&mut rt, typed("0"));
    assert_eq!(rt.state.own.map.scale(), scale);
}

#[test]
fn nwl_022_the_search_lists_what_it_finds_and_enter_goes_through_it() {
    let mut rt = start(small());
    click(&mut rt, "net/query");
    press(&mut rt, typed("a"));
    // "Order API", "Database" and "Archive".
    assert!(spoken(&rt).contains("3 found"), "{}", spoken(&rt));
    for want in ["api", "db", "alone", "api"] {
        press(&mut rt, Key::Enter);
        assert_eq!(selected(&rt), want);
    }
    press(&mut rt, typed("xyz"));
    assert!(spoken(&rt).contains("Nothing found"));
}

#[test]
fn nwl_023_the_list_says_what_the_selected_node_is_linked_with() {
    let mut rt = start(small());
    let all = spoken(&rt);
    assert!(all.contains("4 nodes, 3 links"), "{all}");
    assert!(all.contains("Web shop, Front"));
    click(&mut rt, "net/entry/1");
    let near = spoken(&rt);
    assert!(near.contains("Linked with Order API"), "{near}");
    // The direction of each link stands before the name.
    assert!(near.contains("from Web shop, Front"), "{near}");
    assert!(near.contains("to "), "{near}");
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    assert!(shows(&rt, "net/entry/0") && shows(&rt, "net/entry/2"));
    assert!(!shows(&rt, "net/entry/3"));
    rt.state.own.map.select(Some(&Id::new("alone")));
    settle(&mut rt);
    assert!(spoken(&rt).contains("Archive is linked with nothing"));
}

#[test]
fn nwl_024_the_overview_map_shows_where_part_is_outside_and_can_be_switched() {
    let mut rt = start(packages(300, Arrangement::Forces));
    assert!(!shows(&rt, "net/overview"));
    for _ in 0..4 {
        click(&mut rt, "net/in");
    }
    assert!(shows(&rt, "net/overview"));
    // A press in its corner brings that corner of the network to the pane.
    let [x, y, w, h] = rect(&rt, "net/overview");
    tap(&mut rt, [x + 8.0, y + 8.0], 1);
    let first = super::keys(&rt);
    let [x, y] = [x + w - 8.0, y + h - 8.0];
    tap(&mut rt, [x, y], 1);
    assert_ne!(first, super::keys(&rt));
    assert_eq!(rt.state.own.events, []);
    click(&mut rt, "net/overview-toggle");
    assert!(!shows(&rt, "net/overview"));
    click(&mut rt, "net/fit");
    click(&mut rt, "net/overview-toggle");
    assert!(shows(&rt, "net/overview"));
}

#[test]
fn nwl_025_ten_thousand_nodes_build_few_elements() {
    let mut rt = start(packages(10_000, Arrangement::Rings));
    let built = rt.elements().len();
    assert!(built < 600, "{built}");
    focus(&mut rt);
    press(&mut rt, Key::End);
    assert_eq!(selected(&rt), "p9999");
}

#[test]
fn nwl_026_bad_data_is_refused_with_a_code() {
    let nodes = |ids: &[&str]| ids.iter().map(|i| NetworkNode::new(*i, *i)).collect();
    let how = Arrangement::Circle;
    let twice = Network::new(nodes(&["a", "a"]), &[], how);
    assert_eq!(twice, Err(ModelError::DuplicateId { id: Id::new("a") }));
    let link = [(Id::new("a"), Id::new("b"))];
    let unknown = Network::new(nodes(&["a"]), &link, how);
    assert_eq!(unknown, Err(ModelError::UnknownId { id: Id::new("b") }));
    for (weight, error) in [
        (f32::NAN, ModelError::NonFinite { index: 0 }),
        (-1.0, ModelError::InvalidDomain),
    ] {
        let node = NetworkNode::new("a", "a").weight(weight);
        assert_eq!(Network::new(vec![node], &[], how), Err(error));
    }
    let many = (0..101).map(|i| NetworkNode::new(format!("{i}"), "n").group(format!("{i}")));
    let limit = "network_groups";
    let refused = Network::new(many.collect(), &[], how);
    assert_eq!(refused, Err(ModelError::LimitExceeded { limit }));
}

#[test]
fn nwl_027_without_data_the_view_shows_the_presets() {
    let mut rt = start(Network::default());
    assert!(!shows(&rt, "net/pane"));
    rt.state.own.data = Loadable::Failed("no answer".into());
    settle(&mut rt);
    assert!(spoken(&rt).contains("no answer"));
}

#[test]
fn nwl_028_a_new_network_keeps_the_selection_that_is_still_there() {
    let mut rt = start(small());
    rt.state.own.map.select(Some(&Id::new("db")));
    rt.state.own.map.set_network(small());
    assert_eq!(selected(&rt), "db");
    rt.state.own.map.set_network(Network::default());
    assert_eq!(selected(&rt), "");
    settle(&mut rt);
}

#[test]
fn the_pictures_of_a_network() {
    pictures(
        "network-forces",
        || own(packages(420, Arrangement::Forces)),
        build,
        |_| {},
    );
    pictures(
        "network-selected",
        || own(packages(420, Arrangement::Forces)),
        build,
        |rt| {
            rt.state.own.map.select(Some(&Id::new("p21")));
            settle(rt);
            click(rt, "net/in");
            click(rt, "net/in");
        },
    );
    for (name, how) in [
        ("network-layers", Arrangement::Layers(Direction::Right)),
        ("network-rings", Arrangement::Rings),
        ("network-circle", Arrangement::Circle),
    ] {
        pictures(name, move || own(packages(70, how)), build, |_| {});
    }
}

#[test]
#[allow(clippy::disallowed_methods)] // The time is what is tested.
fn nwl_015_no_step_is_long_where_one_node_is_far_larger() {
    let mut sizes = vec![[8.0, 8.0]; 10_000];
    sizes[0] = [1_000.0, 1_000.0];
    let links: Vec<_> = (1..10_000).map(|n| [0, n]).collect();
    let mut work = ArrangeWork::new(Arrangement::Forces, &sizes, &links, [8.0, 8.0]).unwrap();
    let mut longest = std::time::Duration::ZERO;
    let mut ended = false;
    while !ended {
        let start = std::time::Instant::now();
        ended = work.advance(1);
        longest = longest.max(start.elapsed());
    }
    assert!(longest.as_secs() < 5, "{longest:?}");
}
