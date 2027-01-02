//! `Branch`: a part of a tree as plain data.

use super::{NO_PARENT, Node, NodeId, Place3, Placing, Tree};
use crate::SimError;

/// A node with all below it, apart from any tree: a figure to be set up many times, a part of a world
/// that is loaded, or a stored scene. It may come from a file; [`Tree::paste`] checks it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Branch<T, P = Place3> {
    /// Each node with the position of its parent before it.
    nodes: Vec<(u32, Node<T, P>)>,
}

impl<T, P: Placing> Branch<T, P> {
    /// A branch of one node.
    pub fn new(top: Node<T, P>) -> Branch<T, P> {
        Branch {
            nodes: vec![(NO_PARENT, top)],
        }
    }

    /// Adds a node below the one at the position `parent` and returns its position. The first has 0.
    pub fn add(&mut self, parent: usize, node: Node<T, P>) -> Result<usize, SimError> {
        let position = self.nodes.len();
        let parent = u32::try_from(parent)
            .ok()
            .filter(|p| (*p as usize) < position)
            .ok_or(SimError::UnknownId)?;
        self.nodes.push((parent, node));
        Ok(position)
    }

    /// The nodes in their order, each with the position of its parent; the first has none.
    pub fn nodes(&self) -> impl Iterator<Item = (Option<usize>, &Node<T, P>)> {
        let parent = |p: u32| (p != NO_PARENT).then_some(p as usize);
        self.nodes.iter().map(move |(p, node)| (parent(*p), node))
    }

    /// Checks the order, the places and how deep each node stands.
    fn depth(&self) -> Result<usize, SimError> {
        let reason = "a branch needs one top, and each parent before its children";
        let wrong = || SimError::InvalidShape { reason };
        let mut depths: Vec<usize> = Vec::with_capacity(self.nodes.len());
        for (at, (parent, node)) in self.nodes.iter().enumerate() {
            node.place.checked()?;
            depths.push(match depths.get(*parent as usize) {
                Some(above) => above + 1,
                None if at == 0 && *parent == NO_PARENT => 0,
                None => return Err(wrong()),
            });
        }
        depths.into_iter().max().ok_or_else(wrong)
    }
}

impl<T: Clone, P: Placing> Tree<T, P> {
    /// A copy of a node and all below it.
    pub fn copy(&self, id: NodeId) -> Option<Branch<T, P>> {
        let top = self.get(id)?;
        let mut branch = Branch::new(top.clone());
        // The nodes on the way down to the present one, with their positions.
        let mut way = vec![(id, 0_u32)];
        for (id, node) in self.branch(id).skip(1) {
            let parent = self.parent(id)?;
            while way.last().is_some_and(|(above, _)| *above != parent) {
                way.pop();
            }
            let (_, above) = *way.last()?;
            way.push((id, u32::try_from(branch.nodes.len()).ok()?));
            branch.nodes.push((above, node.clone()));
        }
        Some(branch)
    }

    /// Puts a copy of a branch below a parent, or as a root, and returns its top. If anything in the branch
    /// is not valid, nothing is put.
    pub fn paste(
        &mut self,
        parent: Option<NodeId>,
        branch: &Branch<T, P>,
    ) -> Result<NodeId, SimError> {
        let deepest = branch.depth()?;
        self.check_room(branch.nodes.len(), self.depth_below(parent)? + deepest)?;
        let mut ids: Vec<NodeId> = Vec::with_capacity(branch.nodes.len());
        for (above, node) in &branch.nodes {
            let parent = ids.get(*above as usize).copied().or(parent);
            ids.push(self.insert(parent, node.clone())?);
        }
        ids.first().copied().ok_or(SimError::UnknownId)
    }
}
