//! `graph-editing@v1`: every step back restores what was there, and what does not fit changes nothing.

use super::{
    Arrangement, Connection, Direction, EditHistory, Editable, Health, MOST_GRAPH_NAME, Network,
    NetworkChange, NetworkNode, System, SystemGroup, Topology, TopologyChange, Tree, TreeChange,
    TreeItem,
};
use crate::model::base::{Id, ModelError};

fn tree() -> Tree {
    let items = vec![
        TreeItem::new("ada", "Ada").detail("Lead"),
        TreeItem::new("ben", "Ben").below("ada"),
        TreeItem::new("cleo", "Cleo").below("ada"),
        TreeItem::new("dan", "Dan").below("ben"),
        TreeItem::new("eve", "Eve").below("cleo"),
    ];
    Tree::new(items).expect("a tree")
}

fn network() -> Network {
    let nodes = ["a", "b", "c", "d"].into_iter().enumerate();
    let nodes = nodes.map(|(at, id)| {
        NetworkNode::new(id, id.to_uppercase()).group(if at < 2 { "one" } else { "two" })
    });
    let link = |a: &str, b: &str| (Id::new(a), Id::new(b));
    let links = [
        link("a", "b"),
        link("b", "c"),
        link("c", "d"),
        link("a", "d"),
    ];
    let how = Arrangement::Layers(Direction::Right);
    Network::new(nodes.collect(), &links, how).expect("a network")
}

fn topology() -> Topology {
    Topology::new(
        vec![
            SystemGroup::new("site", "Site"),
            SystemGroup::new("rack", "Rack").within("site"),
        ],
        vec![
            System::new("web", "Web", Health::Ok).within("rack"),
            System::new("db", "Database", Health::Failed)
                .within("site")
                .detail("disk full"),
            System::new("mail", "Mail", Health::Ok),
        ],
        vec![
            Connection::new("l1", "web", "db", Health::Failed).name("SQL"),
            Connection::new("l2", "mail", "rack", Health::Ok),
        ],
    )
    .expect("a topology")
}

/// Makes a change, takes it back and makes it again.
fn there_and_back<G: Editable + Clone>(
    start: G,
    change: &G::Change,
    same: impl Fn(&G, &G) -> bool,
) -> G {
    let mut history = EditHistory::new(start.clone());
    assert!(history.apply(change).is_ok());
    let after = history.now().clone();
    assert!(!same(&start, &after), "the change does something");
    assert!(history.undo() && !history.can_undo());
    assert!(same(&start, history.now()), "undo restores it");
    assert!(history.redo() && !history.can_redo());
    assert!(same(&after, history.now()), "redo makes it again");
    after
}

fn id(id: &str) -> Id {
    Id::new(id)
}

#[test]
fn gre_010_entries_of_a_tree_come_go_and_move() {
    let same = |a: &Tree, b: &Tree| a == b;
    let below = there_and_back(tree(), &tree().added("Finn", None, Some(&id("ben"))), same);
    assert_eq!(below.parent(5), Some(1));
    // A whole branch goes and comes back in its order.
    let less = there_and_back(tree(), &TreeChange::Remove(vec![id("ben")]), same);
    assert_eq!(less.items().len(), 3);
    let place = |what: &str, parent: Option<&str>, before: Option<&str>| TreeChange::Place {
        id: id(what),
        parent: parent.map(id),
        before: before.map(id),
    };
    let moved = there_and_back(tree(), &place("cleo", Some("ada"), Some("ben")), same);
    let names = moved.children(0).iter().map(|at| moved.items()[*at].name());
    assert_eq!(names.collect::<Vec<_>>(), ["Cleo", "Ben"]);
    there_and_back(tree(), &place("ben", Some("eve"), None), same);
    there_and_back(tree(), &place("cleo", None, None), same);
    let name = TreeChange::Rename {
        id: id("ada"),
        name: "Ada L.".to_owned(),
        detail: None,
    };
    there_and_back(tree(), &name, same);
}

#[test]
fn gre_011_a_tree_refuses_what_does_not_fit() {
    let mut now = tree();
    let circle = TreeChange::Place {
        id: id("ada"),
        parent: Some(id("dan")),
        before: None,
    };
    assert!(matches!(
        now.apply(&circle),
        Err(ModelError::ParentCycle { .. })
    ));
    let long = TreeChange::Rename {
        id: id("ada"),
        name: "x".repeat(MOST_GRAPH_NAME + 1),
        detail: None,
    };
    assert!(matches!(
        now.apply(&long),
        Err(ModelError::LimitExceeded { .. })
    ));
    let twice = TreeChange::Add(vec![(0, TreeItem::new("ada", "Again"))]);
    assert!(matches!(
        now.apply(&twice),
        Err(ModelError::DuplicateId { .. })
    ));
    let nobody = TreeChange::Remove(vec![id("nobody")]);
    assert!(matches!(
        now.apply(&nobody),
        Err(ModelError::UnknownId { .. })
    ));
    for nothing in [TreeChange::Add(Vec::new()), TreeChange::Remove(Vec::new())] {
        assert_eq!(now.apply(&nothing), Err(ModelError::InvalidDomain));
    }
    assert_eq!(now, tree());
}

