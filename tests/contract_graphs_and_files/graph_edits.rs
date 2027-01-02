//! `graph-editing@v1`, the model: changes of hierarchies, networks and topologies and their history.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Arrangement, Connection, Direction, EditHistory, Editable, Health, MOST_GRAPH_NAME,
    MOST_TREE_ITEMS, Network, NetworkChange, NetworkNode, PlacedLink, PlacedNode, System,
    SystemGroup, Topology, TopologyChange, Tree, TreeChange, TreeItem,
};

use crate::tools::{code, id};

// Everything that a model shows, as words to compare.

fn tree_words(tree: &Tree) -> Vec<String> {
    let children = (0..tree.items().len()).map(|at| tree.children(at).to_vec());
    let items = tree.items().iter().zip(children);
    let mut all: Vec<String> = items
        .map(|(item, below)| {
            let parent = item.parent().map(Id::as_str);
            format!(
                "{} {} {:?} {parent:?} {below:?}",
                item.id().as_str(),
                item.name(),
                item.second_line()
            )
        })
        .collect();
    all.push(format!("{:?}", tree.roots()));
    all
}

fn network_words(network: &Network) -> Vec<String> {
    let nodes = network.nodes().iter().enumerate().map(|(at, node)| {
        let (middle, group) = (network.middle(at), node.group_name());
        format!(
            "{} {} {group:?} {middle:?}",
            node.id().as_str(),
            node.name()
        )
    });
    let links = network
        .links()
        .iter()
        .enumerate()
        .map(|(at, ends)| format!("{ends:?} {:?}", network.way(at)));
    nodes.chain(links).collect()
}

fn topology_words(topology: &Topology) -> Vec<String> {
    let mut all = tree_words(topology.parts());
    for at in 0..topology.parts().items().len() {
        all.push(format!(
            "{} {:?}",
            topology.is_group(at),
            topology.health(at)
        ));
    }
    for link in topology.connections() {
        let (from, to) = (link.from().as_str(), link.to().as_str());
        all.push(format!(
            "{} {from} {to} {:?} {:?}",
            link.id().as_str(),
            link.health(),
            link.title()
        ));
    }
    all
}

/// Applies the change, checks that it does something, and takes it back.
fn back<G: Editable>(make: impl Fn() -> G, words: impl Fn(&G) -> Vec<String>, change: &G::Change) {
    let before = words(&make());
    let mut model = make();
    let inverse = model.apply(change).expect("the change is accepted");
    let after = words(&model);
    assert_ne!(before, after);
    model.apply(&inverse).expect("the change back is accepted");
    assert_eq!(words(&model), before);
    let mut history = EditHistory::new(make());
    history.apply(change).unwrap();
    assert!(history.can_undo() && history.undo());
    assert_eq!(words(history.now()), before);
    assert!(history.can_redo() && history.redo());
    assert_eq!(words(history.now()), after);
}

/// Checks that the change is refused with this code, if one is named, and leaves no trace.
fn refused<G: Editable>(
    make: impl Fn() -> G,
    words: impl Fn(&G) -> Vec<String>,
    change: &G::Change,
    wanted: Option<&str>,
) {
    let before = words(&make());
    let mut model = make();
    let answer = code(model.apply(change));
    assert_ne!(answer, "accepted");
    if let Some(wanted) = wanted {
        assert_eq!(answer, wanted);
    }
    assert_eq!(words(&model), before);
    let mut history = EditHistory::new(make());
    assert!(history.apply(change).is_err());
    assert!(!history.can_undo() && !history.can_redo());
    assert_eq!(words(history.now()), before);
}

fn team() -> Tree {
    let below = |id: &str, name: &str, parent: &str| TreeItem::new(id, name).below(parent);
    let items = vec![
        TreeItem::new("ann", "Ann").detail("Head"),
        below("bob", "Bob", "ann").detail("Sales"),
        below("dan", "Dan", "ann"),
        below("cleo", "Cleo", "bob"),
        below("carl", "Carl", "bob").detail("North"),
        below("eva", "Eva", "dan"),
        below("fay", "Fay", "carl"),
    ];
    Tree::new(items).unwrap()
}

