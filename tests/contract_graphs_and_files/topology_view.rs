//! `topology-view@v2`: systems in groups, their states and the view for operators.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{
    BoxSizes, Boxes, Connection, Health, MOST_CONNECTIONS, MOST_SYSTEM_GROUPS, MOST_SYSTEMS,
    System, SystemGroup, Topology, TopologyChange,
};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphEdit, TopologyEvent, TopologySelection, TopologyState, TopologyView,
};
use rune_kit_extended::view::messages::{GraphMessages, Messages};

use crate::support::{click, nodes, press, settle};
use crate::tools::*;

const SIZES: BoxSizes = BoxSizes {
    system: [140.0, 50.0],
    closed: [160.0, 60.0],
    title: 24.0,
    inside: 12.0,
    gap: [40.0, 20.0],
};

fn groups() -> Vec<SystemGroup> {
    vec![
        SystemGroup::new("site", "Site Nord"),
        SystemGroup::new("shop", "Shop").within("site"),
        SystemGroup::new("store", "Storage").within("site"),
    ]
}

fn systems() -> Vec<System> {
    let system =
        |id: &str, name: &str, health, group: &str| System::new(id, name, health).within(group);
    vec![
        system("web", "Web server", Health::Ok, "shop"),
        system("cart", "Basket", Health::Warning, "shop"),
        system("pay", "Payment", Health::Unknown, "shop"),
        system("base", "Database", Health::Failed, "store"),
        system("disk", "Disk", Health::Ok, "store"),
        System::new("mail", "Mail", Health::Ok),
    ]
}

fn connections() -> Vec<Connection> {
    vec![
        Connection::new("c1", "web", "cart", Health::Ok),
        Connection::new("c2", "cart", "base", Health::Failed),
        Connection::new("c3", "web", "base", Health::Ok),
        Connection::new("c4", "base", "disk", Health::Ok).name("Writes"),
        Connection::new("c5", "web", "mail", Health::Ok),
    ]
}

fn shop() -> Topology {
    Topology::new(groups(), systems(), connections()).unwrap()
}

fn at(topology: &Topology, id: &str) -> usize {
    topology.parts().position(&Id::new(id)).unwrap()
}

fn arranged(topology: &Topology, closed: &[&str]) -> Boxes {
    let closed: Vec<usize> = closed.iter().map(|id| at(topology, id)).collect();
    topology
        .arranged(|part| closed.contains(&part), |_| true, SIZES)
        .unwrap()
}

/// The box as left, top, width and height.
fn area(boxes: &Boxes, part: usize) -> Option<[f32; 4]> {
    boxes
        .boxes()
        .iter()
        .find(|(at, _)| *at == part)
        .map(|(_, area)| *area)
}

fn holds(outer: [f32; 4], inner: [f32; 4]) -> bool {
    inner[0] >= outer[0] - 0.01
        && inner[1] >= outer[1] - 0.01
        && inner[0] + inner[2] <= outer[0] + outer[2] + 0.01
        && inner[1] + inner[3] <= outer[1] + outer[3] + 0.01
}

fn apart(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] + a[2] <= b[0] + 0.01
        || b[0] + b[2] <= a[0] + 0.01
        || a[1] + a[3] <= b[1] + 0.01
        || b[1] + b[3] <= a[1] + 0.01
}

/// Checks the boxes and lines of an arrangement as `TPV-010` asks.
fn check(topology: &Topology, boxes: &Boxes) {
    let tree = topology.parts();
    for (place, (a, one)) in boxes.boxes().iter().enumerate() {
        if let Some(parent) = tree.parent(*a) {
            let outer = area(boxes, parent).expect("the group of a part has a box");
            assert!(holds(outer, *one), "{outer:?} does not hold {one:?}");
        }
        for (b, other) in &boxes.boxes()[place + 1..] {
            assert!(
                holds(*one, *other) || holds(*other, *one) || apart(*one, *other),
                "{a} and {b} overlap: {one:?} {other:?}"
            );
        }
    }
    for line in boxes.lines() {
        for (part, area) in boxes.boxes() {
            if topology.is_group(*part) || line.ends.contains(part) {
                continue;
            }
            for pair in line.points.windows(2) {
                for step in 0..=100_u8 {
                    let share = f32::from(step) / 100.0;
                    let x = pair[0][0] + (pair[1][0] - pair[0][0]) * share;
                    let y = pair[0][1] + (pair[1][1] - pair[0][1]) * share;
                    let within = x > area[0] + 0.5
                        && x < area[0] + area[2] - 0.5
                        && y > area[1] + 0.5
                        && y < area[1] + area[3] - 0.5;
                    assert!(!within, "a line of {:?} passes through {part}", line.ends);
                }
            }
        }
    }
}

