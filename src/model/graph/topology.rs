//! Systems with their groups, connections and states (`topology-view`): the checks and what is summed
//! up for each group. Where everything stands is in `boxes`.

use std::collections::BTreeSet;

use super::tree::{Tree, TreeItem};
use crate::model::base::{Id, ModelError};

/// The most systems, groups and connections of a topology.
pub const MOST_SYSTEMS: usize = 2_000;
/// The most groups of a topology.
pub const MOST_SYSTEM_GROUPS: usize = 500;
/// The most connections of a topology.
pub const MOST_CONNECTIONS: usize = 5_000;

/// How a system or connection is doing, from the best to the worst.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Health {
    /// It works.
    Ok,
    /// Nobody knows, for example because no report arrives.
    #[default]
    Unknown,
    /// It works, but something is wrong.
    Warning,
    /// It does not work.
    Failed,
}

impl Health {
    /// Every state, the worst first.
    pub const ALL: [Health; 4] = [Health::Failed, Health::Warning, Health::Unknown, Health::Ok];

    /// Whether an operator has to look at it.
    pub fn is_problem(self) -> bool {
        self != Health::Ok
    }
}

/// A system: an identity, a name, its state and where it belongs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) detail: Option<String>,
    pub(super) group: Option<Id>,
    pub(super) health: Health,
}

impl System {
    /// A system without a group.
    pub fn new(id: impl Into<String>, name: impl Into<String>, health: Health) -> System {
        System {
            id: Id::new(id),
            name: name.into(),
            detail: None,
            group: None,
            health,
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The group that it belongs to.
    #[must_use]
    pub fn within(mut self, group: impl Into<String>) -> System {
        self.group = Some(Id::new(group));
        self
    }

    /// A second line, such as a kind or what is wrong.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> System {
        self.detail = Some(detail.into());
        self
    }
}

/// A group of systems, such as a zone, a cluster or a site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemGroup {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) within: Option<Id>,
}

impl SystemGroup {
    /// A group at the top.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> SystemGroup {
        SystemGroup {
            id: Id::new(id),
            name: name.into(),
            within: None,
        }
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The group that it is part of.
    #[must_use]
    pub fn within(mut self, group: impl Into<String>) -> SystemGroup {
        self.within = Some(Id::new(group));
        self
    }
}

/// A connection from one system or group to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub(super) id: Id,
    pub(super) from: Id,
    pub(super) to: Id,
    pub(super) name: Option<String>,
    pub(super) health: Health,
}

impl Connection {
    /// A connection from `from` to `to`.
    pub fn new(
        id: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        health: Health,
    ) -> Connection {
        Connection {
            id: Id::new(id),
            from: Id::new(from),
            to: Id::new(to),
            name: None,
            health,
        }
    }

    /// What it is, such as a protocol.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Connection {
        self.name = Some(name.into());
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The system or group that it starts at.
    pub fn from(&self) -> &Id {
        &self.from
    }

    /// The system or group that it ends at.
    pub fn to(&self) -> &Id {
        &self.to
    }

    /// What it is.
    pub fn title(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Its state.
    pub fn health(&self) -> Health {
        self.health
    }
}

/// Systems, their groups and connections, checked. Its parts are the groups in the host's order and
/// then the systems, and each has a position among them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    tree: Tree,
    groups: usize,
    health: Vec<Health>,
    /// How many systems of each state a part holds, in the order of [`Health::ALL`].
    counts: Vec<[usize; 4]>,
    pub(super) links: Vec<Connection>,
    ends: Vec<[usize; 2]>,
}