fn packages() -> Network {
    let node = |id: &str, name: &str, group: &str| NetworkNode::new(id, name).group(group);
    let nodes = vec![
        node("app", "Application", "Programs"),
        node("log", "Logger", "Tools"),
        node("cat", "Catalog", "Tools"),
        NetworkNode::new("net", "Transport"),
    ];
    let pair = |a: &str, b: &str| (id(a), id(b));
    let links = [
        pair("app", "log"),
        pair("log", "cat"),
        pair("cat", "net"),
        pair("log", "net"),
    ];
    Network::new(nodes, &links, Arrangement::Layers(Direction::Right)).unwrap()
}

fn plant() -> Topology {
    let groups = vec![
        SystemGroup::new("site", "Site"),
        SystemGroup::new("shop", "Shop").within("site"),
        SystemGroup::new("lab", "Lab"),
    ];
    let systems = vec![
        System::new("web", "Web", Health::Ok).within("shop"),
        System::new("pay", "Payment", Health::Failed).within("shop"),
        System::new("base", "Database", Health::Warning).within("site"),
        System::new("mail", "Mail", Health::Ok),
    ];
    let links = vec![
        Connection::new("c1", "web", "pay", Health::Failed).name("Pays"),
        Connection::new("c2", "pay", "base", Health::Warning),
        Connection::new("c3", "base", "mail", Health::Ok).name("Sends"),
    ];
    Topology::new(groups, systems, links).unwrap()
}

/// `GRE-010`, GJ1.2: each change of a hierarchy can be taken back, also the removal of a branch.
#[test]
fn gre010_changes_of_a_hierarchy_go_back() {
    let place = |name: &str, parent: Option<&str>, before: Option<&str>| TreeChange::Place {
        id: id(name),
        parent: parent.map(id),
        before: before.map(id),
    };
    let rename = TreeChange::Rename {
        id: id("carl"),
        name: "Karl".into(),
        detail: None,
    };
    let changes = [
        team().added("Gus", Some("New".into()), Some(&id("dan"))),
        team().added("Gus", None, None),
        TreeChange::Remove(vec![id("bob")]),
        TreeChange::Remove(vec![id("eva"), id("carl")]),
        TreeChange::Remove(vec![id("ann")]),
        place("carl", Some("dan"), Some("eva")),
        place("carl", Some("dan"), None),
        place("carl", Some("bob"), Some("cleo")),
        place("bob", None, Some("ann")),
        place("bob", None, None),
        rename,
    ];
    for change in &changes {
        back(team, tree_words, change);
    }
}

/// `GRE-010`: each change of a network can be taken back, with the lines and places of what was
/// deleted.
#[test]
fn gre010_changes_of_a_network_go_back() {
    let now = packages();
    let arranged = now
        .rearrange(Arrangement::Circle)
        .unwrap()
        .finish()
        .places();
    let changes = [
        now.added(
            "Parser",
            Some("Base".into()),
            Some(&id("net")),
            [700.0, 90.0],
        ),
        now.added("Parser", None, None, [700.0, 90.0]),
        now.linked(&id("app"), &id("net")),
        NetworkChange::Remove {
            nodes: vec![id("log")],
            links: Vec::new(),
        },
        NetworkChange::Remove {
            nodes: Vec::new(),
            links: vec![1, 2],
        },
        NetworkChange::Remove {
            nodes: vec![id("app")],
            links: vec![2],
        },
        NetworkChange::Move {
            nodes: vec![(id("cat"), [33.0, 210.0])],
            ways: Vec::new(),
        },
        NetworkChange::Rename {
            id: id("net"),
            name: "Cable".into(),
            group: Some("Base".into()),
        },
        NetworkChange::Rename {
            id: id("log"),
            name: "Logger".into(),
            group: None,
        },
        NetworkChange::Arrange(arranged),
    ];
    for change in &changes {
        back(packages, network_words, change);
    }
}