/// Whether two networks show the same; the frame around them may be measured in another way.
fn alike(a: &Network, b: &Network) -> bool {
    a.nodes() == b.nodes() && a.links() == b.links() && a.places() == b.places()
}

#[test]
fn gre_010_nodes_of_a_network_come_go_and_move() {
    let start = network();
    let at = start.middle(0).expect("a place");
    let more = there_and_back(
        start.clone(),
        &start.added("New", Some("one".to_owned()), Some(&id("a")), at),
        alike,
    );
    let place = more.middle(4).expect("a place");
    assert!(
        (place[0] - at[0]).hypot(place[1] - at[1]) > 40.0,
        "beside it"
    );
    assert_eq!(more.neighbours(4), [0]);
    there_and_back(start.clone(), &start.linked(&id("a"), &id("c")), alike);
    let gone = NetworkChange::Remove {
        nodes: vec![id("c")],
        links: vec![0],
    };
    let less = there_and_back(start.clone(), &gone, alike);
    assert_eq!((less.nodes().len(), less.links().len()), (3, 1));
    let away = NetworkChange::Move {
        nodes: vec![(id("a"), [-300.0, 20.0])],
        ways: Vec::new(),
    };
    let moved = there_and_back(start.clone(), &away, alike);
    assert_eq!(moved.middle(0), Some([-300.0, 20.0]));
    assert!(moved.origin()[0] < -300.0, "the frame follows");
    let circle = start.rearrange(Arrangement::Circle).expect("work").finish();
    there_and_back(start, &NetworkChange::Arrange(circle.places()), alike);
}

#[test]
fn gre_015_groups_keep_their_colours() {
    let mut now = network();
    for node in ["a", "b"] {
        let change = NetworkChange::Rename {
            id: id(node),
            name: node.to_owned(),
            group: Some("three".to_owned()),
        };
        now.apply(&change).expect("another group");
    }
    assert_eq!(now.groups(), ["one", "two", "three"]);
    assert_eq!((now.group_of(0), now.group_of(2)), (Some(2), Some(1)));
    // Groups that nobody is in any more do not count towards the limit.
    for step in 0..250 {
        let change = NetworkChange::Rename {
            id: id("a"),
            name: "a".to_owned(),
            group: Some(format!("group {step}")),
        };
        now.apply(&change).expect("another group");
    }
    assert!(now.groups().len() <= 100);
    assert_eq!(now.group_of(2), Some(1), "the others keep their positions");
}

#[test]
fn gre_011_a_network_refuses_what_does_not_fit() {
    let mut now = network();
    let to = |place| NetworkChange::Move {
        nodes: vec![(id("a"), place)],
        ways: Vec::new(),
    };
    assert!(matches!(
        now.apply(&to([f32::NAN, 0.0])),
        Err(ModelError::NonFinite { .. })
    ));
    assert_eq!(now.apply(&to([1.0e9, 0.0])), Err(ModelError::InvalidDomain));
    let link = NetworkChange::Remove {
        nodes: Vec::new(),
        links: vec![4],
    };
    assert_eq!(now.apply(&link), Err(ModelError::InvalidDomain));
    let nobody = now.linked(&id("a"), &id("nobody"));
    assert!(matches!(
        now.apply(&nobody),
        Err(ModelError::UnknownId { .. })
    ));
    let other = Network::new(vec![NetworkNode::new("x", "X")], &[], Arrangement::Circle);
    let foreign = NetworkChange::Arrange(other.expect("a network").places());
    assert_eq!(now.apply(&foreign), Err(ModelError::InvalidDomain));
    assert_eq!(now, network());
}

#[test]
fn gre_010_systems_come_go_and_change_their_group() {
    let same = |a: &Topology, b: &Topology| a == b;
    let start = topology();
    let more = there_and_back(
        start.clone(),
        &start.added_system("Cache", Some(&id("rack"))),
        same,
    );
    assert_eq!(more.health(5), Health::Unknown);
    there_and_back(start.clone(), &start.added_group("Cloud", None), same);
    there_and_back(
        start.clone(),
        &start.connected(&id("mail"), &id("web")),
        same,
    );
    let gone = TopologyChange::Remove {
        parts: vec![id("rack")],
        connections: Vec::new(),
    };
    let less = there_and_back(start.clone(), &gone, same);
    assert_eq!(
        (less.parts().items().len(), less.connections().len()),
        (3, 0)
    );
    let place = |what: &str, within: Option<&str>| TopologyChange::Place {
        id: id(what),
        within: within.map(id),
    };
    let moved = there_and_back(start.clone(), &place("db", Some("rack")), same);
    assert_eq!(moved.health(1), Health::Failed, "the group counts it");
    there_and_back(start.clone(), &place("rack", None), same);
    let name = TopologyChange::Rename {
        id: id("site"),
        name: "Berlin".to_owned(),
    };
    there_and_back(start.clone(), &name, same);
    let label = TopologyChange::Label {
        id: id("l1"),
        name: None,
    };
    there_and_back(start, &label, same);
}

