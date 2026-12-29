//! Property tests for the graphs that a host builds from foreign data (`RKE-050`): whatever they get,
//! the models answer without a panic, keep their limits and give finite places. The inputs are made
//! from a fixed seed.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "node-editor")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Arrangement, Connection, Direction, Flow, FlowChange, FlowHistory, FlowKind, FlowLink,
    FlowNode, FlowPort, Health, Network, NetworkNode, PortRef, System, SystemGroup, Topology, Tree,
    TreeItem,
};

/// Xorshift: the same numbers in every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 16).unwrap() % end
    }

    /// An identity of a small set, so that doubles, cycles and unknown ends are common.
    fn id(&mut self, of: usize) -> Id {
        match self.below(24) {
            0 => Id::new(""),
            1 => Id::new("a/b\u{202e}\n%2F"),
            _ => Id::new(format!("n{}", self.below(of))),
        }
    }

    fn number(&mut self) -> f32 {
        const ODD: [f32; 8] = [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::MAX,
            f32::MIN,
            f32::MIN_POSITIVE,
            -0.0,
            1e30,
        ];
        match self.below(12) {
            0 => ODD[self.below(ODD.len())],
            n => n as f32 * 40.0 - 200.0,
        }
    }
}

const WAYS: [Arrangement; 5] = [
    Arrangement::Layers(Direction::Right),
    Arrangement::Layers(Direction::Down),
    Arrangement::Forces,
    Arrangement::Circle,
    Arrangement::Rings,
];

fn finite(point: [f32; 2]) -> bool {
    point.iter().all(|n| n.is_finite())
}

#[test]
fn networks_of_any_data_are_refused_or_have_finite_places() {
    let mut dice = Dice(11);
    let mut taken = 0;
    for round in 0..1_500 {
        let count = dice.below(9);
        let clean = dice.below(3) > 0;
        let nodes: Vec<_> = (0..count)
            .map(|n| {
                let id = if clean {
                    Id::new(format!("n{n}"))
                } else {
                    dice.id(9)
                };
                let weight = if clean { 2.0 } else { dice.number() };
                NetworkNode::new(id.to_string(), "Name").weight(weight)
            })
            .collect();
        let of = count.max(1);
        let links: Vec<_> = (0..dice.below(16))
            .map(|_| match clean {
                true => (
                    Id::new(format!("n{}", dice.below(of))),
                    Id::new(format!("n{}", dice.below(of))),
                ),
                false => (dice.id(of), dice.id(of)),
            })
            .collect();
        let Ok(network) = Network::new(nodes, &links, WAYS[round % WAYS.len()]) else {
            continue;
        };
        taken += 1;
        assert!(finite(network.size()));
        for at in 0..network.nodes().len() {
            assert!(finite(network.middle(at).unwrap()));
        }
        for at in 0..network.links().len() {
            assert!(network.way(at).iter().all(|p| finite(*p)));
        }
    }
    assert!(taken > 100, "{taken}");
}

#[test]
fn trees_and_systems_of_any_data_are_refused_or_whole() {
    let mut dice = Dice(12);
    let (mut trees, mut systems) = (0, 0);
    for _ in 0..6_000 {
        let count = dice.below(6);
        let items = (0..count).map(|n| {
            let item = TreeItem::new(format!("n{n}"), "Name");
            match dice.below(2) {
                0 => item,
                _ => item.below(dice.id(count).to_string()),
            }
        });
        if let Ok(tree) = Tree::new(items.collect()) {
            trees += 1;
            assert_eq!(tree.items().len(), count);
        }
        let groups = (0..dice.below(4)).map(|n| {
            let group = SystemGroup::new(format!("g{n}"), "Group");
            match dice.below(2) {
                0 => group,
                _ => group.within(format!("g{}", dice.below(4))),
            }
        });
        let groups: Vec<_> = groups.collect();
        let parts = (0..count).map(|n| {
            let system = System::new(format!("n{n}"), "Name", Health::Warning);
            match dice.below(2) {
                0 => system,
                _ => system.within(format!("g{}", dice.below(4))),
            }
        });
        let parts: Vec<_> = parts.collect();
        let links = (0..dice.below(5)).map(|n| {
            let (from, to) = (dice.id(6).to_string(), dice.id(6).to_string());
            Connection::new(format!("{n}"), from, to, Health::Ok)
        });
        let links: Vec<_> = links.collect();
        let total = groups.len() + parts.len();
        if let Ok(topology) = Topology::new(groups, parts, links) {
            systems += 1;
            assert_eq!(topology.parts().items().len(), total);
            for at in 0..topology.connections().len() {
                assert!(topology.ends(at).unwrap().iter().all(|end| *end < total));
            }
        }
    }
    assert!(trees > 100 && systems > 100, "{trees} {systems}");
}

fn change(dice: &mut Dice) -> FlowChange {
    let ports = ["in", "out", "many", "none"];
    let port = |dice: &mut Dice| PortRef::new(dice.id(6).to_string(), ports[dice.below(4)]);
    let kinds = ["a", "b", "unknown"];
    match dice.below(5) {
        0 | 1 => {
            let nodes = (0..dice.below(3)).map(|_| {
                let at = [dice.number(), dice.number()];
                FlowNode::new(dice.id(6).to_string(), kinds[dice.below(3)], "Name", at)
            });
            let nodes = nodes.collect();
            let links = (0..dice.below(3)).map(|_| {
                let (from, to) = (port(dice), port(dice));
                FlowLink::new(dice.id(9).to_string(), from, to)
            });
            let links = links.collect();
            FlowChange::Add { nodes, links }
        }
        2 => FlowChange::Remove {
            nodes: (0..dice.below(2)).map(|_| dice.id(6)).collect(),
            links: (0..dice.below(3)).map(|_| dice.id(9)).collect(),
        },
        3 => {
            let places = (0..dice.below(3)).map(|_| {
                let at = [dice.number(), dice.number()];
                (dice.id(6), at)
            });
            FlowChange::Move(places.collect())
        }
        _ => FlowChange::Rename {
            id: dice.id(6),
            name: "Other".into(),
        },
    }
}

#[test]
fn any_row_of_changes_leaves_a_whole_flow_that_goes_back_to_its_start() {
    let mut dice = Dice(13);
    let mut done = 0;
    for _ in 0..150 {
        let ports = || {
            vec![
                FlowPort::input("in", "In"),
                FlowPort::input("many", "Many").many(true),
                FlowPort::output("out", "Out"),
            ]
        };
        let kinds = ["a", "b"].map(|id| FlowKind::new(id, "Kind", ports()));
        let start = Flow::new(kinds.to_vec()).unwrap();
        let mut history = FlowHistory::new(start.clone());
        let mut steps = 0;
        for _ in 0..60 {
            let before = history.flow().clone();
            if history.apply(&change(&mut dice)).is_ok() {
                steps += 1;
            } else {
                assert_eq!(*history.flow(), before, "a refused change changes nothing");
            }
            let flow = history.flow();
            assert!(flow.nodes().all(|n| finite(n.at())));
            for link in flow.links() {
                assert!(flow.node(&link.from().node).is_some());
                assert!(flow.node(&link.to().node).is_some());
            }
        }
        done += steps;
        while history.undo() {}
        assert_eq!(*history.flow(), start);
    }
    assert!(done > 300, "{done}");
}