/// `GRE-010`: each change of a topology can be taken back, with the states and connections of what
/// was deleted.
#[test]
fn gre010_changes_of_a_topology_go_back() {
    let now = plant();
    let remove = |parts: &[&str], connections: &[&str]| TopologyChange::Remove {
        parts: parts.iter().copied().map(id).collect(),
        connections: connections.iter().copied().map(id).collect(),
    };
    let place = |name: &str, within: Option<&str>| TopologyChange::Place {
        id: id(name),
        within: within.map(id),
    };
    let changes = [
        now.added_system("Cache", Some(&id("shop"))),
        now.added_system("Cache", None),
        now.added_group("Hall", Some(&id("site"))),
        now.connected(&id("web"), &id("mail")),
        remove(&["pay"], &[]),
        remove(&["site"], &[]),
        remove(&["mail"], &["c1"]),
        remove(&[], &["c2"]),
        place("mail", Some("shop")),
        place("shop", Some("lab")),
        place("base", None),
        TopologyChange::Rename {
            id: id("shop"),
            name: "Store".into(),
        },
        TopologyChange::Label {
            id: id("c2"),
            name: Some("Reads".into()),
        },
        TopologyChange::Label {
            id: id("c1"),
            name: None,
        },
    ];
    for change in &changes {
        back(plant, topology_words, change);
    }
}

/// `GRE-010`: deleting a branch deletes all below it, and one undo brings all of it back.
#[test]
fn gre010_a_deleted_branch_comes_back_whole() {
    let mut history = EditHistory::new(team());
    history.apply(&TreeChange::Remove(vec![id("bob")])).unwrap();
    let left: Vec<&str> = history
        .now()
        .items()
        .iter()
        .map(|item| item.id().as_str())
        .collect();
    // Bob, Cleo, Carl and Fay are gone.
    assert_eq!(left, ["ann", "dan", "eva"]);
    history.undo();
    assert_eq!(tree_words(history.now()), tree_words(&team()));
}

/// `GRE-011`: a change of a hierarchy with one piece that does not fit is refused as a whole.
#[test]
fn gre011_a_hierarchy_refuses_the_whole_change() {
    let good = || TreeItem::new("new", "New").below("ann");
    let add = |second: TreeItem| TreeChange::Add(vec![(7, good()), (8, second)]);
    let place = |name: &str, parent: &str, before: Option<&str>| TreeChange::Place {
        id: id(name),
        parent: Some(id(parent)),
        before: before.map(id),
    };
    let rename = |name: &str| TreeChange::Rename {
        id: id(name),
        name: "X".into(),
        detail: None,
    };
    for (change, wanted) in [
        (add(TreeItem::new("eva", "Eva")), Some("duplicate_id")),
        (add(TreeItem::new("new", "Twice")), Some("duplicate_id")),
        (
            add(TreeItem::new("other", "Other").below("nobody")),
            Some("unknown_id"),
        ),
        (
            add(TreeItem::new("other", "Other").below("other")),
            Some("dependency_cycle"),
        ),
        (
            TreeChange::Remove(vec![id("eva"), id("nobody")]),
            Some("unknown_id"),
        ),
        (place("nobody", "ann", None), Some("unknown_id")),
        (place("eva", "nobody", None), Some("unknown_id")),
        (place("eva", "ann", Some("nobody")), Some("unknown_id")),
        // Cleo is not below Dan, so that nothing can stand before Cleo there.
        (place("eva", "dan", Some("cleo")), None),
        (place("bob", "fay", None), Some("dependency_cycle")),
        (place("bob", "bob", None), Some("dependency_cycle")),
        (rename("nobody"), Some("unknown_id")),
    ] {
        refused(team, tree_words, &change, wanted);
    }
}

fn placed(name: &str, middle: [f32; 2], at: usize) -> PlacedNode {
    PlacedNode {
        at,
        node: NetworkNode::new(name, name),
        middle,
    }
}