/// `TPV-010`: groups surround their parts, other boxes do not overlap, and lines pass beside the
/// systems that they do not connect.
#[test]
fn tpv010_groups_surround_their_parts() {
    let topology = shop();
    let boxes = arranged(&topology, &[]);
    assert_eq!(boxes.boxes().len(), 9);
    assert_eq!(boxes.lines().len(), 5);
    check(&topology, &boxes);
}

/// `TPV-011`: the states from worst to best, and a group with the worst one and a count of each.
#[test]
fn tpv011_a_group_has_its_worst_state() {
    use Health::{Failed, Ok, Unknown, Warning};
    assert_eq!(Health::ALL, [Failed, Warning, Unknown, Ok]);
    assert_eq!(
        Health::ALL.map(Health::is_problem),
        [true, true, true, false]
    );
    let topology = shop();
    let (site, store) = (at(&topology, "site"), at(&topology, "store"));
    let counts = |part: usize| Health::ALL.map(|health| topology.count(part, health));
    assert_eq!(topology.health(at(&topology, "shop")), Warning);
    assert_eq!(counts(at(&topology, "shop")), [0, 1, 1, 1]);
    assert_eq!(topology.health(store), Failed);
    // Shop and storage together: groups count what is in the groups below them.
    assert_eq!(topology.health(site), Failed);
    assert_eq!(counts(site), [1, 1, 1, 2]);
    assert_eq!(
        Health::ALL.map(|health| topology.total(health)),
        [1, 1, 1, 3]
    );
    let quiet = vec![
        System::new("a", "A", Unknown).within("g"),
        System::new("b", "B", Ok).within("g"),
    ];
    let quiet = Topology::new(vec![SystemGroup::new("g", "G")], quiet, Vec::new()).unwrap();
    assert_eq!(quiet.health(at(&quiet, "g")), Unknown);
}

/// `TPV-012`: a closed group stands for its systems, and several connections between the same two
/// boxes are one line with the worst state.
#[test]
fn tpv012_connections_lead_to_closed_groups() {
    let topology = shop();
    let (shop, store) = (at(&topology, "shop"), at(&topology, "store"));
    let boxes = arranged(&topology, &["shop", "store"]);
    check(&topology, &boxes);
    for gone in ["web", "cart", "pay", "base", "disk"] {
        assert!(area(&boxes, at(&topology, gone)).is_none(), "{gone}");
    }
    let between: Vec<_> = boxes
        .lines()
        .iter()
        .filter(|line| line.ends.contains(&shop) && line.ends.contains(&store))
        .collect();
    assert_eq!(between.len(), 1);
    assert_eq!(between[0].health, Health::Failed);
    let mut behind = between[0].connections.clone();
    behind.sort_unstable();
    assert_eq!(behind, [1, 2], "the connections c2 and c3");
    // c5 leads from the shop to the mail; c1 and c4 stay within a closed group and have no line.
    assert_eq!(boxes.lines().len(), 2);
}

/// `TPV-013`: bad identities, ends and groups are refused.
#[test]
fn tpv013_bad_topologies_are_refused() {
    let make = |groups: Vec<SystemGroup>, systems: Vec<System>, links: Vec<Connection>| {
        code(Topology::new(groups, systems, links))
    };
    let group = |id: &str| SystemGroup::new(id, id);
    let system = |id: &str| System::new(id, id, Health::Ok);
    let link = |id: &str, from: &str, to: &str| Connection::new(id, from, to, Health::Ok);
    assert_eq!(
        make(vec![], vec![system("a"), system("a")], vec![]),
        "duplicate_id"
    );
    assert_eq!(
        make(vec![group("a"), group("a")], vec![], vec![]),
        "duplicate_id"
    );
    assert_eq!(
        make(vec![group("a")], vec![system("a")], vec![]),
        "duplicate_id"
    );
    let two = || vec![system("a"), system("b")];
    let twice = vec![link("l", "a", "b"), link("l", "b", "a")];
    assert_eq!(make(vec![], two(), twice), "duplicate_id");
    assert_eq!(
        make(vec![], vec![system("a").within("z")], vec![]),
        "unknown_id"
    );
    assert_eq!(make(vec![], two(), vec![link("l", "a", "z")]), "unknown_id");
    assert_eq!(make(vec![], two(), vec![link("l", "z", "a")]), "unknown_id");
    let ring = vec![group("g").within("h"), group("h").within("g")];
    assert_eq!(make(ring, vec![], vec![]), "dependency_cycle");
    let inside = make(vec![group("g").within("a")], vec![system("a")], vec![]);
    assert_ne!(inside, "accepted", "a group does not stand in a system");
}

