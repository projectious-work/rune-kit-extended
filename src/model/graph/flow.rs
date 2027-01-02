//! A graph that a user builds from kinds of nodes with ports (`node-editor`): what may be connected,
//! and changes that come with their way back.

use std::collections::{BTreeMap, BTreeSet};

use super::arrange::{Arrangement, Direction, arrange};
use crate::model::base::{Id, ModelError};

/// The most kinds of nodes.
pub const MOST_FLOW_KINDS: usize = 200;
/// The most ports of a kind.
pub const MOST_FLOW_PORTS: usize = 32;
/// The most nodes of a graph that is edited.
pub const MOST_FLOW_NODES: usize = 500;
/// The most links of a graph that is edited.
pub const MOST_FLOW_LINKS: usize = 1_000;

/// How far from the middle a node can stand, in points.
const FAR: f32 = 1_000_000.0;

/// Whether links end or start at a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PortWay {
    /// Links end there.
    In,
    /// Links start there.
    Out,
}

/// A port that all nodes of a kind have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowPort {
    id: Id,
    name: String,
    way: PortWay,
    carries: Option<String>,
    many: bool,
}

impl FlowPort {
    /// A port at which one link ends.
    pub fn input(id: impl Into<String>, name: impl Into<String>) -> FlowPort {
        FlowPort {
            id: Id::new(id),
            name: name.into(),
            way: PortWay::In,
            carries: None,
            many: false,
        }
    }

    /// A port at which any number of links start.
    pub fn output(id: impl Into<String>, name: impl Into<String>) -> FlowPort {
        FlowPort {
            way: PortWay::Out,
            many: true,
            ..FlowPort::input(id, name)
        }
    }

    /// What it carries, such as "Table". Only ports that carry the same are linked, and a port that
    /// does not say it fits all.
    #[must_use]
    pub fn carries(mut self, what: impl Into<String>) -> FlowPort {
        self.carries = Some(what.into());
        self
    }

    /// Whether more than one link may be at it.
    #[must_use]
    pub fn many(mut self, many: bool) -> FlowPort {
        self.many = many;
        self
    }

    /// Its identity within the kind.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether links end or start at it.
    pub fn way(&self) -> PortWay {
        self.way
    }

    /// Whether more than one link may be at it.
    pub fn takes_many(&self) -> bool {
        self.many
    }

    /// What it carries.
    pub fn content(&self) -> Option<&str> {
        self.carries.as_deref()
    }
}

/// A kind of node that a user can add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowKind {
    id: Id,
    name: String,
    ports: Vec<FlowPort>,
}

