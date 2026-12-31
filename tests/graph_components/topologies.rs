//! `topology-view@v2`: the view of systems, their groups and connections.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{Connection, Health, System, SystemGroup, Topology};
use rune_kit_extended::rune::{El, Key, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    TopologyEvent, TopologySelection, TopologyState, TopologyView,
};

use super::{
    App, PHONE, WINDOW, click, drag, keys, pictures, press, rect, run, settle, shows, spoken, tap,
    typed, within,
};

struct Own {
    map: TopologyState,
    events: Vec<TopologyEvent>,
    data: Loadable<()>,
}

fn shop(api: Health) -> Topology {
    use Health::{Failed, Ok, Unknown, Warning};
    let group = SystemGroup::new;
    let groups = vec![
        group("edge", "Edge"),
        group("eu", "Europe"),
        group("apps", "Applications").within("eu"),
        group("data", "Data").within("eu"),
        group("us", "America"),
    ];
    let system = |id: &str, name: &str, detail: &str, of: &str, health| {
        let system = System::new(id, name, health).detail(detail);
        if of.is_empty() {
            system
        } else {
            system.within(of)
        }
    };
    let systems = vec![
        system("dns", "DNS", "2 zones", "", Ok),
        system("proxy", "Proxy", "nginx", "edge", Ok),
        system("cdn", "Images", "Cache", "edge", Ok),
        system("web", "Website", "12 of 12", "apps", Ok),
        system("api", "Orders API", "latency 2.1 s", "apps", api),
        system("jobs", "Jobs", "4 workers", "apps", Ok),
        system("db", "Orders", "disk is full", "data", Failed),
        system("cache", "Sessions", "Redis", "data", Ok),
        system("search", "Search", "no report", "data", Unknown),
        system("us-web", "Website", "8 of 8", "us", Ok),
        system("us-db", "Copy of orders", "9 min behind", "us", Warning),
        system("mail", "Mail", "external", "", Ok),
    ];
    let link = |id: &str, from: &str, to: &str, name: &str, health| {
        Connection::new(id, from, to, health).name(name)
    };
    let links = vec![
        link("1", "dns", "proxy", "", Ok),
        link("2", "proxy", "web", "https", Ok),
        link("3", "proxy", "us-web", "https", Ok),
        link("4", "proxy", "cdn", "http", Ok),
        link("5", "web", "api", "grpc", Ok),
        link("6", "api", "db", "sql", Failed),
        link("7", "web", "cache", "tcp", Ok),
        link("8", "api", "search", "http", Unknown),
        link("9", "jobs", "db", "sql", Ok),
        link("10", "jobs", "mail", "smtp", Ok),
        link("11", "db", "us-db", "replication", Warning),
        link("12", "us-web", "us-db", "sql", Ok),
    ];
    Topology::new(groups, systems, links).unwrap()
}

fn own() -> Own {
    let mut map = TopologyState::new("map");
    map.set_topology(shop(Health::Warning));
    Own {
        map,
        events: Vec::new(),
        data: Loadable::Ready(()),
    }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    TopologyView::new(
        "Shop",
        |a: &App<Own>| &a.own.map,
        |a: &mut App<Own>| &mut a.own.map,
    )
    .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
    .data(app.own.data.clone())
    .build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

fn part(id: &str) -> TopologySelection {
    TopologySelection::Part(Id::new(id))
}

fn selected(rt: &Runtime<App<Own>>) -> String {
    match rt.state.own.map.selected() {
        Some(TopologySelection::Part(id)) => id.to_string(),
        Some(TopologySelection::Connection(id)) => format!("connection {id}"),
        None => String::new(),
    }
}

fn middle(rt: &Runtime<App<Own>>, id: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, &format!("map/node/{id}"));
    [x + w / 2.0, y + h / 2.0]
}