/// `TPV-013`: 2,000 systems, 500 groups and 5,000 connections are taken, one more of each is not.
#[test]
fn tpv013_the_number_of_parts_is_limited() {
    assert_eq!(
        (MOST_SYSTEMS, MOST_SYSTEM_GROUPS, MOST_CONNECTIONS),
        (2_000, 500, 5_000)
    );
    let make = |groups: usize, systems: usize, links: usize| {
        let groups = (0..groups).map(|at| SystemGroup::new(format!("g{at}"), "Group"));
        let systems = (0..systems).map(|at| System::new(format!("s{at}"), "System", Health::Ok));
        let links = (0..links).map(|at| Connection::new(format!("l{at}"), "s0", "s1", Health::Ok));
        code(Topology::new(
            groups.collect(),
            systems.collect(),
            links.collect(),
        ))
    };
    assert_eq!(make(0, 2_000, 0), "accepted");
    assert_eq!(make(0, 2_001, 0), "limit_exceeded");
    assert_eq!(make(500, 2, 0), "accepted");
    assert_eq!(make(501, 2, 0), "limit_exceeded");
    assert_eq!(make(0, 2, 5_000), "accepted");
    assert_eq!(make(0, 2, 5_001), "limit_exceeded");
}

/// `TPV-010`, `TPV-014`: nested, empty, circular and unconnected topologies are all arranged.
#[test]
fn tpv014_every_topology_is_arranged() {
    let nested: Vec<SystemGroup> = (0..500_usize)
        .map(|at| {
            let group = SystemGroup::new(format!("g{at}"), "Group");
            if at == 0 {
                group
            } else {
                group.within(format!("g{}", at - 1))
            }
        })
        .collect();
    let system = |at: usize| System::new(format!("s{at}"), "System", Health::Ok);
    let ring: Vec<Connection> = (0..40)
        .map(|at| {
            Connection::new(
                format!("l{at}"),
                format!("s{at}"),
                format!("s{}", (at + 1) % 40),
                Health::Ok,
            )
        })
        .collect();
    let complete: Vec<Connection> = (0..12)
        .flat_map(|a| (0..12).filter(move |b| *b != a).map(move |b| (a, b)))
        .map(|(a, b)| {
            Connection::new(
                format!("{a}-{b}"),
                format!("s{a}"),
                format!("s{b}"),
                Health::Ok,
            )
        })
        .collect();
    let shapes = [
        (Vec::new(), Vec::new(), Vec::new()),
        (nested, vec![system(0).within("g499")], Vec::new()),
        (Vec::new(), (0..40).map(system).collect(), ring),
        (Vec::new(), (0..12).map(system).collect(), complete),
        (Vec::new(), (0..300).map(system).collect(), Vec::new()),
    ];
    for (groups, systems, links) in shapes {
        let count = groups.len() + systems.len();
        let topology = Topology::new(groups, systems, links).unwrap();
        let boxes = arranged(&topology, &[]);
        assert_eq!(boxes.boxes().len(), count);
        assert!(
            boxes
                .boxes()
                .iter()
                .all(|(_, area)| area.iter().all(|side| side.is_finite()))
        );
        // `TPV-010` holds for these shapes too.
        check(&topology, &boxes);
    }
}

// The view

struct Desk {
    site: TopologyState,
    events: Vec<TopologyEvent>,
    edits: Vec<TopologyChange>,
    data: Loadable<()>,
    editing: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut site = TopologyView::new("Systems", |s: &Desk| &s.site, |s: &mut Desk| &mut s.site)
        .data(s.data.clone())
        .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if s.editing {
        site = site.on_edit(|s: &mut Desk, edit, _| {
            if let GraphEdit::Proposed(change) = edit {
                s.edits.push(change);
            }
        });
    }
    site.build(s, &kit())
}

