//! A large graph of points: its nodes and links, their checks and where they stand (`network-layouts`).

use std::collections::{BTreeMap, BTreeSet};

use super::arrange::{ArrangeWork, Arranged, Arrangement, Direction};
use crate::model::base::{Id, ModelError};

/// The width of the lightest and of the heaviest node, in points.
const LEAST: f32 = 12.0;
const MOST: f32 = 44.0;
/// The least room between two nodes, beside and below each other: for their names, and between two
/// layers also for the lines.
fn gap(how: Arrangement) -> [f32; 2] {
    match how {
        Arrangement::Layers(Direction::Right) => [150.0, 26.0],
        Arrangement::Layers(Direction::Down) => [60.0, 110.0],
        _ => [44.0, 36.0],
    }
}

/// The most groups that a network has.
const GROUPS: usize = 100;

/// A node of a [`Network`]: an identity and a name, and if wanted a group and a weight.
#[derive(Clone, Debug, PartialEq)]
pub struct NetworkNode {
    id: Id,
    pub(super) name: String,
    pub(super) group: Option<String>,
    weight: Option<f32>,
}

impl NetworkNode {
    /// A node without a group, as heavy as it has links.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> NetworkNode {
        NetworkNode {
            id: Id::new(id),
            name: name.into(),
            group: None,
            weight: None,
        }
    }

    /// The name of the group it belongs to.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> NetworkNode {
        self.group = Some(group.into());
        self
    }

    /// How large it is drawn against the others, instead of by the number of its links.
    #[must_use]
    pub fn weight(mut self, weight: f32) -> NetworkNode {
        self.weight = Some(weight);
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The name of its group.
    pub fn group_name(&self) -> Option<&str> {
        self.group.as_deref()
    }
}

/// A graph whose nodes have places. It holds no Rune item and can be made in any thread.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Network {
    nodes: Vec<NetworkNode>,
    links: Vec<[usize; 2]>,
    /// The nodes that a node is linked with, in either direction, without itself.
    near: Vec<Vec<usize>>,
    pub(super) groups: Vec<String>,
    group_of: Vec<Option<usize>>,
    by_id: BTreeMap<Id, usize>,
    /// The middle and the width of each node.
    pub(super) middles: Vec<[f32; 2]>,
    widths: Vec<f32>,
    pub(super) ways: Vec<Vec<[f32; 2]>>,
    origin: [f32; 2],
    size: [f32; 2],
}

/// The work of placing the nodes of a [`Network`], in steps.
#[derive(Clone, Debug)]
pub struct NetworkWork {
    network: Network,
    work: ArrangeWork,
}

impl NetworkWork {
    /// Does at most so many steps and says whether all nodes have a place; see [`ArrangeWork::advance`].
    pub fn advance(&mut self, steps: usize) -> bool {
        self.work.advance(steps)
    }

    /// Does what is left and gives the network.
    pub fn finish(mut self) -> Network {
        self.network.place(&self.work.finish());
        self.network
    }
}

/// The widths of the nodes: the area grows with the weight.
fn widths(nodes: &[NetworkNode], near: &[Vec<usize>]) -> Vec<f32> {
    let weights: Vec<f32> = nodes
        .iter()
        .zip(near)
        .map(|(node, near)| node.weight.unwrap_or(near.len() as f32))
        .collect();
    let most = weights.iter().copied().fold(0.0_f32, f32::max);
    weights
        .iter()
        .map(|w| {
            let share = if most > 0.0 { (w / most).sqrt() } else { 0.0 };
            LEAST + (MOST - LEAST) * share
        })
        .collect()
}

impl Network {
    /// Checks a graph and prepares its arrangement. Each link names its two nodes.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for an identity that two nodes have, [`ModelError::UnknownId`]
    /// for a link to a node that is not there, [`ModelError::NonFinite`] for a weight that is
    /// no number, [`ModelError::InvalidDomain`] for one below 0, and [`ModelError::LimitExceeded`]
    /// above the limits of [`ArrangeWork::new`] or above 100 groups.
    pub fn prepare(
        nodes: Vec<NetworkNode>,
        links: &[(Id, Id)],
        how: Arrangement,
    ) -> Result<NetworkWork, ModelError> {
        Network::checked(nodes, links, Vec::new())?.rearrange(how)
    }

