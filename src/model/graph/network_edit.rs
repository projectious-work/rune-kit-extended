//! What a user changes in a network (`graph-editing`).

use super::arrange::{MOST_ARRANGED_LINKS, MOST_ARRANGED_NODES};
use super::history::{Editable, check_name, free_id, insert, take, unknown};
use super::network::{Network, NetworkNode};
use crate::model::base::{Id, ModelError};

/// How far from 0 a place may be, in points.
const FARTHEST: f32 = 1_000_000.0;
/// The room that a new node keeps to the others.
const ROOM: f32 = 48.0;

/// A node with its position in the list and its place.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedNode {
    /// Its position among the nodes.
    pub at: usize,
    /// The node.
    pub node: NetworkNode,
    /// Its middle.
    pub middle: [f32; 2],
}

/// A link with its position in the list and its way.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedLink {
    /// Its position among the links.
    pub at: usize,
    /// The node that it starts at.
    pub from: Id,
    /// The node that it ends at.
    pub to: Id,
    /// The points that it goes through; none where it leads directly.
    pub way: Vec<[f32; 2]>,
}

/// The places of all nodes and the ways of all links of a [`Network`].
#[derive(Clone, Debug, PartialEq)]
pub struct NetworkPlaces {
    middles: Vec<[f32; 2]>,
    ways: Vec<Vec<[f32; 2]>>,
}

/// One step of a user in a [`Network`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum NetworkChange {
    /// New nodes and links.
    Add {
        /// The nodes.
        nodes: Vec<PlacedNode>,
        /// The links, also between nodes that were there before.
        links: Vec<PlacedLink>,
    },
    /// Nodes that go, with their links, and other links by their positions.
    Remove {
        /// The nodes.
        nodes: Vec<Id>,
        /// The positions of the links.
        links: Vec<usize>,
    },
    /// Other places of nodes. Their links lead directly then, other than those named here.
    Move {
        /// The nodes with the new places of their middles.
        nodes: Vec<(Id, [f32; 2])>,
        /// Links by their positions, with the points that they go through.
        ways: Vec<(usize, Vec<[f32; 2]>)>,
    },
    /// Another name and group of a node.
    Rename {
        /// The node.
        id: Id,
        /// The name.
        name: String,
        /// The name of the group.
        group: Option<String>,
    },
    /// Other places for everything, from [`Network::places`].
    Arrange(NetworkPlaces),
}