impl FlowKind {
    /// A kind with its ports, in the order in which they show.
    pub fn new(id: impl Into<String>, name: impl Into<String>, ports: Vec<FlowPort>) -> FlowKind {
        FlowKind {
            id: Id::new(id),
            name: name.into(),
            ports,
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its ports.
    pub fn ports(&self) -> &[FlowPort] {
        &self.ports
    }

    /// The port of an identity.
    pub fn port(&self, id: &Id) -> Option<&FlowPort> {
        self.ports.iter().find(|port| port.id == *id)
    }
}

/// A node: its kind, name and place.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowNode {
    id: Id,
    kind: Id,
    name: String,
    at: [f32; 2],
}

impl FlowNode {
    /// A node whose top left corner is at `at`, in points.
    pub fn new(
        id: impl Into<String>,
        kind: impl Into<String>,
        name: impl Into<String>,
        at: [f32; 2],
    ) -> FlowNode {
        FlowNode {
            id: Id::new(id),
            kind: Id::new(kind),
            name: name.into(),
            at,
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// Its kind.
    pub fn kind(&self) -> &Id {
        &self.kind
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its top left corner.
    pub fn at(&self) -> [f32; 2] {
        self.at
    }
}

/// A port of a node.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PortRef {
    /// The node.
    pub node: Id,
    /// The port of its kind.
    pub port: Id,
}

impl PortRef {
    /// The port `port` of the node `node`.
    pub fn new(node: impl Into<String>, port: impl Into<String>) -> PortRef {
        PortRef {
            node: Id::new(node),
            port: Id::new(port),
        }
    }
}

/// A link from an output of a node to an input of another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowLink {
    id: Id,
    from: PortRef,
    to: PortRef,
}

impl FlowLink {
    /// A link from the output `from` to the input `to`.
    pub fn new(id: impl Into<String>, from: PortRef, to: PortRef) -> FlowLink {
        FlowLink {
            id: Id::new(id),
            from,
            to,
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The output that it starts at.
    pub fn from(&self) -> &PortRef {
        &self.from
    }

    /// The input that it ends at.
    pub fn to(&self) -> &PortRef {
        &self.to
    }
}

/// Why a [`Flow`] refuses a change or its data.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FlowError {
    /// The data is wrong in itself.
    #[error(transparent)]
    Data(#[from] ModelError),
    /// Both ports are inputs, or both are outputs.
    #[error("a link goes from an output to an input")]
    SameWay,
    /// Both ports are of the same node, or the link would close a circle.
    #[error("the links would form a circle")]
    Circle,
    /// The ports carry different things.
    #[error("one port carries {from}, the other one {to}")]
    OtherContent {
        /// What the output carries.
        from: String,
        /// What the input carries.
        to: String,
    },
    /// The two ports are linked already.
    #[error("the ports are linked already")]
    Linked,
    /// The port takes only one link and has it.
    #[error("the port takes no further link")]
    Taken,
}

impl FlowError {
    /// The stable code of the error (`RKA-026`).
    pub fn code(&self) -> &'static str {
        match self {
            FlowError::Data(error) => error.code(),
            FlowError::SameWay => "same_way",
            FlowError::Circle => "circle",
            FlowError::OtherContent { .. } => "other_content",
            FlowError::Linked => "linked",
            FlowError::Taken => "taken",
        }
    }
}

/// One step of a user.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FlowChange {
    /// New nodes and links. The links may be at nodes that are there already.
    Add {
        /// The nodes.
        nodes: Vec<FlowNode>,
        /// The links.
        links: Vec<FlowLink>,
    },
    /// Nodes and links that go. The links at a node go with it.
    Remove {
        /// The nodes.
        nodes: Vec<Id>,
        /// The links.
        links: Vec<Id>,
    },
    /// New places of nodes.
    Move(Vec<(Id, [f32; 2])>),
    /// A new name of a node.
    Rename {
        /// The node.
        id: Id,
        /// The name.
        name: String,
    },
}

/// A graph of nodes with ports, checked. Links never form a circle unless the host allows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flow {
    kinds: Vec<FlowKind>,
    nodes: BTreeMap<Id, FlowNode>,
    links: BTreeMap<Id, FlowLink>,
    circles: bool,
}

impl Flow {
    /// A graph without nodes, for nodes of these kinds.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_FLOW_KINDS`] or [`MOST_FLOW_PORTS`], and
    /// [`ModelError::DuplicateId`] for two kinds, or two ports of a kind, with the same identity.
    pub fn new(kinds: Vec<FlowKind>) -> Result<Flow, ModelError> {
        limit(kinds.len(), MOST_FLOW_KINDS, "flow_kinds")?;
        unique(kinds.iter().map(|kind| &kind.id))?;
        for kind in &kinds {
            limit(kind.ports.len(), MOST_FLOW_PORTS, "flow_ports")?;
            unique(kind.ports.iter().map(|port| &port.id))?;
        }
        Ok(Flow {
            kinds,
            ..Flow::default()
        })
    }

    /// Whether links may form circles.
    #[must_use]
    pub fn circles(mut self, circles: bool) -> Flow {
        self.circles = circles;
        self
    }

