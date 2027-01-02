//! What a user changes in a topology (`graph-editing`).

use super::history::{Editable, check_name, free_id, insert, take, unknown};
use super::topology::{Connection, Health, System, SystemGroup, Topology};
use crate::model::base::{Id, ModelError};

/// One step of a user in a [`Topology`]. States are no step: they come from
/// [`Topology::take_report`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TopologyChange {
    /// New parts and connections, each with its position among those of its kind.
    Add {
        /// The groups.
        groups: Vec<(usize, SystemGroup)>,
        /// The systems.
        systems: Vec<(usize, System)>,
        /// The connections, also between parts that were there before.
        connections: Vec<(usize, Connection)>,
    },
    /// Systems and groups that go, with everything in them and all its connections, and other
    /// connections.
    Remove {
        /// The systems and groups.
        parts: Vec<Id>,
        /// The connections.
        connections: Vec<Id>,
    },
    /// Another group of a system or group.
    Place {
        /// The system or group.
        id: Id,
        /// The group that it is in; none at the top.
        within: Option<Id>,
    },
    /// Another name of a system or group.
    Rename {
        /// The system or group.
        id: Id,
        /// The name.
        name: String,
    },
    /// Another name of a connection.
    Label {
        /// The connection.
        id: Id,
        /// The name.
        name: Option<String>,
    },
}

type Parts = (Vec<SystemGroup>, Vec<System>, Vec<Connection>);

impl Topology {
    /// The change that adds a system, whose state nobody knows yet.
    pub fn added_system(&self, name: impl Into<String>, within: Option<&Id>) -> TopologyChange {
        let id = free_id("system", |id| self.parts().position(id).is_some());
        let mut system = System::new(id.as_str(), name, Health::Unknown);
        system.group = within.cloned();
        TopologyChange::Add {
            groups: Vec::new(),
            systems: vec![(usize::MAX, system)],
            connections: Vec::new(),
        }
    }

    /// The change that adds a group.
    pub fn added_group(&self, name: impl Into<String>, within: Option<&Id>) -> TopologyChange {
        let id = free_id("group", |id| self.parts().position(id).is_some());
        let mut group = SystemGroup::new(id.as_str(), name);
        group.within = within.cloned();
        TopologyChange::Add {
            groups: vec![(usize::MAX, group)],
            systems: Vec::new(),
            connections: Vec::new(),
        }
    }

    /// The change that connects two parts; nobody knows the state of the connection yet.
    pub fn connected(&self, from: &Id, to: &Id) -> TopologyChange {
        let known = |id: &Id| self.connections().iter().any(|link| link.id() == id);
        let id = free_id("connection", known);
        let link = Connection::new(id.as_str(), from.as_str(), to.as_str(), Health::Unknown);
        TopologyChange::Add {
            groups: Vec::new(),
            systems: Vec::new(),
            connections: vec![(usize::MAX, link)],
        }
    }

    /// Takes the states and second lines of a new report for the systems and connections that both
    /// have. What a user changed stays, and it is no step to undo: see [`EditHistory::revise`].
    ///
    /// A system that an undo or a redo brings back has the state that it had when it went. A host that
    /// got reports meanwhile takes the last one again then.
    ///
    /// [`EditHistory::revise`]: super::EditHistory::revise
    pub fn take_report(&mut self, report: &Topology) {
        let (groups, mut systems, mut connections) = self.taken_apart();
        for system in &mut systems {
            if let Some(at) = report.parts().position(&system.id)
                && !report.is_group(at)
            {
                system.health = report.health(at);
                let second = report.parts().items()[at].second_line();
                system.detail = second.map(str::to_owned);
            }
        }
        let known = report.connections().iter().map(|link| (link.id(), link));
        let known: std::collections::BTreeMap<_, _> = known.collect();
        for link in &mut connections {
            if let Some(new) = known.get(&link.id) {
                link.health = new.health;
            }
        }
        // Neither the parts nor their places change, so this cannot fail.
        if let Ok(next) = Topology::new(groups, systems, connections) {
            *self = next;
        }
    }

    fn taken_apart(&self) -> Parts {
        let mut groups = Vec::new();
        let mut systems = Vec::new();
        for (at, item) in self.parts().items().iter().enumerate() {
            let (id, name) = (item.id().clone(), item.name().to_owned());
            let above = item.parent().cloned();
            if self.is_group(at) {
                groups.push(SystemGroup {
                    id,
                    name,
                    within: above,
                });
            } else {
                systems.push(System {
                    id,
                    name,
                    detail: item.second_line().map(str::to_owned),
                    group: above,
                    health: self.health(at),
                });
            }
        }
        (groups, systems, self.links.clone())
    }
}