fn check_points<'a>(points: impl IntoIterator<Item = &'a [f32; 2]>) -> Result<(), ModelError> {
    for (index, point) in points.into_iter().enumerate() {
        if point.iter().any(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if point.iter().any(|v| v.abs() > FARTHEST) {
            return Err(ModelError::InvalidDomain);
        }
    }
    Ok(())
}

/// The links of a network with the identities of their ends.
type Named = Vec<((Id, Id), Vec<[f32; 2]>)>;

impl Network {
    /// Where everything stands.
    pub fn places(&self) -> NetworkPlaces {
        NetworkPlaces {
            middles: self.middles.clone(),
            ways: self.ways.clone(),
        }
    }

    /// The positions of the links between two nodes, in either direction.
    pub fn links_between(&self, a: &Id, b: &Id) -> Vec<usize> {
        let Some((a, b)) = self.position(a).zip(self.position(b)) else {
            return Vec::new();
        };
        let links = self.links().iter().enumerate();
        let links = links.filter(|(_, ends)| **ends == [a, b] || **ends == [b, a]);
        links.map(|(at, _)| at).collect()
    }

    /// The change that adds a node at the free place next to `at`, linked from another node if wanted.
    pub fn added(
        &self,
        name: impl Into<String>,
        group: Option<String>,
        from: Option<&Id>,
        at: [f32; 2],
    ) -> NetworkChange {
        let id = free_id("node", |id| self.position(id).is_some());
        let node = NetworkNode::new(id.as_str(), name);
        let node = match group {
            Some(group) => node.group(group),
            None => node,
        };
        let links = from.map(|from| self.link(from, &id));
        NetworkChange::Add {
            nodes: vec![PlacedNode {
                at: self.nodes().len(),
                node,
                middle: self.free_place(at),
            }],
            links: links.into_iter().collect(),
        }
    }

    /// The change that links two nodes.
    pub fn linked(&self, from: &Id, to: &Id) -> NetworkChange {
        NetworkChange::Add {
            nodes: Vec::new(),
            links: vec![self.link(from, to)],
        }
    }

    fn link(&self, from: &Id, to: &Id) -> PlacedLink {
        PlacedLink {
            at: self.links().len(),
            from: from.clone(),
            to: to.clone(),
            way: Vec::new(),
        }
    }

    /// The nearest place around a point where a new node keeps clear of the others.
    fn free_place(&self, around: [f32; 2]) -> [f32; 2] {
        let free = |place: &[f32; 2]| self.at(*place, ROOM).is_none();
        let rings = (0..40_u8).flat_map(|ring| {
            let reach = f32::from(ring) * ROOM / 2.0;
            let steps = if ring == 0 { 1 } else { 16_u8 };
            (0..steps).map(move |step| {
                let turn = f32::from(step) * std::f32::consts::TAU / 16.0;
                [
                    around[0] + turn.cos() * reach,
                    around[1] + turn.sin() * reach,
                ]
            })
        });
        rings.into_iter().find(free).unwrap_or(around)
    }

    fn named_links(&self) -> Named {
        let id = |at: usize| self.nodes()[at].id().clone();
        let links = self.links().iter().zip(&self.ways);
        links
            .map(|([a, b], way)| ((id(*a), id(*b)), way.clone()))
            .collect()
    }

    /// The same network with other nodes and links.
    fn with(
        &self,
        nodes: Vec<(NetworkNode, [f32; 2])>,
        links: Named,
    ) -> Result<Network, ModelError> {
        for (count, most, limit) in [
            (nodes.len(), MOST_ARRANGED_NODES, "arranged_nodes"),
            (links.len(), MOST_ARRANGED_LINKS, "arranged_links"),
        ] {
            if count > most {
                return Err(ModelError::LimitExceeded { limit });
            }
        }
        let (nodes, middles): (Vec<_>, Vec<_>) = nodes.into_iter().unzip();
        let (links, ways): (Vec<_>, Vec<_>) = links.into_iter().unzip();
        let mut network = Network::checked(nodes, &links, self.groups.clone())?;
        network.middles = middles;
        network.ways = ways;
        network.measure();
        Ok(network)
    }

    fn placed(&self) -> Vec<(NetworkNode, [f32; 2])> {
        let nodes = self.nodes().iter().cloned();
        nodes.zip(self.middles.iter().copied()).collect()
    }

    fn add(
        &self,
        nodes: &[PlacedNode],
        links: &[PlacedLink],
    ) -> Result<(Network, NetworkChange), ModelError> {
        if nodes.is_empty() && links.is_empty() {
            return Err(ModelError::InvalidDomain);
        }
        let mut all = self.placed();
        let new = nodes
            .iter()
            .map(|new| (new.at, (new.node.clone(), new.middle)));
        insert(&mut all, &new.collect::<Vec<_>>());
        let mut ways = self.named_links();
        let new = links.iter().map(|new| {
            let ends = (new.from.clone(), new.to.clone());
            (new.at, (ends, new.way.clone()))
        });
        let back = NetworkChange::Remove {
            nodes: nodes.iter().map(|new| new.node.id().clone()).collect(),
            links: insert(&mut ways, &new.collect::<Vec<_>>()),
        };
        Ok((self.with(all, ways)?, back))
    }

    fn remove(
        &self,
        nodes: &[Id],
        links: &[usize],
    ) -> Result<(Network, NetworkChange), ModelError> {
        if nodes.is_empty() && links.is_empty() || links.iter().any(|at| *at >= self.links().len())
        {
            return Err(ModelError::InvalidDomain);
        }
        let mut gone = vec![false; self.nodes().len()];
        for id in nodes {
            gone[self.position(id).ok_or_else(|| unknown(id))?] = true;
        }
        let ends = self.links().iter();
        let mut cut: Vec<bool> = ends.map(|ends| ends.iter().any(|end| gone[*end])).collect();
        for at in links {
            cut[*at] = true;
        }
        let mut stay = self.placed();
        let nodes = take(&mut stay, |at| gone[at]).into_iter();
        let mut ways = self.named_links();
        let links = take(&mut ways, |at| cut[at]).into_iter();
        let back = NetworkChange::Add {
            nodes: nodes
                .map(|(at, (node, middle))| PlacedNode { at, node, middle })
                .collect(),
            links: links
                .map(|(at, ((from, to), way))| PlacedLink { at, from, to, way })
                .collect(),
        };
        Ok((self.with(stay, ways)?, back))
    }

    fn move_nodes(
        &mut self,
        nodes: &[(Id, [f32; 2])],
        ways: &[(usize, Vec<[f32; 2]>)],
    ) -> Result<NetworkChange, ModelError> {
        if nodes.is_empty() || ways.iter().any(|(at, _)| *at >= self.links().len()) {
            return Err(ModelError::InvalidDomain);
        }
        let mut moved = vec![None; self.nodes().len()];
        for (id, middle) in nodes {
            moved[self.position(id).ok_or_else(|| unknown(id))?] = Some(*middle);
        }
        let mut old = vec![None; self.links().len()];
        for (at, ends) in self.links().iter().enumerate() {
            if ends.iter().any(|end| moved[*end].is_some()) {
                old[at] = Some(Vec::new());
            }
        }
        for (at, way) in ways {
            old[*at] = Some(way.clone());
        }
        // What is new and what was change places.
        let mut back = Vec::new();
        for (at, new) in moved.into_iter().enumerate() {
            if let Some(new) = new {
                let was = std::mem::replace(&mut self.middles[at], new);
                back.push((self.nodes()[at].id().clone(), was));
            }
        }
        let mut before = Vec::new();
        for (at, new) in old.into_iter().enumerate() {
            if let Some(new) = new {
                before.push((at, std::mem::replace(&mut self.ways[at], new)));
            }
        }
        self.measure();
        Ok(NetworkChange::Move {
            nodes: back,
            ways: before,
        })
    }
}

/// Refuses names that are too long and places that are too far away or no numbers.
fn check(change: &NetworkChange) -> Result<(), ModelError> {
    let both = |name: &str, group: Option<&str>| {
        check_name(name)?;
        check_name(group.unwrap_or_default())
    };
    match change {
        NetworkChange::Add { nodes, links } => {
            check_points(nodes.iter().map(|new| &new.middle))?;
            check_points(links.iter().flat_map(|new| &new.way))?;
            let mut nodes = nodes.iter().map(|new| &new.node);
            nodes.try_for_each(|node| both(node.name(), node.group_name()))
        }
        NetworkChange::Move { nodes, ways } => {
            check_points(nodes.iter().map(|(_, middle)| middle))?;
            check_points(ways.iter().flat_map(|(_, way)| way))
        }
        NetworkChange::Rename { name, group, .. } => both(name, group.as_deref()),
        NetworkChange::Remove { .. } | NetworkChange::Arrange(_) => Ok(()),
    }
}

impl Editable for Network {
    type Change = NetworkChange;

    /// # Errors
    ///
    /// Those of [`Network::prepare`], [`ModelError::UnknownId`] for a node that is not there,
    /// [`ModelError::NonFinite`] for a place that is no number, [`ModelError::LimitExceeded`] for a
    /// name above [`MOST_GRAPH_NAME`], and [`ModelError::InvalidDomain`] for a change of nothing, a link
    /// that is not there, a place more than a million points away and places of another network.
    ///
    /// [`MOST_GRAPH_NAME`]: super::MOST_GRAPH_NAME
    fn apply(&mut self, change: &NetworkChange) -> Result<NetworkChange, ModelError> {
        check(change)?;
        self.restore(change)
    }

    fn restore(&mut self, change: &NetworkChange) -> Result<NetworkChange, ModelError> {
        let (next, back) = match change {
            NetworkChange::Add { nodes, links } => self.add(nodes, links)?,
            NetworkChange::Remove { nodes, links } => self.remove(nodes, links)?,
            NetworkChange::Move { nodes, ways } => return self.move_nodes(nodes, ways),
            NetworkChange::Rename { id, name, group } => {
                let at = self.position(id).ok_or_else(|| unknown(id))?;
                let mut nodes = self.placed();
                let node = &mut nodes[at].0;
                let back = NetworkChange::Rename {
                    id: id.clone(),
                    name: std::mem::replace(&mut node.name, name.clone()),
                    group: std::mem::replace(&mut node.group, group.clone()),
                };
                (self.with(nodes, self.named_links())?, back)
            }
            NetworkChange::Arrange(places) => {
                let NetworkPlaces { middles, ways } = places;
                if middles.len() != self.nodes().len() || ways.len() != self.links().len() {
                    return Err(ModelError::InvalidDomain);
                }
                let back = NetworkChange::Arrange(self.places());
                self.middles.clone_from(middles);
                self.ways.clone_from(ways);
                self.measure();
                return Ok(back);
            }
        };
        *self = next;
        Ok(back)
    }
}