/// `GRE-011`: a change of a network with one piece that does not fit is refused as a whole.
#[test]
fn gre011_a_network_refuses_the_whole_change() {
    let add = |second: PlacedNode, to: &str| NetworkChange::Add {
        nodes: vec![placed("new", [10.0, 10.0], 4), second],
        links: vec![PlacedLink {
            at: 4,
            from: id("new"),
            to: id(to),
            way: Vec::new(),
        }],
    };
    let other = || placed("other", [50.0, 50.0], 5);
    let remove = |node: &str, link: usize| NetworkChange::Remove {
        nodes: vec![id(node)],
        links: vec![link],
    };
    let moved = |second: &str, place: [f32; 2]| NetworkChange::Move {
        nodes: vec![(id("app"), [1.0, 1.0]), (id(second), place)],
        ways: Vec::new(),
    };
    for (change, wanted) in [
        (
            add(placed("app", [50.0, 50.0], 5), "app"),
            Some("duplicate_id"),
        ),
        (add(other(), "nobody"), Some("unknown_id")),
        (add(placed("other", [f32::NAN, 0.0], 5), "app"), None),
        (remove("nobody", 0), Some("unknown_id")),
        (remove("app", 4), None),
        (moved("nobody", [0.0, 0.0]), Some("unknown_id")),
        (moved("log", [f32::INFINITY, 0.0]), None),
        (
            NetworkChange::Rename {
                id: id("nobody"),
                name: "X".into(),
                group: None,
            },
            Some("unknown_id"),
        ),
        (packages().linked(&id("app"), &id("nobody")), None),
    ] {
        refused(packages, network_words, &change, wanted);
    }
}

/// `GRE-011`: a change of a topology with one piece that does not fit is refused as a whole.
#[test]
fn gre011_a_topology_refuses_the_whole_change() {
    let good = || System::new("new", "New", Health::Ok);
    let add = |second: System, to: &str| TopologyChange::Add {
        groups: Vec::new(),
        systems: vec![(4, good()), (5, second)],
        connections: vec![(3, Connection::new("c9", "new", to, Health::Ok))],
    };
    let other = || System::new("other", "Other", Health::Ok);
    let place = |name: &str, within: &str| TopologyChange::Place {
        id: id(name),
        within: Some(id(within)),
    };
    let remove = |part: &str, link: &str| TopologyChange::Remove {
        parts: vec![id(part)],
        connections: vec![id(link)],
    };
    for (change, wanted) in [
        (
            add(System::new("web", "Web", Health::Ok), "web"),
            Some("duplicate_id"),
        ),
        (add(other().within("nobody"), "web"), Some("unknown_id")),
        (add(other(), "nobody"), Some("unknown_id")),
        (remove("nobody", "c1"), Some("unknown_id")),
        (remove("mail", "c8"), Some("unknown_id")),
        (place("nobody", "shop"), Some("unknown_id")),
        (place("mail", "nobody"), Some("unknown_id")),
        // `GRE-034`: a group does not go into itself, and nothing stands in a system (`TPV-013`).
        (place("site", "shop"), Some("dependency_cycle")),
        (place("site", "site"), Some("dependency_cycle")),
        (place("mail", "web"), None),
        (
            TopologyChange::Rename {
                id: id("nobody"),
                name: "X".into(),
            },
            Some("unknown_id"),
        ),
        (
            TopologyChange::Label {
                id: id("c8"),
                name: None,
            },
            Some("unknown_id"),
        ),
    ] {
        refused(plant, topology_words, &change, wanted);
    }
}

/// `GRE-011`: a name has up to 500 letters, in all three models.
#[test]
fn gre011_names_have_a_limit() {
    assert_eq!(MOST_GRAPH_NAME, 500);
    // Letters of two bytes, so that a count of bytes would refuse them.
    let (fits, long) = ("ä".repeat(500), "ä".repeat(501));
    let tree = |name: &str| TreeChange::Rename {
        id: id("eva"),
        name: name.into(),
        detail: None,
    };
    let net = |name: &str| NetworkChange::Rename {
        id: id("app"),
        name: name.into(),
        group: None,
    };
    let part = |name: &str| TopologyChange::Rename {
        id: id("web"),
        name: name.into(),
    };
    let label = |name: &str| TopologyChange::Label {
        id: id("c1"),
        name: Some(name.into()),
    };
    assert_eq!(code(team().apply(&tree(&fits))), "accepted");
    assert_eq!(code(packages().apply(&net(&fits))), "accepted");
    assert_eq!(code(plant().apply(&part(&fits))), "accepted");
    assert_eq!(code(plant().apply(&label(&fits))), "accepted");
    let limit = Some("limit_exceeded");
    refused(team, tree_words, &tree(&long), limit);
    refused(
        team,
        tree_words,
        &team().added(long.clone(), None, None),
        limit,
    );
    refused(packages, network_words, &net(&long), limit);
    refused(plant, topology_words, &part(&long), limit);
    refused(plant, topology_words, &label(&long), limit);
}

