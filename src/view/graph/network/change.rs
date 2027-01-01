//! What a user edits in a [`GraphView`](super::GraphView): the nodes and links with their changes.

use std::collections::{BTreeMap, BTreeSet};

use super::super::data::{Graph, GraphLink, GraphNode, REACH};
use crate::model::base::{Id, ModelError};
use crate::model::graph::{Editable, check_name, insert, take, unknown};

/// The most nodes and links that changes lead to.
const MOST_NODES: usize = 20_000;
const MOST_LINKS: usize = 40_000;

/// The nodes and links of a graph that a user edits. The host keeps them in an [`EditHistory`].
///
/// [`EditHistory`]: crate::model::graph::EditHistory
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphData {
    nodes: Vec<GraphNode>,
    links: Vec<GraphLink>,
}

/// One step of a user in a [`GraphData`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum GraphChange {
    /// New nodes and links, each with its position in its list.
    Add {
        /// The nodes.
        nodes: Vec<(usize, GraphNode)>,
        /// The links, also those of the new nodes.
        links: Vec<(usize, GraphLink)>,
    },
    /// Nodes, with all links at them, and further links go.
    Remove {
        /// The nodes.
        nodes: Vec<Id>,
        /// The links.
        links: Vec<Id>,
    },
    /// Nodes with the new places of their top left corners.
    Move(Vec<(Id, [f32; 2])>),
    /// Another name and second line for a node.
    Rename {
        /// The node.
        id: Id,
        /// Its name.
        name: String,
        /// Its second line.
        detail: Option<String>,
    },
    /// Another name for a link, or none.
    Label {
        /// The link.
        id: Id,
        /// Its name.
        label: Option<String>,
    },
}

impl GraphData {
    /// These nodes and links.
    ///
    /// # Errors
    ///
    /// Those of [`GraphState::set_data`](super::GraphState::set_data).
    pub fn new(nodes: Vec<GraphNode>, links: Vec<GraphLink>) -> Result<GraphData, ModelError> {
        let graph = Graph::new(nodes, links)?;
        Ok(GraphData::of(&graph))
    }

    pub(super) fn of(graph: &Graph) -> GraphData {
        GraphData {
            nodes: graph.nodes.to_vec(),
            links: graph.links.to_vec(),
        }
    }

    /// The nodes.
    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    /// The links.
    pub fn links(&self) -> &[GraphLink] {
        &self.links
    }

    fn node(&mut self, id: &Id) -> Result<&mut GraphNode, ModelError> {
        let mut nodes = self.nodes.iter_mut();
        nodes.find(|node| node.id == *id).ok_or_else(|| unknown(id))
    }

    fn add(
        &mut self,
        nodes: &[(usize, GraphNode)],
        links: &[(usize, GraphLink)],
    ) -> Result<GraphChange, ModelError> {
        let mut new = self.clone();
        insert(&mut new.nodes, nodes);
        insert(&mut new.links, links);
        // The whole of it is checked as the view checks it.
        *self = GraphData::new(new.nodes, new.links)?;
        Ok(GraphChange::Remove {
            nodes: nodes.iter().map(|(_, node)| node.id.clone()).collect(),
            links: links.iter().map(|(_, link)| link.id.clone()).collect(),
        })
    }

    fn remove(&mut self, nodes: &[Id], links: &[Id]) -> Result<GraphChange, ModelError> {
        let gone: BTreeSet<&Id> = nodes.iter().collect();
        let cut: BTreeSet<&Id> = links.iter().collect();
        let there: BTreeSet<&Id> = self.nodes.iter().map(GraphNode::id).collect();
        let linked: BTreeSet<&Id> = self.links.iter().map(GraphLink::id).collect();
        let mut missing = gone.difference(&there).chain(cut.difference(&linked));
        if let Some(id) = missing.next() {
            return Err(unknown(id));
        }
        let goes = |link: &GraphLink| {
            cut.contains(&link.id) || gone.contains(&link.from) || gone.contains(&link.to)
        };
        let links_go: Vec<bool> = self.links.iter().map(goes).collect();
        let nodes_go: Vec<bool> = self.nodes.iter().map(|n| gone.contains(&n.id)).collect();
        let links = take(&mut self.links, |at| links_go[at]);
        let nodes = take(&mut self.nodes, |at| nodes_go[at]);
        Ok(GraphChange::Add { nodes, links })
    }

    fn put(&mut self, places: &[(Id, [f32; 2])]) -> Result<GraphChange, ModelError> {
        let all: BTreeMap<&Id, usize> = self.nodes.iter().map(GraphNode::id).zip(0..).collect();
        let mut seen = BTreeSet::new();
        let mut spots = Vec::with_capacity(places.len());
        for (index, (id, place)) in places.iter().enumerate() {
            if !seen.insert(id) {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
            if place.iter().any(|v| !v.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
            if place.iter().any(|v| v.abs() > REACH) {
                return Err(ModelError::InvalidDomain);
            }
            spots.push(*all.get(id).ok_or_else(|| unknown(id))?);
        }
        let old = spots.iter().zip(places).map(|(&at, (id, place))| {
            let before = std::mem::replace(&mut self.nodes[at].at, *place);
            (id.clone(), before)
        });
        Ok(GraphChange::Move(old.collect()))
    }
}

/// Refuses names that are too long.
fn check(change: &GraphChange) -> Result<(), ModelError> {
    let both = |name: &str, more: Option<&str>| {
        check_name(name)?;
        check_name(more.unwrap_or_default())
    };
    match change {
        GraphChange::Add { nodes, links } => {
            let mut labels = links.iter().map(|(_, link)| link.name());
            labels.try_for_each(|label| both("", label))?;
            let mut nodes = nodes.iter().map(|(_, node)| node);
            nodes.try_for_each(|node| both(node.name(), node.second_line()))
        }
        GraphChange::Rename { name, detail, .. } => both(name, detail.as_deref()),
        GraphChange::Label { label, .. } => both("", label.as_deref()),
        GraphChange::Remove { .. } | GraphChange::Move(_) => Ok(()),
    }
}

impl Editable for GraphData {
    type Change = GraphChange;

    fn apply(&mut self, change: &GraphChange) -> Result<GraphChange, ModelError> {
        check(change)?;
        if let GraphChange::Add { nodes, links } = change {
            for (count, most, limit) in [
                (self.nodes.len() + nodes.len(), MOST_NODES, "graph_nodes"),
                (self.links.len() + links.len(), MOST_LINKS, "graph_links"),
            ] {
                if count > most {
                    return Err(ModelError::LimitExceeded { limit });
                }
            }
        }
        self.restore(change)
    }

    fn restore(&mut self, change: &GraphChange) -> Result<GraphChange, ModelError> {
        match change {
            GraphChange::Add { nodes, links } => self.add(nodes, links),
            GraphChange::Remove { nodes, links } => self.remove(nodes, links),
            GraphChange::Move(places) => self.put(places),
            GraphChange::Rename { id, name, detail } => {
                let node = self.node(id)?;
                Ok(GraphChange::Rename {
                    id: id.clone(),
                    name: std::mem::replace(&mut node.name, name.clone()),
                    detail: std::mem::replace(&mut node.detail, detail.clone()),
                })
            }
            GraphChange::Label { id, label } => {
                let mut links = self.links.iter_mut();
                let link = links.find(|link| link.id == *id);
                let link = link.ok_or_else(|| unknown(id))?;
                Ok(GraphChange::Label {
                    id: id.clone(),
                    label: std::mem::replace(&mut link.label, label.clone()),
                })
            }
        }
    }
}