    /// Whether links may form circles; they may not unless the host says so.
    pub fn allows_circles(&self) -> bool {
        self.circles
    }

    /// The kinds that a node can have.
    pub fn kinds(&self) -> &[FlowKind] {
        &self.kinds
    }

    /// The nodes, by identity.
    pub fn nodes(&self) -> impl ExactSizeIterator<Item = &FlowNode> {
        self.nodes.values()
    }

    /// The links, by identity.
    pub fn links(&self) -> impl ExactSizeIterator<Item = &FlowLink> {
        self.links.values()
    }

    /// The node of an identity.
    pub fn node(&self, id: &Id) -> Option<&FlowNode> {
        self.nodes.get(id)
    }

    /// The link of an identity.
    pub fn link(&self, id: &Id) -> Option<&FlowLink> {
        self.links.get(id)
    }

    /// The kind of a node.
    pub fn kind_of(&self, node: &FlowNode) -> Option<&FlowKind> {
        self.kinds.iter().find(|kind| kind.id == node.kind)
    }

    /// The port that a reference means.
    pub fn port(&self, port: &PortRef) -> Option<&FlowPort> {
        self.kind_of(self.nodes.get(&port.node)?)?.port(&port.port)
    }

    /// The links at a port.
    pub fn links_at(&self, port: &PortRef) -> impl Iterator<Item = &FlowLink> {
        let links = self.links.values();
        links.filter(move |link| link.from == *port || link.to == *port)
    }

    /// Whether a new link between two ports is possible, whichever is given first. It says which is the
    /// output and which the input.
    ///
    /// # Errors
    ///
    /// The [`FlowError`] that says why not.
    pub fn can_link(&self, a: &PortRef, b: &PortRef) -> Result<[PortRef; 2], FlowError> {
        let [from, to] = self.directed(a, b)?;
        self.free(&from, &to)?;
        if !self.circles && (from.node == to.node || self.reaches(&to.node, &from.node)) {
            return Err(FlowError::Circle);
        }
        Ok([from, to])
    }

    /// Every port that a new link from or to `port` can end at, in the order of the nodes and their
    /// ports: those for which [`Flow::can_link`] agrees, found in one go.
    pub fn targets(&self, port: &PortRef) -> Vec<PortRef> {
        let Some(own) = self.port(port) else {
            return Vec::new();
        };
        let mut used = BTreeSet::new();
        let mut linked = BTreeSet::new();
        // The links in the direction in which a new one would close a circle.
        let mut near: BTreeMap<&Id, Vec<&Id>> = BTreeMap::new();
        for link in self.links.values() {
            used.extend([&link.from, &link.to]);
            for (end, other) in [(&link.from, &link.to), (&link.to, &link.from)] {
                if end == port {
                    linked.insert(other);
                }
            }
            let [near_end, far_end] = match own.way {
                PortWay::Out => [&link.to.node, &link.from.node],
                PortWay::In => [&link.from.node, &link.to.node],
            };
            near.entry(near_end).or_default().push(far_end);
        }
        if !own.many && used.contains(port) {
            return Vec::new();
        }
        let mut closed = BTreeSet::new();
        if !self.circles {
            closed.insert(&port.node);
            let mut next = vec![&port.node];
            while let Some(node) = next.pop() {
                let on = near.get(node).into_iter().flatten();
                next.extend(on.filter(|node| closed.insert(**node)));
            }
        }
        let mut out = Vec::new();
        for node in self.nodes.values().filter(|n| !closed.contains(&n.id)) {
            for other in self.kind_of(node).map_or(&[][..], |kind| kind.ports()) {
                let same = own.carries.is_none()
                    || other.carries.is_none()
                    || own.carries == other.carries;
                if other.way == own.way || !same {
                    continue;
                }
                let at = PortRef {
                    node: node.id.clone(),
                    port: other.id.clone(),
                };
                if (other.many || !used.contains(&at)) && !linked.contains(&at) {
                    out.push(at);
                }
            }
        }
        out
    }