/// `GRE-011`: the limits of the models hold for changes: 10,000 entries of a hierarchy, 2,000
/// systems and 500 groups, and not one more.
#[test]
fn gre011_the_limits_hold_for_changes() {
    let count = MOST_TREE_ITEMS - 1;
    let mut tree = Tree::new(
        (0..count)
            .map(|at| TreeItem::new(at.to_string(), "E"))
            .collect(),
    )
    .unwrap();
    let change = tree.added("Last", None, None);
    assert_eq!(code(tree.apply(&change)), "accepted");
    let change = tree.added("One more", None, None);
    assert_eq!(code(tree.apply(&change)), "limit_exceeded");
    assert_eq!(tree.items().len(), 10_000);
    let systems = (0..1_999_usize).map(|at| System::new(format!("s{at}"), "S", Health::Ok));
    let groups = (0..499_usize).map(|at| SystemGroup::new(format!("g{at}"), "G"));
    let mut topology = Topology::new(groups.collect(), systems.collect(), Vec::new()).unwrap();
    for wanted in ["accepted", "limit_exceeded"] {
        let change = topology.added_system("New", None);
        assert_eq!(code(topology.apply(&change)), wanted);
        let change = topology.added_group("New", None);
        assert_eq!(code(topology.apply(&change)), wanted);
    }
}

/// The next of a fixed row of numbers below `most`, so that each run makes the same changes.
fn pick(seed: &mut u64, most: usize) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize % most
}

/// Makes 9,000 changes one after the other and checks that each refused one leaves no trace.
fn many_changes<G: Editable>(
    mut model: G,
    words: impl Fn(&G) -> Vec<String>,
    change: impl Fn(&G, usize, &mut u64) -> G::Change,
) {
    let (mut taken, mut refusals, mut seed) = (0, 0, 11);
    for step in 0..9_000 {
        let next = change(&model, step, &mut seed);
        let before = words(&model);
        if model.apply(&next).is_ok() {
            taken += 1;
        } else {
            refusals += 1;
            assert_eq!(words(&model), before, "step {step}");
        }
    }
    assert!(
        taken > 500 && refusals > 500,
        "{taken} taken, {refusals} refused"
    );
}

/// `GRE-011`, quality (fault tolerance): of 9,000 changes of a hierarchy each refused one leaves no trace.
#[test]
fn gre011_no_refused_change_of_a_hierarchy_leaves_a_trace() {
    let names = ["ann", "bob", "dan", "cleo", "carl", "eva", "fay", "nobody"];
    many_changes(team(), tree_words, |tree, step, seed| {
        let mut name = || id(names[pick(seed, names.len())]);
        let (one, two, three) = (name(), name(), name());
        match pick(seed, 5) {
            0 => TreeChange::Remove(vec![one, id("nobody")]),
            1 | 2 => TreeChange::Place {
                id: one,
                parent: Some(two),
                before: None,
            },
            3 => TreeChange::Place {
                id: one,
                parent: None,
                before: Some(three),
            },
            _ => {
                let at = tree.items().len();
                let good = TreeItem::new(format!("n{step}"), "New");
                let double = TreeItem::new(two.as_str(), "Double").below("nobody");
                TreeChange::Add(vec![(at, good), (at + 1, double)])
            }
        }
    });
}

