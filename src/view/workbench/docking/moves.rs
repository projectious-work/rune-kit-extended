//! The changes of a [`DockingLayout`]: pure functions, without a window.

use std::collections::BTreeMap;

use rune_kit::{DockLayout, DockNode};

use super::layout::{
    ClosedPlace, ClosedTab, DockingLayout, DockingNode, FloatPlace, FloatingGroup, GroupId,
    PanelGroup,
};
use crate::model::base::Id;
use crate::view::workbench::layout::{PanelAxis, PanelSide};

/// Where a panel goes.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum PanelTarget {
    /// Into the tabs of a group, before the tab at this index; at the end if there is none.
    Tab(GroupId, usize),
    /// A docked group of its own on this side of a docked group.
    Beside(GroupId, PanelSide),
    /// A docked group of its own along this edge of the area.
    Edge(PanelSide),
    /// A floating group of its own.
    Float(FloatPlace),
    /// A group in a window of its own.
    Window,
}

/// What a split gives the new group, and what an edge of the area gives it.
const HALF: f32 = 0.5;
const EDGE: f32 = 0.3;

fn node(tree: DockNode<u32>, groups: &mut BTreeMap<u32, PanelGroup>) -> Option<DockingNode> {
    Some(match tree {
        DockNode::Leaf(id) => DockingNode::Group(groups.remove(&id)?),
        DockNode::Split {
            axis,
            ratio,
            first,
            second,
        } => DockingNode::split(
            axis.into(),
            ratio,
            node(*first, groups)?,
            node(*second, groups)?,
        ),
    })
}

fn tree(node: &DockingNode) -> DockNode<u32> {
    match node {
        DockingNode::Group(group) => DockNode::Leaf(group.id.0),
        DockingNode::Split {
            axis,
            ratio,
            first,
            second,
        } => DockNode::Split {
            axis: (*axis).into(),
            ratio: *ratio,
            first: Box::new(tree(first)),
            second: Box::new(tree(second)),
        },
    }
}

/// The group at the near or far end of a part.
fn end(node: &DockingNode, far: bool) -> &PanelGroup {
    match node {
        DockingNode::Group(group) => group,
        DockingNode::Split { first, second, .. } => end(if far { second } else { first }, far),
    }
}

/// The place of a docked group, told by what it shares its split with.
fn beside(node: &DockingNode, id: GroupId) -> Option<(Id, PanelSide, f32)> {
    let DockingNode::Split {
        axis,
        ratio,
        first,
        second,
    } = node
    else {
        return None;
    };
    let is = |node: &DockingNode| matches!(node, DockingNode::Group(g) if g.id == id);
    let (before, after) = match axis {
        PanelAxis::Horizontal => (PanelSide::Left, PanelSide::Right),
        PanelAxis::Vertical => (PanelSide::Top, PanelSide::Bottom),
    };
    if is(first) {
        Some((end(second, false).active.clone(), before, *ratio))
    } else if is(second) {
        Some((end(first, true).active.clone(), after, 1.0 - ratio))
    } else {
        beside(first, id).or_else(|| beside(second, id))
    }
}

impl PanelGroup {
    /// Takes a panel out; its neighbor shows if it did.
    fn remove(&mut self, panel: &Id) {
        let Some(at) = self.panels.iter().position(|p| p == panel) else {
            return;
        };
        self.panels.remove(at);
        if self.active == *panel
            && let Some(next) = self.panels.get(at).or(self.panels.last())
        {
            self.active = next.clone();
        }
    }
}

impl DockingLayout {
    /// The docked groups in the form that Rune Kit draws.
    pub(super) fn dock(&self) -> DockLayout<u32> {
        DockLayout::from_root(self.root.as_ref().map(tree))
    }

    /// Changes the docked groups with Rune's operations; `new` is a group that they may add.
    fn edit(&mut self, new: Option<PanelGroup>, step: impl FnOnce(&mut DockLayout<u32>)) {
        let mut dock = self.dock();
        let own = self.docked().into_iter().cloned().chain(new);
        let mut groups: BTreeMap<u32, PanelGroup> = own.map(|g| (g.id.0, g)).collect();
        step(&mut dock);
        self.root = dock.root().cloned().and_then(|n| node(n, &mut groups));
    }

