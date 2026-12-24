//! A checked flow graph with the sums and layers of its nodes (`HRC-030` to `HRC-032`).

use std::collections::HashMap;

use super::{Amount, FLOW_LAYERS, FLOW_LINKS, FLOW_NODES, differs};
use crate::model::base::{Id, ModelError};

/// One node as the host gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowNode {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub title: String,
}

impl FlowNode {
    /// A node.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> FlowNode {
        FlowNode {
            id: Id::new(id),
            title: title.into(),
        }
    }
}

/// One link as the host gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowLink {
    /// The node it leaves.
    pub from: Id,
    /// The node it enters.
    pub to: Id,
    /// How much flows.
    pub value: Option<f64>,
}

impl FlowLink {
    /// A link of `value`.
    pub fn new(from: impl Into<String>, to: impl Into<String>, value: f64) -> FlowLink {
        FlowLink {
            from: Id::new(from),
            to: Id::new(to),
            value: Some(value),
        }
    }
}

/// One node with its sums and layer.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeFacts {
    /// The node as given.
    pub node: FlowNode,
    /// The sum of the drawn links that enter it.
    pub inflow: f64,
    /// The sum of the drawn links that leave it.
    pub outflow: f64,
    /// The longest path of drawn links to it.
    pub layer: usize,
    /// Whether a drawn link enters it or leaves it.
    pub linked: bool,
}

impl NodeFacts {
    /// What the node takes in the picture: the larger of what enters and what leaves.
    pub fn size(&self) -> f64 {
        self.inflow.max(self.outflow)
    }

    /// What enters minus what leaves, where links do both and the sums differ (`HRC-035`).
    pub fn difference(&self) -> Option<f64> {
        let both = self.inflow > 0.0 && self.outflow > 0.0;
        (both && differs(self.inflow, self.outflow)).then_some(self.inflow - self.outflow)
    }
}

/// One link with the places of its nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkFacts {
    /// Where the node it leaves is among the nodes.
    pub from: usize,
    /// Where the node it enters is among the nodes.
    pub to: usize,
    /// What its value is; only a number above zero is drawn (`HRC-031`).
    pub amount: Amount,
}

/// A checked flow graph without cycles.
#[derive(Clone, Debug)]
pub struct FlowGraph {
    nodes: Vec<NodeFacts>,
    links: Vec<LinkFacts>,
    index: HashMap<Id, usize>,
}

fn limit(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

impl FlowGraph {
    /// The graph of `nodes` and `links`. A cycle is refused whatever the values of its links.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::UnknownId`],
    /// [`ModelError::DependencyCycle`] with the nodes of a cycle, [`ModelError::Overflow`] and
    /// [`ModelError::LimitExceeded`].
    pub fn new(nodes: Vec<FlowNode>, links: Vec<FlowLink>) -> Result<FlowGraph, ModelError> {
        limit(nodes.len(), FLOW_NODES, "flow.nodes")?;
        limit(links.len(), FLOW_LINKS, "flow.links")?;
        let mut index = HashMap::with_capacity(nodes.len());
        for (at, node) in nodes.iter().enumerate() {
            if index.insert(node.id.clone(), at).is_some() {
                let id = node.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let place = |id: &Id| {
            let found = index.get(id).copied();
            found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let links = links
            .iter()
            .map(|l| {
                Ok(LinkFacts {
                    from: place(&l.from)?,
                    to: place(&l.to)?,
                    amount: Amount::of(l.value),
                })
            })
            .collect::<Result<Vec<_>, ModelError>>()?;
        let mut nodes: Vec<NodeFacts> = nodes
            .into_iter()
            .map(|node| NodeFacts {
                node,
                inflow: 0.0,
                outflow: 0.0,
                layer: 0,
                linked: false,
            })
            .collect();
        acyclic(&nodes, &links)?;
        sums(&mut nodes, &links)?;
        layers(&mut nodes, &links)?;
        Ok(FlowGraph {
            nodes,
            links,
            index,
        })
    }

    /// The nodes, in the order given.
    pub fn nodes(&self) -> &[NodeFacts] {
        &self.nodes
    }

    /// The links, in the order given.
    pub fn links(&self) -> &[LinkFacts] {
        &self.links
    }

    /// Where the node with this identity is among the nodes.
    pub fn find(&self, id: &Id) -> Option<usize> {
        self.index.get(id).copied()
    }
}

/// The nodes in an order in which every link leads forward; fewer than all where there is a
/// cycle (Kahn).
fn forward(count: usize, links: &[(usize, usize)]) -> Vec<usize> {
    let mut entering = vec![0_usize; count];
    let mut leaving = vec![Vec::new(); count];
    for &(from, to) in links {
        entering[to] += 1;
        leaving[from].push(to);
    }
    let mut order: Vec<usize> = (0..count).filter(|&n| entering[n] == 0).collect();
    let mut next = 0;
    while let Some(&at) = order.get(next) {
        next += 1;
        for &to in &leaving[at] {
            entering[to] -= 1;
            if entering[to] == 0 {
                order.push(to);
            }
        }
    }
    order
}

fn acyclic(nodes: &[NodeFacts], links: &[LinkFacts]) -> Result<(), ModelError> {
    let ends: Vec<_> = links.iter().map(|l| (l.from, l.to)).collect();
    let order = forward(nodes.len(), &ends);
    if order.len() == nodes.len() {
        return Ok(());
    }
    let mut left = vec![true; nodes.len()];
    for at in order {
        left[at] = false;
    }
    // Every node that is left has a link from one that is left, so a walk back closes a cycle.
    let mut before = vec![0; nodes.len()];
    for &(from, to) in &ends {
        if left[from] && left[to] {
            before[to] = from;
        }
    }
    let mut seen = vec![false; nodes.len()];
    let mut at = left.iter().position(|&l| l).unwrap_or(0);
    while !seen[at] {
        seen[at] = true;
        at = before[at];
    }
    let mut cycle = vec![at];
    let mut next = before[at];
    while next != at {
        cycle.push(next);
        next = before[next];
    }
    cycle.reverse();
    let ids = cycle.iter().map(|&n| nodes[n].node.id.clone()).collect();
    Err(ModelError::DependencyCycle { ids })
}

fn sums(nodes: &mut [NodeFacts], links: &[LinkFacts]) -> Result<(), ModelError> {
    for link in links {
        let size = link.amount.size();
        if size > 0.0 {
            nodes[link.from].outflow += size;
            nodes[link.to].inflow += size;
            nodes[link.from].linked = true;
            nodes[link.to].linked = true;
        }
    }
    // The sum of all nodes, so that no sum of a layer overflows either.
    let total: f64 = nodes.iter().map(NodeFacts::size).sum();
    if total.is_finite() {
        Ok(())
    } else {
        Err(ModelError::Overflow)
    }
}

/// Sets each node's layer to the longest path of drawn links that leads to it.
fn layers(nodes: &mut [NodeFacts], links: &[LinkFacts]) -> Result<(), ModelError> {
    let drawn: Vec<_> = links
        .iter()
        .filter(|l| l.amount.size() > 0.0)
        .map(|l| (l.from, l.to))
        .collect();
    let mut leaving = vec![Vec::new(); nodes.len()];
    for &(from, to) in &drawn {
        leaving[from].push(to);
    }
    for at in forward(nodes.len(), &drawn) {
        let next = nodes[at].layer + 1;
        for &to in &leaving[at] {
            nodes[to].layer = nodes[to].layer.max(next);
        }
    }
    let deepest = nodes.iter().map(|n| n.layer).max().unwrap_or(0);
    limit(deepest + 1, FLOW_LAYERS, "flow.layers")
}