impl Topology {
    /// Checks the parts.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_SYSTEMS`], [`MOST_SYSTEM_GROUPS`] or
    /// [`MOST_CONNECTIONS`], [`ModelError::DuplicateId`] for an identity that two systems or groups, or
    /// two connections, have, [`ModelError::UnknownId`] for a group or an end that is not there,
    /// [`ModelError::ParentCycle`] for groups that are part of themselves, and
    /// [`ModelError::InvalidDomain`] for a connection between a group and something in it.
    pub fn new(
        groups: Vec<SystemGroup>,
        systems: Vec<System>,
        connections: Vec<Connection>,
    ) -> Result<Topology, ModelError> {
        for (count, most, limit) in [
            (groups.len(), MOST_SYSTEM_GROUPS, "system_groups"),
            (systems.len(), MOST_SYSTEMS, "systems"),
            (connections.len(), MOST_CONNECTIONS, "connections"),
        ] {
            if count > most {
                return Err(ModelError::LimitExceeded { limit });
            }
        }
        let count = groups.len();
        let names: BTreeSet<&Id> = groups.iter().map(|g| &g.id).collect();
        let around = groups.iter().map(|g| g.within.as_ref());
        let around = around.chain(systems.iter().map(|s| s.group.as_ref()));
        // A system is no group: nothing stands in it.
        if let Some(id) = around.flatten().find(|id| !names.contains(id)) {
            return Err(ModelError::UnknownId { id: id.clone() });
        }
        let above = |item: TreeItem, id: Option<Id>| match id {
            Some(id) => item.below(id.as_str()),
            None => item,
        };
        let mut health = vec![Health::Ok; count];
        let mut items = Vec::with_capacity(count + systems.len());
        for group in groups {
            let item = TreeItem::new(group.id.as_str(), group.name);
            items.push(above(item, group.within));
        }
        for system in systems {
            let item = TreeItem::new(system.id.as_str(), system.name);
            let item = match system.detail {
                Some(detail) => item.detail(detail),
                None => item,
            };
            items.push(above(item, system.group));
            health.push(system.health);
        }
        let tree = Tree::new(items)?;
        let mut counts = vec![[0; 4]; health.len()];
        for at in count..health.len() {
            let state = Health::ALL.iter().position(|h| *h == health[at]);
            let state = state.unwrap_or_default();
            let mut above = Some(at);
            while let Some(part) = above {
                counts[part][state] += 1;
                health[part] = health[part].max(health[at]);
                above = tree.parent(part);
            }
        }
        let mut topology = Topology {
            tree,
            groups: count,
            health,
            counts,
            links: Vec::new(),
            ends: Vec::new(),
        };
        topology.connect(connections)?;
        Ok(topology)
    }

    fn connect(&mut self, connections: Vec<Connection>) -> Result<(), ModelError> {
        let mut known = BTreeSet::new();
        for link in connections {
            if !known.insert(link.id.clone()) {
                return Err(ModelError::DuplicateId { id: link.id });
            }
            let find = |id: &Id| {
                let found = self.tree.position(id);
                found.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
            };
            let ends = [find(&link.from)?, find(&link.to)?];
            if ends[0] != ends[1] && (self.holds(ends[0], ends[1]) || self.holds(ends[1], ends[0]))
            {
                return Err(ModelError::InvalidDomain);
            }
            self.links.push(link);
            self.ends.push(ends);
        }
        Ok(())
    }

    /// Whether a part is within another one, at any depth.
    pub(crate) fn holds(&self, outer: usize, inner: usize) -> bool {
        let mut above = self.tree.parent(inner);
        while let Some(at) = above {
            if at == outer {
                return true;
            }
            above = self.tree.parent(at);
        }
        false
    }

    /// The groups and systems as a hierarchy, for their identities, names and second lines.
    pub fn parts(&self) -> &Tree {
        &self.tree
    }

    /// Whether the part at this position is a group.
    pub fn is_group(&self, at: usize) -> bool {
        at < self.groups
    }

    /// The state of a part; for a group the worst one of the systems in it.
    pub fn health(&self, at: usize) -> Health {
        self.health.get(at).copied().unwrap_or_default()
    }

    /// How many systems of a state are in a part.
    pub fn count(&self, at: usize, health: Health) -> usize {
        let state = Health::ALL.iter().position(|h| *h == health);
        let counts = self.counts.get(at).zip(state);
        counts.map_or(0, |(counts, state)| counts[state])
    }

    /// How many systems of a state there are.
    pub fn total(&self, health: Health) -> usize {
        let roots = self.tree.roots().iter();
        roots.map(|at| self.count(*at, health)).sum()
    }

    /// The connections, in the host's order.
    pub fn connections(&self) -> &[Connection] {
        &self.links
    }

    /// The positions of the two ends of a connection.
    pub fn ends(&self, link: usize) -> Option<[usize; 2]> {
        self.ends.get(link).copied()
    }
}