fn desk(topology: Topology, size: (f32, f32)) -> Runtime<Desk> {
    let mut site = TopologyState::new("site");
    site.set_topology(topology);
    let desk = Desk {
        site,
        events: Vec::new(),
        edits: Vec::new(),
        data: Loadable::Ready(()),
        editing: false,
    };
    start(desk, view, size)
}

/// Wide enough to hold the whole drawing of the shop.
fn wide() -> Runtime<Desk> {
    desk(shop(), (1800.0, 1000.0))
}

fn card(rt: &Runtime<Desk>, id: &str) -> Option<[f32; 4]> {
    by_key(rt, &format!("site/node/{id}")).map(|e| e.rect)
}

fn part(name: &str) -> TopologySelection {
    TopologySelection::Part(id(name))
}

/// What a screen reader and the texts in the box say about a part.
fn said(rt: &mut Runtime<Desk>, name: &str) -> String {
    let key = format!("site/node/{name}");
    let area = card(rt, name).unwrap_or_else(|| panic!("{name} has no box"));
    let all = nodes(rt);
    let entry = all.iter().find(|n| n["key"] == key.as_str());
    let mut words = entry.map_or_else(String::new, |n| {
        format!("{} {}", n["name"], n["description"])
    });
    for e in live(rt) {
        let (x, y) = middle(e.rect);
        let inside =
            x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3];
        if let (true, Some(text)) = (inside, e.text) {
            words.push(' ');
            words.push_str(&text);
        }
    }
    words
}

/// `TPV-020`, TJ1.1: each state is told by its word, and the list names all problems, the worst
/// first.
#[test]
fn tpv020_states_have_words_and_problems_a_list() {
    let mut rt = wide();
    let words = GraphMessages::default();
    for (name, word) in [
        ("base", &words.health_failed),
        ("cart", &words.health_warning),
        ("pay", &words.health_unknown),
        ("web", &words.health_ok),
    ] {
        let told = said(&mut rt, name).to_lowercase();
        assert!(told.contains(&word.to_lowercase()), "{name}: {told}");
    }
    assert!(by_key(&rt, "site/list").is_some());
    let mut entries: Vec<(f32, String)> = live(&rt)
        .into_iter()
        .filter_map(|e| Some((e.rect[1], e.key?.strip_prefix("site/entry/")?.to_owned())))
        .collect();
    entries.sort_by(|a, b| a.0.total_cmp(&b.0));
    let order: Vec<&str> = entries.iter().map(|(_, id)| id.as_str()).collect();
    let place = |id: &str| order.iter().position(|one| *one == id);
    let places = [place("base"), place("cart"), place("pay")];
    assert!(places.iter().all(Option::is_some), "{order:?}");
    assert!(places.is_sorted(), "{order:?}");
    assert!(
        place("web").is_none() && place("disk").is_none(),
        "{order:?}"
    );
}

/// `TPV-021`, TJ1.2: problems only, with the groups around them; without problems a sentence.
#[test]
fn tpv021_problems_can_be_shown_alone() {
    let mut rt = wide();
    click(&mut rt, "site/only-problems");
    assert!(rt.state.site.only_problems());
    assert!(rt.state.events.contains(&TopologyEvent::OnlyProblems(true)));
    for name in ["base", "cart", "pay", "shop", "store", "site"] {
        assert!(card(&rt, name).is_some(), "{name}");
    }
    for name in ["web", "disk", "mail"] {
        assert!(card(&rt, name).is_none(), "{name}");
    }
    let fine = vec![System::new("a", "Alpha", Health::Ok)];
    rt.state
        .site
        .set_topology(Topology::new(Vec::new(), fine, Vec::new()).unwrap());
    settle(&mut rt);
    assert!(card(&rt, "a").is_none());
    assert!(says(&mut rt, &GraphMessages::default().no_problems));
}