    fn directed(&self, a: &PortRef, b: &PortRef) -> Result<[PortRef; 2], FlowError> {
        let find = |port: &PortRef| {
            let missing = || ModelError::UnknownId {
                id: port.port.clone(),
            };
            if !self.nodes.contains_key(&port.node) {
                let id = port.node.clone();
                return Err(ModelError::UnknownId { id });
            }
            self.port(port).ok_or_else(missing)
        };
        let (first, second) = (find(a)?, find(b)?);
        let (out, into, ends) = match (first.way, second.way) {
            (PortWay::Out, PortWay::In) => (first, second, [a, b]),
            (PortWay::In, PortWay::Out) => (second, first, [b, a]),
            _ => return Err(FlowError::SameWay),
        };
        if let (Some(from), Some(to)) = (&out.carries, &into.carries)
            && from != to
        {
            let (from, to) = (from.clone(), to.clone());
            return Err(FlowError::OtherContent { from, to });
        }
        Ok(ends.map(PortRef::clone))
    }

    fn free(&self, from: &PortRef, to: &PortRef) -> Result<(), FlowError> {
        if self.links.values().any(|l| l.from == *from && l.to == *to) {
            return Err(FlowError::Linked);
        }
        for port in [from, to] {
            let many = self.port(port).is_some_and(|port| port.many);
            if !many && self.links_at(port).next().is_some() {
                return Err(FlowError::Taken);
            }
        }
        Ok(())
    }

    /// Whether links lead from one node to another one.
    fn reaches(&self, from: &Id, to: &Id) -> bool {
        let mut near: BTreeMap<&Id, Vec<&Id>> = BTreeMap::new();
        for link in self.links.values() {
            near.entry(&link.from.node).or_default().push(&link.to.node);
        }
        let (mut next, mut seen) = (vec![from], BTreeSet::from([from]));
        while let Some(node) = next.pop() {
            if node == to {
                return true;
            }
            let on = near.get(node).into_iter().flatten();
            next.extend(on.filter(|node| seen.insert(**node)));
        }
        false
    }

    /// Makes a change and gives the one that takes it back. A refused change leaves everything as it
    /// is.
    ///
    /// # Errors
    ///
    /// [`FlowError::Data`] for identities that are unknown or there already, places that are no numbers
    /// or too far away, and more than [`MOST_FLOW_NODES`] or [`MOST_FLOW_LINKS`]; the other errors for
    /// links that [`Flow::can_link`] refuses.
    pub fn apply(&mut self, change: &FlowChange) -> Result<FlowChange, FlowError> {
        match change {
            FlowChange::Add { nodes, links } => self.add(nodes, links),
            FlowChange::Remove { nodes, links } => self.remove(nodes, links),
            FlowChange::Move(places) => self.place(places),
            FlowChange::Rename { id, name } => {
                let node = self.nodes.get_mut(id);
                let node = node.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?;
                let name = std::mem::replace(&mut node.name, name.clone());
                Ok(FlowChange::Rename {
                    id: id.clone(),
                    name,
                })
            }
        }
    }