/// `GRE-011`, quality (fault tolerance): the same for a network.
#[test]
fn gre011_no_refused_change_of_a_network_leaves_a_trace() {
    let names = ["app", "log", "cat", "net", "nobody"];
    many_changes(packages(), network_words, |net, step, seed| {
        let mut name = || id(names[pick(seed, names.len())]);
        let (one, two) = (name(), name());
        let place = [pick(seed, 400) as f32, pick(seed, 400) as f32];
        match pick(seed, 5) {
            0 => NetworkChange::Remove {
                nodes: vec![one, id("nobody")],
                links: vec![0],
            },
            1 | 2 => NetworkChange::Move {
                nodes: vec![(one, place), (two, [place[1], place[0]])],
                ways: Vec::new(),
            },
            3 => NetworkChange::Rename {
                id: one,
                name: format!("Name {step}"),
                group: Some(format!("Group {}", step % 3)),
            },
            _ => NetworkChange::Add {
                nodes: vec![
                    placed(&format!("n{step}"), place, net.nodes().len()),
                    placed(two.as_str(), place, net.nodes().len() + 1),
                ],
                links: vec![PlacedLink {
                    at: net.links().len(),
                    from: one,
                    to: id("nobody"),
                    way: Vec::new(),
                }],
            },
        }
    });
}

/// `GRE-011`, quality (fault tolerance): the same for a topology.
#[test]
fn gre011_no_refused_change_of_a_topology_leaves_a_trace() {
    let names = [
        "site", "shop", "lab", "web", "pay", "base", "mail", "nobody",
    ];
    many_changes(plant(), topology_words, |site, step, seed| {
        let mut name = || id(names[pick(seed, names.len())]);
        let (one, two) = (name(), name());
        match pick(seed, 6) {
            0 => TopologyChange::Remove {
                parts: vec![one],
                connections: vec![id("c8")],
            },
            1 | 2 => TopologyChange::Place {
                id: one,
                within: Some(two),
            },
            3 => TopologyChange::Place {
                id: one,
                within: None,
            },
            4 => TopologyChange::Rename {
                id: one,
                name: format!("Name {step}"),
            },
            _ => {
                let at = site.parts().items().len();
                let new = format!("n{step}");
                let link = Connection::new(format!("l{step}"), new.as_str(), "nobody", Health::Ok);
                TopologyChange::Add {
                    groups: Vec::new(),
                    systems: vec![
                        (at, System::new(new.as_str(), "New", Health::Ok)),
                        (at + 1, System::new(two.as_str(), "Double", Health::Ok)),
                    ],
                    connections: vec![(site.connections().len(), link)],
                }
            }
        }
    });
}

/// `GRE-011`: 5,000 connections of a topology and 10,000 nodes and 40,000 links of a network are the
/// limits for changes too.
#[test]
fn gre011_the_limits_of_links_and_nodes_hold_for_changes() {
    let systems = || {
        ["a", "b"]
            .map(|name| System::new(name, name, Health::Ok))
            .to_vec()
    };
    let links = (0..4_999).map(|at| Connection::new(format!("l{at}"), "a", "b", Health::Ok));
    let mut topology = Topology::new(Vec::new(), systems(), links.collect()).unwrap();
    for (at, wanted) in [(4_999, "accepted"), (5_000, "limit_exceeded")] {
        let change = TopologyChange::Add {
            groups: Vec::new(),
            systems: Vec::new(),
            connections: vec![(at, Connection::new(format!("l{at}"), "a", "b", Health::Ok))],
        };
        assert_eq!(code(topology.apply(&change)), wanted, "connection {at}");
    }
    let nodes = (0..9_999).map(|at| NetworkNode::new(format!("n{at}"), "N"));
    let pairs: Vec<(Id, Id)> = (0..39_999_usize)
        .map(|at| {
            let (from, way) = (at % 9_999, at / 9_999 + 1);
            (
                id(&format!("n{from}")),
                id(&format!("n{}", (from + way) % 9_999)),
            )
        })
        .collect();
    let mut network = Network::new(nodes.collect(), &pairs, Arrangement::Circle).unwrap();
    for (at, wanted) in [(9_999, "accepted"), (10_000, "limit_exceeded")] {
        let change = NetworkChange::Add {
            nodes: vec![placed(&format!("n{at}"), [5.0, 5.0], at)],
            links: Vec::new(),
        };
        assert_eq!(code(network.apply(&change)), wanted, "node {at}");
    }
    for (at, wanted) in [(39_999, "accepted"), (40_000, "limit_exceeded")] {
        let change = NetworkChange::Add {
            nodes: Vec::new(),
            links: vec![PlacedLink {
                at,
                from: id("n9999"),
                to: id(&format!("n{}", at % 100)),
                way: Vec::new(),
            }],
        };
        assert_eq!(code(network.apply(&change)), wanted, "link {at}");
    }
}