    pub(super) fn resize(&mut self, path: &rune_kit::DockPath, ratio: f32) {
        self.edit(None, |dock| {
            dock.set_ratio(path, ratio);
        });
    }

    fn change(&mut self, id: GroupId, step: impl FnOnce(&mut PanelGroup)) {
        let mut open: Vec<&mut DockingNode> = self.root.iter_mut().collect();
        let mut found = None;
        while let Some(node) = open.pop() {
            match node {
                DockingNode::Group(group) if group.id == id => {
                    found = Some(group);
                    break;
                }
                DockingNode::Group(_) => {}
                DockingNode::Split { first, second, .. } => open.extend([&mut **first, second]),
            }
        }
        let others = self.floating.iter_mut().map(|f| &mut f.group);
        let mut others = others.chain(&mut self.windows);
        if let Some(group) = found.or_else(|| others.find(|g| g.id == id)) {
            step(group);
        }
    }

    /// Removes a group from wherever it is.
    fn drop_group(&mut self, id: GroupId) {
        self.floating.retain(|f| f.group.id != id);
        self.windows.retain(|g| g.id != id);
        if self.docked().iter().any(|g| g.id == id) {
            self.edit(None, |dock| {
                dock.remove(&id.0);
            });
        }
    }

    /// The group with this identity, wherever it stands.
    pub fn find(&self, id: GroupId) -> Option<&PanelGroup> {
        self.groups().into_iter().find(|g| g.id == id)
    }

    pub(super) fn is_docked(&self, id: GroupId) -> bool {
        self.docked().iter().any(|g| g.id == id)
    }

    /// The lowest identity that no group has.
    fn free(&self) -> GroupId {
        let used = self.groups();
        let free = (1..=u32::MAX).find(|n| used.iter().all(|g| g.id.0 != *n));
        GroupId(free.unwrap_or_default())
    }

    /// Shows a panel in front of the others of its group, and a floating group in front of the
    /// others.
    pub(super) fn activate(&mut self, panel: &Id) {
        let Some(id) = self.group_of(panel).map(|g| g.id) else {
            return;
        };
        self.change(id, |group| group.active = panel.clone());
        self.raise(id);
    }

    pub(super) fn raise(&mut self, id: GroupId) {
        if let Some(at) = self.floating.iter().position(|f| f.group.id == id) {
            let group = self.floating.remove(at);
            self.floating.push(group);
        }
    }

    pub(super) fn place(&mut self, id: GroupId, place: FloatPlace) {
        for floating in self.floating.iter_mut().filter(|f| f.group.id == id) {
            floating.place = place;
        }
    }

    /// Whether moving `panel`, the only one of its group `from`, to `target` changes nothing.
    fn is_there(&self, from: &PanelGroup, target: PanelTarget) -> bool {
        match target {
            PanelTarget::Tab(to, _) | PanelTarget::Beside(to, _) => to == from.id,
            PanelTarget::Edge(_) => {
                matches!(&self.root, Some(DockingNode::Group(g)) if g.id == from.id)
            }
            PanelTarget::Float(_) => false,
            PanelTarget::Window => self.windows.iter().any(|g| g.id == from.id),
        }
    }

    /// Moves an open panel. A target that does not exist, or that it has already, changes nothing.
    /// A panel that was alone in its group keeps the identity of that group.
    pub(super) fn shift(&mut self, panel: &Id, target: PanelTarget) {
        let Some(from) = self.group_of(panel).cloned() else {
            return;
        };
        let exists = match target {
            PanelTarget::Tab(to, _) => self.find(to).is_some(),
            PanelTarget::Beside(to, _) => self.is_docked(to),
            _ => true,
        };
        let alone = from.panels.len() == 1;
        if !exists || (alone && self.is_there(&from, target)) {
            return;
        }
        if let PanelTarget::Tab(to, at) = target
            && to == from.id
        {
            return self.reorder(to, panel, at);
        }
        let id = if alone { from.id } else { self.free() };
        if alone {
            self.drop_group(from.id);
        } else {
            self.change(from.id, |group| group.remove(panel));
        }
        self.insert(panel, id, target);
    }

    fn reorder(&mut self, id: GroupId, panel: &Id, at: usize) {
        self.change(id, |group| {
            let Some(from) = group.panels.iter().position(|p| p == panel) else {
                return;
            };
            let moved = group.panels.remove(from);
            let at = if from < at { at - 1 } else { at };
            group.panels.insert(at.min(group.panels.len()), moved);
            group.active = panel.clone();
        });
    }