    fn add(&mut self, nodes: &[FlowNode], links: &[FlowLink]) -> Result<FlowChange, FlowError> {
        limit(
            self.nodes.len() + nodes.len(),
            MOST_FLOW_NODES,
            "flow_nodes",
        )?;
        limit(
            self.links.len() + links.len(),
            MOST_FLOW_LINKS,
            "flow_links",
        )?;
        let taken = |id: &Id| Err(FlowError::Data(ModelError::DuplicateId { id: id.clone() }));
        let mut next = self.clone();
        for (index, node) in nodes.iter().enumerate() {
            check_place(node.at, index)?;
            if next.kind_of(node).is_none() {
                let id = node.kind.clone();
                return Err(ModelError::UnknownId { id }.into());
            }
            if next.nodes.insert(node.id.clone(), node.clone()).is_some() {
                return taken(&node.id);
            }
        }
        for link in links {
            let [from, to] = next.directed(&link.from, &link.to)?;
            next.free(&from, &to)?;
            let link = FlowLink {
                from,
                to,
                ..link.clone()
            };
            let id = link.id.clone();
            if next.links.insert(id.clone(), link).is_some() {
                return taken(&id);
            }
        }
        // Once for all links: a circle has at least one of the new ones.
        if !self.circles && !links.is_empty() && next.has_circle() {
            return Err(FlowError::Circle);
        }
        *self = next;
        Ok(FlowChange::Remove {
            nodes: nodes.iter().map(|node| node.id.clone()).collect(),
            links: links.iter().map(|link| link.id.clone()).collect(),
        })
    }

    /// Those of these nodes and links that the graph can take, as if it got one after the other.
    pub(super) fn fitting(
        &self,
        nodes: &[FlowNode],
        links: &[FlowLink],
    ) -> (Vec<FlowNode>, Vec<FlowLink>) {
        let mut next = self.clone();
        // No graph takes more, so nothing behind them is worth the look.
        let nodes = nodes.iter().take(MOST_FLOW_NODES).filter(|node| {
            let fits = next.nodes.len() < MOST_FLOW_NODES
                && check_place(node.at, 0).is_ok()
                && next.kind_of(node).is_some()
                && !next.nodes.contains_key(&node.id);
            if fits {
                next.nodes.insert(node.id.clone(), (*node).clone());
            }
            fits
        });
        let nodes = nodes.cloned().collect();
        let links = links.iter().take(MOST_FLOW_LINKS).filter(|link| {
            if next.links.len() >= MOST_FLOW_LINKS || next.links.contains_key(&link.id) {
                return false;
            }
            let Ok([from, to]) = next.can_link(&link.from, &link.to) else {
                return false;
            };
            let id = link.id.clone();
            next.links.insert(id.clone(), FlowLink { id, from, to });
            true
        });
        let links = links.cloned().collect();
        (nodes, links)
    }

    fn has_circle(&self) -> bool {
        // Nodes without a link that ends there go, until none is left or only circles are.
        let mut ends: BTreeMap<&Id, usize> = BTreeMap::new();
        let mut near: BTreeMap<&Id, Vec<&Id>> = BTreeMap::new();
        for link in self.links.values() {
            ends.entry(&link.from.node).or_default();
            *ends.entry(&link.to.node).or_default() += 1;
            near.entry(&link.from.node).or_default().push(&link.to.node);
        }
        let free = ends.iter().filter(|(_, count)| **count == 0);
        let mut next: Vec<&Id> = free.map(|(id, _)| *id).collect();
        let mut gone = 0;
        while let Some(node) = next.pop() {
            gone += 1;
            for to in near.get(node).into_iter().flatten() {
                if let Some(count) = ends.get_mut(to) {
                    *count -= 1;
                    if *count == 0 {
                        next.push(to);
                    }
                }
            }
        }
        gone < ends.len()
    }

    fn remove(&mut self, nodes: &[Id], links: &[Id]) -> Result<FlowChange, FlowError> {
        let missing = nodes.iter().find(|id| !self.nodes.contains_key(id));
        let missing = missing.or(links.iter().find(|id| !self.links.contains_key(id)));
        if let Some(id) = missing {
            return Err(ModelError::UnknownId { id: id.clone() }.into());
        }
        let nodes: BTreeSet<&Id> = nodes.iter().collect();
        let links: BTreeSet<&Id> = links.iter().collect();
        let (gone, stay) = std::mem::take(&mut self.links)
            .into_iter()
            .partition(|(id, link)| {
                links.contains(id)
                    || nodes.contains(&link.from.node)
                    || nodes.contains(&link.to.node)
            });
        self.links = stay;
        let gone: BTreeMap<Id, FlowLink> = gone;
        let nodes = nodes.into_iter().filter_map(|id| self.nodes.remove(id));
        Ok(FlowChange::Add {
            nodes: nodes.collect(),
            links: gone.into_values().collect(),
        })
    }