/// `GRE-012`: 200 steps go back and forth, and a new change drops those that were taken back.
#[test]
fn gre012_the_history_keeps_200_steps() {
    fn walk<G: Editable>(
        start: G,
        change: impl Fn(&G, usize) -> G::Change,
        count: impl Fn(&G) -> usize,
    ) {
        let first = count(&start);
        let mut history = EditHistory::new(start);
        assert!(!history.can_undo() && !history.can_redo() && !history.undo() && !history.redo());
        for step in 0..200 {
            let next = change(history.now(), step);
            history.apply(&next).unwrap();
        }
        for _ in 0..200 {
            assert!(history.undo());
        }
        assert_eq!(count(history.now()), first);
        for _ in 0..200 {
            assert!(history.redo());
        }
        assert_eq!(count(history.now()), first + 200);
        assert!(!history.can_redo());
        history.undo();
        history.undo();
        let next = change(history.now(), 999);
        history.apply(&next).unwrap();
        assert!(!history.can_redo() && !history.redo());
        assert_eq!(count(history.now()), first + 199);
    }
    walk(
        team(),
        |tree, at| tree.added(format!("New {at}"), None, None),
        |tree| tree.items().len(),
    );
    walk(
        packages(),
        |net, at| net.added(format!("New {at}"), None, None, [at as f32 * 30.0, 400.0]),
        |net| net.nodes().len(),
    );
    walk(
        plant(),
        |site, at| site.added_system(format!("New {at}"), None),
        |site| site.parts().items().len(),
    );
}

fn health_of(topology: &Topology, name: &str) -> Option<Health> {
    topology
        .parts()
        .position(&id(name))
        .map(|at| topology.health(at))
}

/// The plant after a new report: the payment works, the web server and its connection failed.
fn report() -> Topology {
    let groups = vec![
        SystemGroup::new("site", "Site"),
        SystemGroup::new("shop", "Shop").within("site"),
        SystemGroup::new("lab", "Lab"),
    ];
    let systems = vec![
        System::new("web", "Web", Health::Failed).within("shop"),
        System::new("pay", "Payment", Health::Ok).within("shop"),
        System::new("base", "Database", Health::Unknown).within("site"),
        System::new("mail", "Mail", Health::Warning),
    ];
    let links = vec![
        Connection::new("c1", "web", "pay", Health::Ok).name("Pays"),
        Connection::new("c2", "pay", "base", Health::Failed),
        Connection::new("c3", "base", "mail", Health::Ok).name("Sends"),
    ];
    Topology::new(groups, systems, links).unwrap()
}

/// `GRE-013`, GJ4.2: a report changes the states, keeps the changes of the user and is no step.
#[test]
fn gre013_a_report_keeps_the_changes_of_the_user() {
    let mut history = EditHistory::new(plant());
    let added = history.now().added_system("Cache", Some(&id("shop")));
    history.apply(&added).unwrap();
    let changes = [
        TopologyChange::Place {
            id: id("mail"),
            within: Some(id("lab")),
        },
        TopologyChange::Rename {
            id: id("web"),
            name: "Front".into(),
        },
        TopologyChange::Remove {
            parts: vec![id("base")],
            connections: Vec::new(),
        },
    ];
    for change in &changes {
        history.apply(change).unwrap();
    }
    history.undo();
    history.revise(|topology| topology.take_report(&report()));
    assert!(
        history.can_redo(),
        "a report drops no step that was taken back"
    );
    history.redo();
    history.revise(|topology| topology.take_report(&report()));
    let now = history.now();
    assert_eq!(health_of(now, "web"), Some(Health::Failed));
    assert_eq!(health_of(now, "pay"), Some(Health::Ok));
    assert_eq!(health_of(now, "mail"), Some(Health::Warning));
    assert_eq!(
        health_of(now, "base"),
        None,
        "a deleted system stays deleted"
    );
    let parts = now.parts();
    let of = |name: &str| &parts.items()[parts.position(&id(name)).unwrap()];
    assert_eq!(of("web").name(), "Front");
    assert_eq!(of("mail").parent(), Some(&id("lab")));
    assert!(parts.items().iter().any(|item| item.name() == "Cache"));
    let link = now
        .connections()
        .iter()
        .find(|link| link.id() == &id("c1"))
        .unwrap();
    assert_eq!(link.health(), Health::Ok);
    // Four changes: four steps back, and the report was none of them.
    for _ in 0..4 {
        assert!(history.undo());
    }
    assert!(!history.can_undo());
}