#[test]
fn tpv_020_every_state_has_its_word_and_the_problems_come_first() {
    let rt = start();
    let said = spoken(&rt);
    for words in [
        "Orders, disk is full, Failed",
        "Search, no report, Unknown",
        "Europe, 1 Failed, 1 Warning, 1 Unknown, 3 Working",
        "1 Failed, 2 Warning, 1 Unknown, 8 Working",
        "7 problems",
    ] {
        assert!(said.contains(words), "{words}");
    }
    let keys = keys(&rt);
    let mut entries = keys.iter().filter(|k| k.starts_with("map/entry/"));
    // The system and the connection that failed.
    assert!(entries.next().unwrap().starts_with("map/entry/part/"));
    assert!(entries.next().unwrap().starts_with("map/entry/link/"));
}

#[test]
fn tpv_021_only_problems_hides_what_works() {
    let mut rt = start();
    click(&mut rt, "map/only-problems");
    assert_eq!(rt.state.own.events, [TopologyEvent::OnlyProblems(true)]);
    for (id, there) in [
        ("db", true),
        ("api", true),
        ("data", true),
        ("web", false),
        ("edge", false),
    ] {
        assert_eq!(shows(&rt, &format!("map/node/{id}")), there, "{id}");
    }
    // The host selects something that is hidden: everything shows again.
    rt.state.own.map.select(Some(&part("web")));
    settle(&mut rt);
    assert!(!rt.state.own.map.only_problems());
    assert!(shows(&rt, "map/node/web"));
    let fine = System::new("a", "A", Health::Ok);
    let fine = Topology::new(vec![], vec![fine], vec![]).unwrap();
    rt.state.own.map.set_topology(fine);
    rt.state.own.map.set_only_problems(true);
    settle(&mut rt);
    assert!(spoken(&rt).contains("No problems"));
}

#[test]
fn tpv_022_a_closed_group_shows_the_counts_of_what_is_in_it() {
    let mut rt = start();
    rt.state.own.map.select(Some(&part("db")));
    settle(&mut rt);
    click(&mut rt, "map/fold/data");
    let folded = TopologyEvent::Folded {
        id: Id::new("data"),
        folded: true,
    };
    let chosen = TopologyEvent::Selected(Some(part("data")));
    assert_eq!(rt.state.own.events, [folded, chosen]);
    assert!(!shows(&rt, "map/node/db") && shows(&rt, "map/node/data"));
    // Its connections are those of the systems in it.
    assert!(shows(&rt, "map/entry/link/5"));
    click(&mut rt, "map/entry/link/5");
    // The connection stands for itself only where both ends show.
    assert_eq!(selected(&rt), "connection 6");
    assert!(shows(&rt, "map/node/db"));
    rt.state.own.map.select(Some(&part("db")));
    rt.state.own.events.clear();
    click(&mut rt, "map/fold");
    // The selected system is hidden, so its group is selected; the application hears of both.
    let now = rt.state.own.map.selected();
    assert_ne!(now, Some(part("db")));
    let told = [TopologyEvent::FoldedAll(true), TopologyEvent::Selected(now)];
    assert_eq!(rt.state.own.events, told);
    assert!(!shows(&rt, "map/node/apps") && shows(&rt, "map/node/eu"));
    click(&mut rt, "map/unfold");
    assert_eq!(rt.state.own.events[2], TopologyEvent::FoldedAll(false));
    assert!(shows(&rt, "map/node/db"));
}