/// Refuses names that are too long.
fn check(change: &TopologyChange) -> Result<(), ModelError> {
    match change {
        TopologyChange::Add {
            groups,
            systems,
            connections,
        } => {
            let names = groups.iter().map(|(_, group)| group.name.as_str());
            let names = names.chain(systems.iter().map(|(_, system)| system.name.as_str()));
            let details = systems
                .iter()
                .filter_map(|(_, system)| system.detail.as_deref());
            let labels = connections.iter().filter_map(|(_, link)| link.title());
            names.chain(details).chain(labels).try_for_each(check_name)
        }
        TopologyChange::Rename { name, .. } => check_name(name),
        TopologyChange::Label { name, .. } => check_name(name.as_deref().unwrap_or_default()),
        TopologyChange::Remove { .. } | TopologyChange::Place { .. } => Ok(()),
    }
}

impl Editable for Topology {
    type Change = TopologyChange;

    /// # Errors
    ///
    /// Those of [`Topology::new`], [`ModelError::UnknownId`] for something that is not there,
    /// [`ModelError::LimitExceeded`] for a name above [`MOST_GRAPH_NAME`], and
    /// [`ModelError::InvalidDomain`] for a change of nothing.
    ///
    /// [`MOST_GRAPH_NAME`]: super::MOST_GRAPH_NAME
    fn apply(&mut self, change: &TopologyChange) -> Result<TopologyChange, ModelError> {
        check(change)?;
        self.restore(change)
    }

    fn restore(&mut self, change: &TopologyChange) -> Result<TopologyChange, ModelError> {
        let find = |id: &Id| self.parts().position(id).ok_or_else(|| unknown(id));
        let (mut groups, mut systems, mut links) = self.taken_apart();
        let count = groups.len();
        let back = match change {
            TopologyChange::Add {
                groups: more,
                systems: new,
                connections,
            } => {
                if more.is_empty() && new.is_empty() && connections.is_empty() {
                    return Err(ModelError::InvalidDomain);
                }
                insert(&mut groups, more);
                insert(&mut systems, new);
                insert(&mut links, connections);
                let ids = more.iter().map(|(_, group)| group.id.clone());
                TopologyChange::Remove {
                    parts: ids
                        .chain(new.iter().map(|(_, system)| system.id.clone()))
                        .collect(),
                    connections: connections
                        .iter()
                        .map(|(_, link)| link.id.clone())
                        .collect(),
                }
            }
            TopologyChange::Remove { parts, connections } => {
                let mut open = parts.iter().map(find).collect::<Result<Vec<_>, _>>()?;
                if open.is_empty() && connections.is_empty() {
                    return Err(ModelError::InvalidDomain);
                }
                if let Some(id) = connections
                    .iter()
                    .find(|id| !links.iter().any(|link| link.id == **id))
                {
                    return Err(unknown(id));
                }
                let mut goes = vec![false; self.parts().items().len()];
                while let Some(at) = open.pop() {
                    if !std::mem::replace(&mut goes[at], true) {
                        open.extend(self.parts().children(at));
                    }
                }
                let cut = |at: usize| {
                    let ends = self.ends(at).unwrap_or_default();
                    ends.iter().any(|end| goes[*end]) || connections.contains(&self.links[at].id)
                };
                TopologyChange::Add {
                    groups: take(&mut groups, |at| goes[at]),
                    systems: take(&mut systems, |at| goes[count + at]),
                    connections: take(&mut links, cut),
                }
            }
            TopologyChange::Place { id, within } => {
                let at = find(id)?;
                let above = if at < count {
                    &mut groups[at].within
                } else {
                    &mut systems[at - count].group
                };
                TopologyChange::Place {
                    id: id.clone(),
                    within: std::mem::replace(above, within.clone()),
                }
            }
            TopologyChange::Rename { id, name } => {
                let at = find(id)?;
                let old = if at < count {
                    &mut groups[at].name
                } else {
                    &mut systems[at - count].name
                };
                TopologyChange::Rename {
                    id: id.clone(),
                    name: std::mem::replace(old, name.clone()),
                }
            }
            TopologyChange::Label { id, name } => {
                let link = links.iter_mut().find(|link| link.id == *id);
                let link = link.ok_or_else(|| unknown(id))?;
                TopologyChange::Label {
                    id: id.clone(),
                    name: std::mem::replace(&mut link.name, name.clone()),
                }
            }
        };
        *self = Topology::new(groups, systems, links)?;
        Ok(back)
    }
}