    /// Adds a panel that is not open; where it needs a group of its own, that is `id`.
    fn insert(&mut self, panel: &Id, id: GroupId, target: PanelTarget) {
        let group = PanelGroup {
            id,
            panels: vec![panel.clone()],
            active: panel.clone(),
        };
        match target {
            PanelTarget::Tab(to, at) => {
                self.change(to, |group| {
                    group
                        .panels
                        .insert(at.min(group.panels.len()), panel.clone());
                });
                self.activate(panel);
            }
            PanelTarget::Beside(to, side) => self.split(group, to, side, HALF),
            PanelTarget::Edge(side) => self.edit(Some(group), |dock| {
                dock.dock_at_root(id.0, side.edge(), EDGE);
            }),
            PanelTarget::Float(place) => self.floating.push(FloatingGroup { group, place }),
            PanelTarget::Window => self.windows.push(group),
        }
    }

    fn split(&mut self, group: PanelGroup, to: GroupId, side: PanelSide, share: f32) {
        let id = group.id.0;
        self.edit(Some(group), |dock| {
            dock.dock_at_leaf(id, &to.0, side.edge(), share);
        });
    }

    /// Closes an open panel and remembers where it was.
    pub(super) fn close(&mut self, panel: &Id) {
        let Some(group) = self.group_of(panel) else {
            return;
        };
        let (id, alone) = (group.id, group.panels.len() == 1);
        let at = group.panels.iter().position(|p| p == panel).unwrap_or(0);
        let near = group.panels.get(at.wrapping_sub(1));
        let near = near.or(group.panels.get(at + 1)).cloned();
        let place = self.root.as_ref().filter(|_| alone);
        let place = place.and_then(|root| beside(root, id));
        self.closed.push(match (near, place) {
            (Some(near), _) => ClosedTab {
                id: panel.clone(),
                beside: Some(near),
                place: ClosedPlace::Tab,
            },
            (None, Some((beside, side, share))) => ClosedTab {
                id: panel.clone(),
                beside: Some(beside),
                place: ClosedPlace::Beside(side, share),
            },
            (None, None) => ClosedTab {
                id: panel.clone(),
                beside: None,
                place: ClosedPlace::Tab,
            },
        });
        if alone {
            self.drop_group(id);
        } else {
            self.change(id, |group| group.remove(panel));
        }
    }

    /// Opens a panel that is not open: where it was if its neighbor is still open, otherwise along
    /// the right edge.
    pub(super) fn restore(&mut self, panel: &Id) {
        if self.group_of(panel).is_some() {
            return;
        }
        let at = self.closed.iter().position(|c| c.id == *panel);
        let closed = at.map(|at| self.closed.remove(at));
        let near = closed.and_then(|c| {
            let group = self.group_of(c.beside.as_ref()?)?;
            let after = group
                .panels
                .iter()
                .position(|p| Some(p) == c.beside.as_ref());
            Some((group.id, after? + 1, c.place))
        });
        let id = self.free();
        match near {
            Some((to, _, ClosedPlace::Beside(side, share))) if self.is_docked(to) => {
                let group = PanelGroup::new(id.0, panel.clone(), []);
                self.split(group, to, side, share);
            }
            Some((to, at, _)) => self.insert(panel, id, PanelTarget::Tab(to, at)),
            None => self.insert(panel, id, PanelTarget::Edge(PanelSide::Right)),
        }
    }

    /// Docks a whole group that floats or stands in a window along an edge of the area.
    pub(super) fn dock_group(&mut self, id: GroupId, side: PanelSide) {
        let Some(group) = self.find(id).filter(|_| !self.is_docked(id)).cloned() else {
            return;
        };
        self.drop_group(id);
        self.edit(Some(group), |dock| {
            dock.dock_at_root(id.0, side.edge(), EDGE);
        });
    }

    /// Lets a whole group float.
    pub(super) fn float_group(&mut self, id: GroupId, place: FloatPlace) {
        let Some(group) = self.find(id).cloned() else {
            return;
        };
        self.drop_group(id);
        self.floating.push(FloatingGroup { group, place });
    }
}