#[test]
fn tpv_023_the_keyboard_reaches_everything() {
    let mut rt = start();
    let [x, y, _, h] = rect(&rt, "map/pane");
    tap(&mut rt, [x + 4.0, y + h - 4.0], 1);
    press(&mut rt, Key::Home);
    let first = selected(&rt);
    assert!(!first.is_empty());
    rt.state.own.map.select(Some(&part("web")));
    settle(&mut rt);
    press(&mut rt, Key::Right);
    let right = selected(&rt);
    assert!(middle(&rt, &right)[0] > middle(&rt, "web")[0], "{right}");
    rt.state.own.map.select(Some(&part("web")));
    settle(&mut rt);
    press(&mut rt, Key::PageUp);
    assert_eq!(selected(&rt), "apps");
    press(&mut rt, typed(" "));
    assert!(rt.state.own.map.is_folded(&Id::new("apps")));
    press(&mut rt, Key::PageDown);
    press(&mut rt, Key::PageDown);
    assert_eq!(selected(&rt), "web");
    press(&mut rt, Key::Enter);
    let last = rt.state.own.events.last();
    assert_eq!(last, Some(&TopologyEvent::Activated(part("web"))));
    press(&mut rt, Key::Escape);
    assert_eq!(selected(&rt), "");
}

#[test]
fn tpv_024_presses_select_systems_groups_and_lines_and_a_drag_only_moves() {
    let mut rt = start();
    let at = middle(&rt, "api");
    tap(&mut rt, at, 2);
    let want = [
        TopologyEvent::Selected(Some(part("api"))),
        TopologyEvent::Activated(part("api")),
    ];
    assert_eq!(rt.state.own.events, want);
    let [x, y, w, _] = rect(&rt, "map/node/eu");
    tap(&mut rt, [x + w / 2.0, y + 8.0], 1);
    assert_eq!(selected(&rt), "eu");
    // Two systems side by side have a straight line between them.
    let link = Connection::new("l", "a", "b", Health::Ok).name("https");
    let systems = ["a", "b"].map(|id| System::new(id, id, Health::Ok));
    let two = Topology::new(vec![], systems.to_vec(), vec![link]).unwrap();
    rt.state.own.map.set_topology(two);
    settle(&mut rt);
    let (a, b) = (middle(&rt, "a"), middle(&rt, "b"));
    tap(&mut rt, [(a[0] + b[0]) / 2.0, a[1] + 3.0], 1);
    assert_eq!(selected(&rt), "connection l");
    assert!(spoken(&rt).contains("a to b, https, Working"));
    rt.state.own.events.clear();
    drag(&mut rt, a, [a[0] + 60.0, a[1] + 30.0]);
    assert_eq!(rt.state.own.events, []);
}

#[test]
fn tpv_025_a_new_report_changes_states_and_nothing_else() {
    let mut rt = start();
    click(&mut rt, "map/natural");
    rt.state.own.map.set_folded(&Id::new("us"), true);
    rt.state.own.map.select(Some(&part("api")));
    settle(&mut rt);
    let before = rect(&rt, "map/node/api");
    rt.state.own.map.set_topology(shop(Health::Failed));
    settle(&mut rt);
    assert_eq!(rect(&rt, "map/node/api"), before);
    assert_eq!(selected(&rt), "api");
    assert!(rt.state.own.map.is_folded(&Id::new("us")));
    assert!(spoken(&rt).contains("Orders API, latency 2.1 s, Failed"));
}

#[test]
fn tpv_026_without_data_the_view_shows_the_presets_and_a_phone_has_room() {
    let mut rt = run(own(), build, false, PHONE);
    within(&rt, 390.0, "the topology");
    rt.state.own.data = Loadable::Failed("no answer".into());
    settle(&mut rt);
    assert!(spoken(&rt).contains("no answer"));
    rt.state.own.data = Loadable::Ready(());
    rt.state.own.map.set_topology(Topology::default());
    settle(&mut rt);
    assert!(!shows(&rt, "map/pane"));
}

#[test]
fn the_pictures_of_a_topology() {
    pictures("topology-plain", own, build, |_| {});
    pictures("topology-selected", own, build, |rt| {
        rt.state.own.map.select(Some(&part("db")));
        rt.state.own.map.set_folded(&Id::new("us"), true);
        settle(rt);
    });
    pictures("topology-problems", own, build, |rt| {
        rt.state.own.map.set_only_problems(true);
        settle(rt);
    });
}
