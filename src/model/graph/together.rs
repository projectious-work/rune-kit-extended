//! A [`Flow`] that several people change at the same time (`co-editing`).

use super::{Flow, FlowChange};
use crate::model::base::{Id, Joint};

/// Of a change of several things, what has gone meanwhile is left out: the rest still counts.
impl Joint for Flow {
    type Change = FlowChange;

    fn apply(&mut self, change: &FlowChange) -> bool {
        fitting(self, change).is_some_and(|change| Flow::apply(self, &change).is_ok())
    }

    fn inverse(&self, change: &FlowChange) -> Option<FlowChange> {
        Flow::apply(&mut self.clone(), &fitting(self, change)?).ok()
    }

    fn same(change: &FlowChange, other: &FlowChange) -> bool {
        match (change, other) {
            (FlowChange::Move(own), FlowChange::Move(theirs)) => own
                .iter()
                .any(|(id, _)| theirs.iter().any(|(other, _)| id == other)),
            (FlowChange::Rename { id, .. }, FlowChange::Rename { id: other, .. }) => id == other,
            (FlowChange::Remove { nodes, .. }, FlowChange::Rename { id, .. }) => nodes.contains(id),
            (FlowChange::Remove { nodes, .. }, FlowChange::Move(theirs)) => {
                theirs.iter().any(|(id, _)| nodes.contains(id))
            }
            (FlowChange::Remove { nodes, .. }, FlowChange::Add { links, .. }) => links
                .iter()
                .any(|link| nodes.contains(&link.from().node) || nodes.contains(&link.to().node)),
            _ => false,
        }
    }
}

/// The things that `add` takes, as if it got one after the other. It gets all of them at once and
/// halves only what it refuses, because each call copies the graph.
fn taken<T: Clone>(all: &[T], add: &mut impl FnMut(&[T]) -> bool) -> Vec<T> {
    if all.is_empty() {
        return Vec::new();
    }
    if add(all) {
        return all.to_vec();
    }
    if all.len() == 1 {
        return Vec::new();
    }
    let (first, second) = all.split_at(all.len() / 2);
    let mut out = taken(first, add);
    out.extend(taken(second, add));
    out
}

/// The part of a change that this graph can take; `None` if there is none.
fn fitting(flow: &Flow, change: &FlowChange) -> Option<FlowChange> {
    let some = |ids: &[Id], there: &dyn Fn(&Id) -> bool| -> Vec<Id> {
        ids.iter().filter(|id| there(id)).cloned().collect()
    };
    match change {
        FlowChange::Add { nodes, links } => {
            let mut next = flow.clone();
            let nodes = taken(nodes, &mut |nodes| {
                let (nodes, links) = (nodes.to_vec(), Vec::new());
                Flow::apply(&mut next, &FlowChange::Add { nodes, links }).is_ok()
            });
            let links = taken(links, &mut |links| {
                let (nodes, links) = (Vec::new(), links.to_vec());
                Flow::apply(&mut next, &FlowChange::Add { nodes, links }).is_ok()
            });
            (!nodes.is_empty() || !links.is_empty()).then_some(FlowChange::Add { nodes, links })
        }
        FlowChange::Remove { nodes, links } => {
            let nodes = some(nodes, &|id| flow.node(id).is_some());
            let links = some(links, &|id| flow.link(id).is_some());
            (!nodes.is_empty() || !links.is_empty()).then_some(FlowChange::Remove { nodes, links })
        }
        FlowChange::Move(places) => {
            let there = places.iter().filter(|(id, _)| flow.node(id).is_some());
            let there: Vec<_> = there.cloned().collect();
            (!there.is_empty()).then_some(FlowChange::Move(there))
        }
        FlowChange::Rename { .. } => Some(change.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::Shared;
    use crate::model::graph::{FlowKind, FlowLink, FlowNode, FlowPort, PortRef};

    fn node(id: &str, x: f32) -> FlowNode {
        FlowNode::new(id, "step", id, [x, 0.0])
    }

    fn link(id: &str, from: &str, to: &str) -> FlowLink {
        FlowLink::new(id, PortRef::new(from, "out"), PortRef::new(to, "in"))
    }

    fn flow() -> Flow {
        let ports = vec![FlowPort::input("in", "In"), FlowPort::output("out", "Out")];
        let mut flow = Flow::new(vec![FlowKind::new("step", "Step", ports)]).unwrap();
        let nodes = vec![node("a", 0.0), node("b", 100.0), node("c", 200.0)];
        let links = vec![link("ab", "a", "b")];
        Flow::apply(&mut flow, &FlowChange::Add { nodes, links }).unwrap();
        flow
    }

    #[test]
    fn coe015_many_nodes_come_without_the_few_that_do_not_fit() {
        let mut flow = flow();
        let name = |at: usize| match at {
            700 => "a".to_owned(),
            at => format!("n{at}"),
        };
        let nodes = (0..2_000).map(|at| node(&name(at), 0.0)).collect();
        let links = vec![link("cn", "c", "n1"), link("cx", "c", "gone")];
        let mut calls = 0;
        let kept = taken(&[1, 2, 3, 4, 5, 6, 7, 8], &mut |some: &[i32]| {
            calls += 1;
            !some.contains(&3)
        });
        assert_eq!((kept, calls), (vec![1, 2, 4, 5, 6, 7, 8], 7));
        assert!(Joint::apply(&mut flow, &FlowChange::Add { nodes, links }));
        assert_eq!(flow.nodes().count(), 3 + 1_999);
        assert!(flow.link(&Id::new("cn")).is_some());
        assert!(flow.link(&Id::new("cx")).is_none());
    }

    #[test]
    fn coe015_two_windows_agree_on_a_graph() {
        let ids = |ids: &[&str]| ids.iter().map(|id| Id::new(*id)).collect::<Vec<_>>();
        let mut ann = Shared::new(Id::new("ann"), flow());
        let mut ben = Shared::new(Id::new("ben"), flow());
        // Ann takes b away, which Ben moves together with c and links to it.
        ann.change(
            FlowChange::Remove {
                nodes: ids(&["b"]),
                links: Vec::new(),
            },
            false,
        );
        let moved = ["b", "c"].map(|id| (Id::new(id), [50.0, 60.0]));
        ben.change(FlowChange::Move(moved.to_vec()), false);
        ben.change(
            FlowChange::Add {
                nodes: vec![node("d", 300.0)],
                links: vec![link("bc", "b", "c"), link("cd", "c", "d")],
            },
            false,
        );
        let mut order = vec![ann.outgoing().unwrap(), ben.outgoing().unwrap()];
        while let Some(message) = order.pop() {
            // The last one first: Ben overtakes Ann.
            ann.receive(message.clone());
            ben.receive(message);
            order.extend(ben.outgoing());
            order.extend(ann.outgoing());
        }
        assert_eq!(ann.data(), ben.data());
        assert!(ann.data().node(&Id::new("b")).is_none());
        assert_eq!(ann.data().node(&Id::new("c")).unwrap().at(), [50.0, 60.0]);
        assert!(ann.data().link(&Id::new("cd")).is_some());
        // The way back brings the node with its links.
        ann.undo();
        assert!(ann.data().link(&Id::new("ab")).is_some());
    }
}