/// `TPV-020`, `TPV-021`: a connection that failed between systems that work is a problem: the list names
/// it, also where only problems show, and a connection that works goes.
#[test]
fn tpv020_a_failed_connection_is_a_problem() {
    let system = |id: &str, name: &str| System::new(id, name, Health::Ok);
    let systems = vec![
        system("a", "Alpha"),
        system("b", "Beta"),
        system("c", "Gamma"),
    ];
    let links = vec![
        Connection::new("l1", "a", "b", Health::Failed).name("Feeds"),
        Connection::new("l2", "b", "c", Health::Ok).name("Writes"),
    ];
    let topology = Topology::new(Vec::new(), systems, links).unwrap();
    let mut rt = desk(topology, (1800.0, 1000.0));
    // A connection is told by its name or by its two ends.
    let listed = |rt: &mut Runtime<Desk>, name: &str, ends: [&str; 2]| {
        let area = by_key(rt, "site/list").expect("the list").rect;
        let all = live(rt).into_iter();
        let mut all = all.filter(|e| {
            let (x, y) = middle(e.rect);
            x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3]
        });
        all.any(|e| {
            let said = [e.text, e.accessible_name];
            said.iter()
                .flatten()
                .any(|text| text.contains(name) || ends.iter().all(|end| text.contains(end)))
        })
    };
    assert!(listed(&mut rt, "Feeds", ["Alpha", "Beta"]));
    assert!(!listed(&mut rt, "Writes", ["Beta", "Gamma"]));
    click(&mut rt, "site/only-problems");
    assert!(listed(&mut rt, "Feeds", ["Alpha", "Beta"]));
    assert!(!says(&mut rt, "Writes"));
    assert!(!says(&mut rt, &GraphMessages::default().no_problems));
}

/// `TPV-022`, TJ2.2: a closed group shows how many of its systems have each problem, and closing it
/// is reported.
#[test]
fn tpv022_a_closed_group_counts_its_problems() {
    let many = |from: usize, to: usize, health: Health| {
        (from..to).map(move |at| System::new(format!("s{at}"), "System", health).within("g"))
    };
    let systems = many(0, 2, Health::Failed)
        .chain(many(2, 5, Health::Warning))
        .chain(many(5, 9, Health::Unknown))
        .chain(many(9, 15, Health::Ok));
    let group = vec![SystemGroup::new("g", "Hall")];
    let mut rt = desk(
        Topology::new(group, systems.collect(), Vec::new()).unwrap(),
        (1800.0, 1000.0),
    );
    click(&mut rt, "site/fold/g");
    assert!(rt.state.site.is_folded(&id("g")));
    let wanted = TopologyEvent::Folded {
        id: id("g"),
        folded: true,
    };
    assert_eq!(rt.state.events.iter().filter(|e| **e == wanted).count(), 1);
    assert!(card(&rt, "s0").is_none());
    let told = said(&mut rt, "g");
    for count in ['2', '3', '4'] {
        assert!(told.contains(count), "{count} in {told}");
    }
}