    fn place(&mut self, places: &[(Id, [f32; 2])]) -> Result<FlowChange, FlowError> {
        unique(places.iter().map(|(id, _)| id))?;
        for (index, (id, at)) in places.iter().enumerate() {
            check_place(*at, index)?;
            if !self.nodes.contains_key(id) {
                return Err(ModelError::UnknownId { id: id.clone() }.into());
            }
        }
        let mut before = Vec::with_capacity(places.len());
        for (id, at) in places {
            if let Some(node) = self.nodes.get_mut(id) {
                before.push((id.clone(), std::mem::replace(&mut node.at, *at)));
            }
        }
        Ok(FlowChange::Move(before))
    }

    /// An identity that no node and no link has: `prefix` and the first free number.
    fn free_id(&self, prefix: &str, used: &mut BTreeSet<Id>) -> Id {
        let mut number = 1;
        loop {
            let id = Id::new(format!("{prefix}-{number}"));
            let taken = self.nodes.contains_key(&id) || self.links.contains_key(&id);
            if !taken && used.insert(id.clone()) {
                return id;
            }
            number += 1;
        }
    }

    /// The change that adds a node of a kind, named like it; `None` for an unknown kind.
    pub fn added(&self, kind: &Id, at: [f32; 2]) -> Option<FlowChange> {
        let kind = self.kinds.iter().find(|k| k.id == *kind)?;
        let node = FlowNode {
            id: self.free_id(kind.id.as_str(), &mut BTreeSet::new()),
            kind: kind.id.clone(),
            name: kind.name.clone(),
            at,
        };
        Some(FlowChange::Add {
            nodes: vec![node],
            links: Vec::new(),
        })
    }

    /// The change that links two ports, whichever is given first.
    ///
    /// # Errors
    ///
    /// Those of [`Flow::can_link`].
    pub fn linked(&self, a: &PortRef, b: &PortRef) -> Result<FlowChange, FlowError> {
        let [from, to] = self.can_link(a, b)?;
        let id = self.free_id("link", &mut BTreeSet::new());
        Ok(FlowChange::Add {
            nodes: Vec::new(),
            links: vec![FlowLink { id, from, to }],
        })
    }

    /// The change that adds a copy of nodes and of the links between them, moved by `by`. Unknown nodes
    /// are left out.
    pub fn copied(&self, nodes: &[Id], by: [f32; 2]) -> FlowChange {
        let mut used = BTreeSet::new();
        let mut names = BTreeMap::new();
        let mut copies = Vec::new();
        for node in nodes.iter().filter_map(|id| self.nodes.get(id)) {
            let id = self.free_id(node.kind.as_str(), &mut used);
            names.insert(&node.id, id.clone());
            copies.push(FlowNode {
                id,
                at: [node.at[0] + by[0], node.at[1] + by[1]],
                ..node.clone()
            });
        }
        let within = self.links.values().filter_map(|link| {
            let end = |port: &PortRef| {
                let node = names.get(&port.node)?.clone();
                let port = port.port.clone();
                Some(PortRef { node, port })
            };
            Some((end(&link.from)?, end(&link.to)?))
        });
        let links = within.map(|(from, to)| {
            let id = self.free_id("link", &mut used);
            FlowLink { id, from, to }
        });
        let links = links.collect();
        FlowChange::Add {
            nodes: copies,
            links,
        }
    }