/// `GRE-013`: when an undo brings a system back, the last report gives it its present state.
#[test]
fn gre013_a_system_that_comes_back_takes_the_last_report() {
    let mut history = EditHistory::new(plant());
    let change = TopologyChange::Remove {
        parts: vec![id("pay")],
        connections: Vec::new(),
    };
    history.apply(&change).unwrap();
    history.revise(|topology| topology.take_report(&report()));
    history.undo();
    history.revise(|topology| topology.take_report(&report()));
    assert_eq!(health_of(history.now(), "pay"), Some(Health::Ok));
    assert!(!history.can_undo() && history.can_redo());
}

/// `GRE-032`: another arrangement keeps the nodes and links that the user made.
#[test]
fn gre032_another_arrangement_keeps_what_was_made() {
    let mut history = EditHistory::new(packages());
    let added = history.now().added("Parser", None, None, [500.0, 300.0]);
    history.apply(&added).unwrap();
    let parser = history.now().nodes()[4].id().clone();
    let linked = history.now().linked(&parser, &id("app"));
    history.apply(&linked).unwrap();
    for how in [
        Arrangement::Rings,
        Arrangement::Layers(Direction::Down),
        Arrangement::Forces,
    ] {
        let places = history.now().rearrange(how).unwrap().finish().places();
        history.apply(&NetworkChange::Arrange(places)).unwrap();
        assert_eq!(history.now().nodes()[4].name(), "Parser");
        assert_eq!(history.now().links().len(), 5);
        assert_eq!(history.now().links_between(&parser, &id("app")).len(), 1);
    }
}

/// `GRE-034`: nothing goes into a group that it is connected with.
#[test]
fn gre034_connected_parts_do_not_go_into_each_other() {
    let connected = || {
        let mut plant = plant();
        let change = plant.connected(&id("mail"), &id("lab"));
        plant
            .apply(&change)
            .expect("a system is connected with a group");
        plant
    };
    let place = |within: &str| TopologyChange::Place {
        id: id("mail"),
        within: Some(id(within)),
    };
    refused(connected, topology_words, &place("lab"), None);
    assert_eq!(code(connected().apply(&place("shop"))), "accepted");
}

/// `GRE-036`: what the user adds has an unknown state until a report says otherwise.
#[test]
fn gre036_new_parts_have_an_unknown_state() {
    let mut history = EditHistory::new(plant());
    let added = history.now().added_system("Cache", None);
    history.apply(&added).unwrap();
    let cache = history
        .now()
        .parts()
        .items()
        .iter()
        .find(|item| item.name() == "Cache");
    let cache = cache.unwrap().id().clone();
    let linked = history.now().connected(&cache, &id("web"));
    history.apply(&linked).unwrap();
    let states = |history: &EditHistory<Topology>| {
        let link = history
            .now()
            .connections()
            .iter()
            .find(|link| link.from() == &cache);
        (
            health_of(history.now(), cache.as_str()),
            link.map(Connection::health),
        )
    };
    assert_eq!(
        states(&history),
        (Some(Health::Unknown), Some(Health::Unknown))
    );
    history.revise(|topology| topology.take_report(&report()));
    assert_eq!(
        states(&history),
        (Some(Health::Unknown), Some(Health::Unknown))
    );
}