/// `TPV-022`: the buttons for all groups report what they do.
#[test]
fn tpv022_all_groups_close_and_open() {
    let mut rt = wide();
    let words = GraphMessages::default();
    let names = [
        &words.tree_fold,
        &words.tree_hide,
        &words.tree_unfold,
        &words.tree_show,
    ];
    let mut seen = Vec::new();
    for name in names.into_iter().chain([&words.tree_fold]) {
        let found = rt.find_all_by_role("button", name);
        let Some(button) = found.first().filter(|_| seen.len() < 2) else {
            continue;
        };
        let at = middle(button.rect);
        click_at(&mut rt, at);
        let last = rt.state.events.iter().rev().find_map(|event| match event {
            TopologyEvent::FoldedAll(folded) => Some(*folded),
            _ => None,
        });
        if let Some(folded) = last.filter(|folded| !seen.contains(folded)) {
            seen.push(folded);
            assert_eq!(rt.state.site.is_folded(&id("shop")), folded);
            assert_eq!(rt.state.site.is_folded(&id("store")), folded);
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, [false, true]);
}

/// `TPV-025`, TJ2.1: a new report changes the states and leaves zoom, place, selection and closed
/// groups.
#[test]
fn tpv025_a_new_report_keeps_the_view() {
    let mut rt = wide();
    click(&mut rt, "site/fold/store");
    let at = middle(card(&rt, "cart").unwrap());
    click_at(&mut rt, at);
    press(&mut rt, letter("+"));
    let (scale, before) = (rt.state.site.scale(), card(&rt, "cart").unwrap());
    let systems = systems()
        .into_iter()
        .map(|system| match system.id().as_str() {
            "cart" => System::new("cart", "Basket", Health::Failed).within("shop"),
            "base" => System::new("base", "Database", Health::Ok).within("store"),
            _ => system,
        });
    let report = Topology::new(groups(), systems.collect(), connections()).unwrap();
    rt.state.site.set_topology(report);
    settle(&mut rt);
    assert!(close(rt.state.site.scale(), scale, 0.000_1));
    let after = card(&rt, "cart").unwrap();
    assert!(close(before[0], after[0], 0.5) && close(before[1], after[1], 0.5));
    assert!(rt.state.site.selected() == Some(part("cart")));
    assert!(rt.state.site.is_folded(&id("store")) && !rt.state.site.is_folded(&id("shop")));
    let failed = GraphMessages::default().health_failed.to_lowercase();
    assert!(said(&mut rt, "cart").to_lowercase().contains(&failed));
}

/// Sixty systems in a row in one group, the last but one failed and the third with a warning.
fn long() -> Topology {
    let systems = (0..60).map(|at| {
        let health = match at {
            2 => Health::Warning,
            58 => Health::Failed,
            _ => Health::Ok,
        };
        System::new(format!("s{at}"), format!("System {at}"), health).within("g")
    });
    let links = (0..59).map(|at| {
        Connection::new(
            format!("l{at}"),
            format!("s{at}"),
            format!("s{}", at + 1),
            Health::Ok,
        )
    });
    let group = vec![SystemGroup::new("g", "Production line")];
    Topology::new(group, systems.collect(), links.collect()).unwrap()
}

/// `TPV-027`, TJ1.1: a drawing that does not fit starts at the worst problem, large enough to read,
/// with the title of the group that is cut still in view.
#[test]
fn tpv027_the_view_starts_at_the_worst_problem() {
    for (size, least) in [((1200.0, 800.0), 0.85), ((390.0, 844.0), 0.999)] {
        let rt = desk(long(), size);
        assert!(rt.state.site.scale() >= least, "{}", rt.state.site.scale());
        let worst = by_key(&rt, "site/node/s58").expect("the failed system is built");
        assert!(
            close(worst.visible[2], worst.rect[2], 1.0)
                && close(worst.visible[3], worst.rect[3], 1.0),
            "{:?} in {size:?}",
            worst.rect
        );
        let title = live(&rt).into_iter().find(|e| {
            e.text
                .as_deref()
                .is_some_and(|text| text.contains("Production"))
                && e.visible[2] > 20.0
                && e.visible[3] > 5.0
        });
        assert!(title.is_some(), "the title of the group in {size:?}");
    }
}

/// `TPV-023`, TJ3.1: the keyboard reaches each system, group and connection.
#[test]
fn tpv023_the_keyboard_reaches_everything() {
    let mut rt = wide();
    enter_pane(&mut rt);
    let mut seen = vec![part("web")];
    let mut next = 0;
    while next < seen.len() {
        let from = seen[next].clone();
        for key in [
            Key::Up,
            Key::Down,
            Key::Left,
            Key::Right,
            Key::Home,
            Key::End,
        ] {
            rt.state.site.select(Some(&from));
            tap_key(&mut rt, key);
            if let Some(now) = rt.state.site.selected().filter(|now| !seen.contains(now)) {
                seen.push(now);
            }
        }
        next += 1;
    }
    for name in [
        "site", "shop", "store", "web", "cart", "pay", "base", "disk", "mail",
    ] {
        assert!(seen.contains(&part(name)), "{name}");
    }
    for name in ["c1", "c2", "c3", "c4", "c5"] {
        assert!(
            seen.contains(&TopologySelection::Connection(id(name))),
            "{name}"
        );
    }
}

/// `TPV-023`: Space closes and opens a group, Enter reports that something is opened.
#[test]
fn tpv023_space_folds_and_enter_opens() {
    let mut rt = wide();
    enter_pane(&mut rt);
    rt.state.site.select(Some(&part("shop")));
    settle(&mut rt);
    for folded in [true, false] {
        press(&mut rt, letter(" "));
        assert_eq!(rt.state.site.is_folded(&id("shop")), folded);
    }
    for selection in [
        part("shop"),
        part("base"),
        TopologySelection::Connection(id("c2")),
    ] {
        rt.state.site.select(Some(&selection));
        settle(&mut rt);
        rt.state.events.clear();
        press(&mut rt, Key::Enter);
        assert!(rt.state.events == [TopologyEvent::Activated(selection)]);
    }
}

/// Two systems side by side with one line between them.
fn pair() -> Topology {
    let systems = vec![
        System::new("left", "Left", Health::Ok),
        System::new("right", "Right", Health::Ok),
    ];
    let link = vec![Connection::new("line", "left", "right", Health::Ok)];
    Topology::new(Vec::new(), systems, link).unwrap()
}

/// `TPV-024`: a press selects a system, a group or a line; a drag only moves the picture.
#[test]
fn tpv024_presses_select_and_drags_move_the_picture() {
    let mut rt = desk(pair(), (1200.0, 800.0));
    let (left, right) = (card(&rt, "left").unwrap(), card(&rt, "right").unwrap());
    click_at(&mut rt, middle(left));
    assert!(rt.state.events == [TopologyEvent::Selected(Some(part("left")))]);
    rt.state.events.clear();
    // The line leads from box to box: its middle is the middle between the two.
    let (a, b) = (middle(left), middle(right));
    click_at(&mut rt, (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1)));
    let line = TopologySelection::Connection(id("line"));
    assert!(
        rt.state
            .events
            .contains(&TopologyEvent::Selected(Some(line)))
    );
    rt.state.site.select(None);
    settle(&mut rt);
    rt.state.events.clear();
    let before = card(&rt, "left").unwrap();
    let from = middle(before);
    drag(&mut rt, from, (from.0 + 80.0, from.1 + 50.0));
    let after = card(&rt, "left").unwrap();
    assert!(after[0] > before[0] + 20.0 && after[1] > before[1] + 10.0);
    assert!(rt.state.events.is_empty() && rt.state.site.selected().is_none());
    let mut rt = wide();
    let [x, y, ..] = card(&rt, "site").unwrap();
    click_at(&mut rt, (x + 3.0, y + 3.0));
    assert!(rt.state.site.selected() == Some(part("site")));
}