    /// The change that arranges all nodes from left to right along the links; `None` where nothing
    /// moves. `size` gives the width and height of a node.
    ///
    /// # Errors
    ///
    /// Those of [`arrange`] for sizes that are no numbers, below 0 or too large.
    pub fn arranged(
        &self,
        size: impl Fn(&FlowNode) -> [f32; 2],
        gap: [f32; 2],
    ) -> Result<Option<FlowChange>, ModelError> {
        let at: BTreeMap<&Id, usize> = self.nodes.keys().zip(0..).collect();
        let sizes: Vec<_> = self.nodes.values().map(size).collect();
        let ends = |link: &FlowLink| Some([*at.get(&link.from.node)?, *at.get(&link.to.node)?]);
        let links: Vec<_> = self.links.values().filter_map(ends).collect();
        let how = Arrangement::Layers(Direction::Right);
        let done = arrange(how, &sizes, &links, gap)?;
        // The upper left corner of all stays where it is.
        let corner = |i: usize| {
            let places = self.nodes.values().map(|node| node.at[i]);
            places.reduce(f32::min).unwrap_or_default()
        };
        let corner = [corner(0), corner(1)];
        let moved = self.nodes.values().zip(done.places());
        let moved = moved.map(|(node, [x, y])| (node, [x + corner[0], y + corner[1]]));
        let moved = moved.filter(|(node, at)| node.at != *at);
        let moved: Vec<_> = moved.map(|(node, at)| (node.id.clone(), at)).collect();
        Ok((!moved.is_empty()).then_some(FlowChange::Move(moved)))
    }
}

fn limit(count: usize, most: usize, limit: &'static str) -> Result<(), ModelError> {
    if count > most {
        return Err(ModelError::LimitExceeded { limit });
    }
    Ok(())
}

fn unique<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<(), ModelError> {
    let mut known = BTreeSet::new();
    for id in ids {
        if !known.insert(id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(())
}

fn check_place(at: [f32; 2], index: usize) -> Result<(), ModelError> {
    if !at.iter().all(|v| v.is_finite()) {
        return Err(ModelError::NonFinite { index });
    }
    if at.iter().any(|v| v.abs() > FAR) {
        return Err(ModelError::InvalidDomain);
    }
    Ok(())
}

/// How many steps a [`FlowHistory`] keeps.
const STEPS: usize = 200;

/// A [`Flow`] with the steps back and forth. The host keeps it and gives it each change that it accepts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlowHistory {
    flow: Flow,
    undo: Vec<FlowChange>,
    redo: Vec<FlowChange>,
}

impl FlowHistory {
    /// A history that starts with this graph; there is nothing to undo.
    pub fn new(flow: Flow) -> FlowHistory {
        FlowHistory {
            flow,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The graph as it is now.
    pub fn flow(&self) -> &Flow {
        &self.flow
    }

    /// Makes a change. It can be undone, and what was undone before cannot be redone any more. The last
    /// 200 steps are kept.
    ///
    /// # Errors
    ///
    /// Those of [`Flow::apply`]; then nothing changes.
    pub fn apply(&mut self, change: &FlowChange) -> Result<(), FlowError> {
        let back = self.flow.apply(change)?;
        if self.undo.len() == STEPS {
            self.undo.remove(0);
        }
        self.undo.push(back);
        self.redo.clear();
        Ok(())
    }

    /// Whether there is a step to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is a step to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Takes the last step back; `false` where there is none.
    pub fn undo(&mut self) -> bool {
        step(&mut self.flow, &mut self.undo, &mut self.redo)
    }

    /// Makes the step again that was last undone; `false` where there is none.
    pub fn redo(&mut self) -> bool {
        step(&mut self.flow, &mut self.redo, &mut self.undo)
    }
}

fn step(flow: &mut Flow, from: &mut Vec<FlowChange>, to: &mut Vec<FlowChange>) -> bool {
    let Some(change) = from.pop() else {
        return false;
    };
    // The way back of a change always fits, because only these steps change the graph.
    let Ok(back) = flow.apply(&change) else {
        return false;
    };
    to.push(back);
    true
}