    /// The work of giving the nodes other places. What comes out has them; [`Network::places`] of it
    /// is what a [`NetworkChange::Arrange`] takes.
    ///
    /// # Errors
    ///
    /// Those of [`ArrangeWork::new`].
    ///
    /// [`NetworkChange::Arrange`]: super::NetworkChange::Arrange
    pub fn rearrange(&self, how: Arrangement) -> Result<NetworkWork, ModelError> {
        let sizes: Vec<[f32; 2]> = self.widths.iter().map(|w| [*w, *w]).collect();
        Ok(NetworkWork {
            work: ArrangeWork::new(how, &sizes, &self.links, gap(how))?,
            network: self.clone(),
        })
    }

    /// A network without places. The `groups` that are known already keep their positions.
    pub(super) fn checked(
        nodes: Vec<NetworkNode>,
        links: &[(Id, Id)],
        mut groups: Vec<String>,
    ) -> Result<Network, ModelError> {
        let mut by_id = BTreeMap::new();
        // Where there is no room for one more, a new group takes the position of one without nodes, so
        // that the others keep theirs.
        let mut free = Vec::new();
        let used: BTreeSet<&str> = nodes.iter().filter_map(NetworkNode::group_name).collect();
        if groups.len() + used.len() > GROUPS {
            let unused = groups.iter().enumerate();
            let unused = unused.filter(|(_, name)| !used.contains(name.as_str()));
            free = unused.map(|(at, _)| at).rev().collect::<Vec<_>>();
            // As long as there is room for all, a group that comes back finds its position again.
            let there: BTreeSet<&str> = groups.iter().map(String::as_str).collect();
            let fresh = used.difference(&there).count();
            let needed = (groups.len() + fresh).saturating_sub(GROUPS);
            free.drain(..free.len().saturating_sub(needed));
        }
        let known = groups.iter().cloned().enumerate();
        let mut names: BTreeMap<String, usize> = known.map(|(at, name)| (name, at)).collect();
        let mut group_of = Vec::with_capacity(nodes.len());
        for (index, node) in nodes.iter().enumerate() {
            if by_id.insert(node.id.clone(), index).is_some() {
                let id = node.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
            match node.weight {
                Some(w) if !w.is_finite() => return Err(ModelError::NonFinite { index }),
                Some(w) if w < 0.0 => return Err(ModelError::InvalidDomain),
                _ => {}
            }
            group_of.push(node.group.as_deref().map(|name| {
                *names.entry(name.to_owned()).or_insert_with(|| {
                    if let Some(at) = free.pop() {
                        name.clone_into(&mut groups[at]);
                        return at;
                    }
                    groups.push(name.to_owned());
                    groups.len() - 1
                })
            }));
        }
        if groups.len() > GROUPS {
            return Err(ModelError::LimitExceeded {
                limit: "network_groups",
            });
        }
        let find = |id: &Id| {
            by_id
                .get(id)
                .copied()
                .ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        };
        let links = links
            .iter()
            .map(|(from, to)| Ok([find(from)?, find(to)?]))
            .collect::<Result<Vec<_>, ModelError>>()?;
        let mut near = vec![BTreeSet::new(); nodes.len()];
        for &[a, b] in links.iter().filter(|[a, b]| a != b) {
            near[a].insert(b);
            near[b].insert(a);
        }
        let near: Vec<Vec<usize>> = near.into_iter().map(|n| n.into_iter().collect()).collect();
        let widths = widths(&nodes, &near);
        Ok(Network {
            nodes,
            links,
            near,
            groups,
            group_of,
            by_id,
            middles: Vec::new(),
            widths,
            ways: Vec::new(),
            origin: [0.0; 2],
            size: [0.0; 2],
        })
    }

    /// Arranges a graph in one go.
    ///
    /// # Errors
    ///
    /// Those of [`Network::prepare`].
    pub fn new(
        nodes: Vec<NetworkNode>,
        links: &[(Id, Id)],
        how: Arrangement,
    ) -> Result<Network, ModelError> {
        Ok(Network::prepare(nodes, links, how)?.finish())
    }

    fn place(&mut self, arranged: &Arranged) {
        self.middles = arranged
            .places()
            .iter()
            .zip(&self.widths)
            .map(|([x, y], w)| [x + w / 2.0, y + w / 2.0])
            .collect();
        self.ways = arranged.ways().to_vec();
        self.origin = [0.0; 2];
        self.size = arranged.size();
    }

    /// Finds the frame around all nodes and links again.
    pub(super) fn measure(&mut self) {
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        let nodes = self.middles.iter().zip(&self.widths);
        let nodes = nodes.map(|(middle, width)| (middle, width / 2.0));
        for (point, reach) in nodes.chain(self.ways.iter().flatten().map(|point| (point, 0.0))) {
            for axis in 0..2 {
                low[axis] = low[axis].min(point[axis] - reach);
                high[axis] = high[axis].max(point[axis] + reach);
            }
        }
        if self.middles.is_empty() {
            (low, high) = ([0.0; 2], [0.0; 2]);
        }
        self.origin = low;
        self.size = [high[0] - low[0], high[1] - low[1]];
    }

    /// The nodes, in the host's order.
    pub fn nodes(&self) -> &[NetworkNode] {
        &self.nodes
    }

    /// The links as positions of their nodes, in the host's order.
    pub fn links(&self) -> &[[usize; 2]] {
        &self.links
    }

    /// The names of the groups, in the order in which the nodes name them first. A group that lost its
    /// last node to a change stays, so that the others keep their colours.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }

    /// The group of the node at this position.
    pub fn group_of(&self, node: usize) -> Option<usize> {
        self.group_of.get(node).copied().flatten()
    }

    /// The position of a node.
    pub fn position(&self, id: &Id) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// The nodes that the node at this position is linked with.
    pub fn neighbours(&self, node: usize) -> &[usize] {
        self.near.get(node).map_or(&[], Vec::as_slice)
    }

    /// The width of the largest node; 1 where there is none.
    pub fn widest(&self) -> f32 {
        let widths = (0..self.nodes().len()).filter_map(|at| self.width(at));
        widths.fold(1.0, f32::max)
    }

    /// Whether links lead from one node to another one, and from that one back.
    pub fn directions(&self, node: usize, other: usize) -> [bool; 2] {
        let has = |from, to| self.links.contains(&[from, to]);
        [has(node, other), has(other, node)]
    }

    /// The middle of the node at this position.
    pub fn middle(&self, node: usize) -> Option<[f32; 2]> {
        self.middles.get(node).copied()
    }

    /// The width of the node at this position.
    pub fn width(&self, node: usize) -> Option<f32> {
        self.widths.get(node).copied()
    }

    /// The top left corner of all nodes together: 0, 0 until a user moves nodes.
    pub fn origin(&self) -> [f32; 2] {
        self.origin
    }

    /// The width and height of all nodes together.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    /// The points between its two nodes that a link goes through.
    pub fn way(&self, link: usize) -> &[[f32; 2]] {
        self.ways.get(link).map_or(&[], Vec::as_slice)
    }

    /// The node at a point, or the nearest one whose edge is at most `slack` away.
    pub fn at(&self, [x, y]: [f32; 2], slack: f32) -> Option<usize> {
        let reach = |at: usize| {
            let [mx, my] = self.middles[at];
            (mx - x).hypot(my - y) - self.widths[at] / 2.0
        };
        (0..self.middles.len())
            .map(|at| (reach(at), at))
            .filter(|(reach, _)| *reach <= slack)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, at)| at)
    }

    /// The nearest node that lies in this direction from another one: along `axis` (0 for x, 1 for
    /// y), towards smaller values where `back`, and more along the axis than beside it.
    pub fn beside(&self, from: usize, axis: usize, back: bool) -> Option<usize> {
        let start = self.middle(from)?;
        let sign = if back { -1.0 } else { 1.0 };
        (0..self.middles.len())
            .filter(|at| *at != from)
            .filter_map(|at| {
                let along = (self.middles[at][axis] - start[axis]) * sign;
                let aside = (self.middles[at][1 - axis] - start[1 - axis]).abs();
                (along > 0.0 && aside <= along).then_some((along + aside, at))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, at)| at)
    }

    /// The nodes whose name contains `text`, in any case, in the host's order.
    pub fn find(&self, text: &str) -> Vec<usize> {
        let wanted = text.trim().to_lowercase();
        let holds = |node: &NetworkNode| node.name.to_lowercase().contains(&wanted);
        (0..self.nodes.len())
            .filter(|&at| !wanted.is_empty() && holds(&self.nodes[at]))
            .collect()
    }
}