/// `TPV-031`: with editing on, a drag puts a system into a group and a double press asks for a name;
/// a press still selects.
#[test]
fn tpv031_editing_replaces_the_drag_and_the_double_press() {
    let systems = vec![
        System::new("a", "Alpha", Health::Ok),
        System::new("b", "Beta", Health::Ok).within("g"),
    ];
    let group = vec![SystemGroup::new("g", "Hall")];
    let mut rt = desk(
        Topology::new(group, systems, Vec::new()).unwrap(),
        (1200.0, 800.0),
    );
    rt.state.editing = true;
    settle(&mut rt);
    let from = middle(card(&rt, "a").unwrap());
    let [x, y, width, _] = card(&rt, "g").unwrap();
    drag(&mut rt, from, (x + width / 2.0, y + 6.0));
    assert!(
        matches!(&rt.state.edits[..], [TopologyChange::Place { id: moved, within }]
            if *moved == id("a") && *within == Some(id("g")))
    );
    rt.state.events.clear();
    let at = middle(card(&rt, "b").unwrap());
    click_at(&mut rt, at);
    assert!(rt.state.events == [TopologyEvent::Selected(Some(part("b")))]);
    double_at(&mut rt, at);
    assert!(by_key(&rt, "site/name").is_some(), "a field for the name");
    assert!(
        !rt.state
            .events
            .contains(&TopologyEvent::Activated(part("b")))
    );
}

/// `TPV-026`: loading, empty and failed data show in place of the drawing.
#[test]
fn tpv026_other_states_replace_the_drawing() {
    let words = Messages::default();
    let mut rt = wide();
    for (data, role, name) in [
        (Loadable::Loading, "status", words.loading.clone()),
        (Loadable::Empty, "status", words.empty.clone()),
        (
            Loadable::Failed("No answer".into()),
            "alert",
            words.failed.clone(),
        ),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(is_named(&rt, role, &name), "{name}");
        assert!(
            card(&rt, "web").is_none(),
            "{name}: the drawing still shows"
        );
    }
    assert!(says(&mut rt, "No answer"));
}

/// `TPV-026`: in a window of 390 points the drawing keeps room. The contract gives no number; at
/// least a quarter of the window is asked for here.
#[test]
fn tpv026_a_phone_leaves_room_for_the_drawing() {
    let rt = desk(shop(), (390.0, 844.0));
    let area = pane(&rt).visible;
    assert!(area[2] >= 300.0 && area[3] >= 844.0 / 4.0, "{area:?}");
}