#[test]
fn gre_011_a_topology_refuses_what_does_not_fit() {
    let mut now = topology();
    let place = |what: &str, within: &str| TopologyChange::Place {
        id: id(what),
        within: Some(id(within)),
    };
    // Mail is connected with the rack, so it cannot be in it.
    assert_eq!(
        now.apply(&place("mail", "rack")),
        Err(ModelError::InvalidDomain)
    );
    assert!(matches!(
        now.apply(&place("site", "rack")),
        Err(ModelError::ParentCycle { .. })
    ));
    assert!(matches!(
        now.apply(&place("mail", "db")),
        Err(ModelError::UnknownId { .. })
    ));
    let within = now.connected(&id("web"), &id("rack"));
    assert_eq!(now.apply(&within), Err(ModelError::InvalidDomain));
    assert_eq!(now, topology());
}

#[test]
fn gre_013_a_report_changes_states_and_keeps_edits() {
    let mut history = EditHistory::new(topology());
    let name = TopologyChange::Rename {
        id: id("db"),
        name: "Orders".to_owned(),
    };
    history.apply(&name).expect("a name");
    let report = Topology::new(
        Vec::new(),
        vec![System::new("db", "Database", Health::Ok).detail("running")],
        Vec::new(),
    );
    let report = report.expect("a report");
    history.revise(|now| now.take_report(&report));
    let item = &history.now().parts().items()[3];
    assert_eq!(
        (item.name(), item.second_line()),
        ("Orders", Some("running"))
    );
    assert_eq!(history.now().health(3), Health::Ok);
    assert!(history.undo());
    assert_eq!(history.now().parts().items()[3].name(), "Database");
    assert_eq!(
        history.now().health(3),
        Health::Ok,
        "undo leaves the report"
    );
}

#[test]
fn gre_012_a_history_keeps_two_hundred_steps() {
    let mut history = EditHistory::new(tree());
    for step in 0..205 {
        let change = TreeChange::Rename {
            id: id("ada"),
            name: step.to_string(),
            detail: None,
        };
        history.apply(&change).expect("a name");
    }
    let steps = std::iter::from_fn(|| history.undo().then_some(())).count();
    assert_eq!(steps, 200);
    assert_eq!(history.now().items()[0].name(), "4");
}

/// Takes away what `change` names, and gives whether an undo brings it back.
fn comes_back<G: Editable>(whole: G, change: &G::Change) -> bool {
    let mut history = EditHistory::new(whole);
    history.apply(change).expect("a change");
    history.undo() && history.redo() && history.undo()
}

#[test]
fn gre_012_an_undo_brings_back_what_no_user_could_write() {
    let long = "x".repeat(MOST_GRAPH_NAME + 1);
    let ids = || vec![id("a")];
    let item = || Tree::new(vec![TreeItem::new("a", long.clone())]).expect("a tree");
    assert!(comes_back(item(), &TreeChange::Remove(ids())));
    let short = TreeChange::Rename {
        id: id("a"),
        name: "a".into(),
        detail: None,
    };
    assert!(comes_back(item(), &short));

    let system = System::new("a", long.clone(), Health::Ok);
    let topology = Topology::new(Vec::new(), vec![system], Vec::new()).expect("a topology");
    let gone = TopologyChange::Remove {
        parts: ids(),
        connections: Vec::new(),
    };
    assert!(comes_back(topology, &gone));

    // Long names, and a chain that reaches farther than a million points.
    let count = 6_000;
    let name = |at: usize| {
        if at == 0 {
            "a".into()
        } else {
            format!("n{at}")
        }
    };
    let nodes = (0..count).map(|at| NetworkNode::new(name(at), long.clone()));
    let links: Vec<_> = (1..count)
        .map(|at| (id(&name(at - 1)), id(&name(at))))
        .collect();
    let how = Arrangement::Layers(Direction::Right);
    let mut work = Network::prepare(nodes.collect(), &links, how).expect("a network");
    while !work.advance(200) {}
    let network = work.finish();
    assert!(network.size()[0] > 1_000_000.0, "{:?}", network.size());
    for end in [0, count - 1] {
        let gone = NetworkChange::Remove {
            nodes: vec![id(&name(end))],
            links: Vec::new(),
        };
        assert!(comes_back(network.clone(), &gone));
    }
}
