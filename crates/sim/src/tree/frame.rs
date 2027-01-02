//! `TreeFrame`: where all nodes are at one moment.

use std::sync::Arc;

use super::{NodeId, Place3, Placing};

/// In [`TreeFrame::parents`]: the node is a root.
pub const NO_PARENT: u32 = u32::MAX;

/// Which nodes there are, parents first.
#[derive(Debug)]
pub(super) struct Order {
    pub layout: u64,
    pub ids: Vec<NodeId>,
    pub parents: Vec<u32>,
    /// The position of each slot in `ids`.
    pub positions: Vec<u32>,
}

/// Where all nodes of a [`Tree`](super::Tree) are in the world at one moment: what a renderer reads.
/// It never changes, and a copy costs nothing. All lists have the same length and order.
#[derive(Clone, Debug)]
pub struct TreeFrame<P: Placing = Place3> {
    order: Arc<Order>,
    matrices: Arc<[P::Matrix]>,
    shown: Arc<[bool]>,
}

/// Two frames are equal if they show the same, whatever their [`layout`](TreeFrame::layout) is.
impl<P: Placing> PartialEq for TreeFrame<P> {
    fn eq(&self, other: &Self) -> bool {
        self.order.ids == other.order.ids
            && self.order.parents == other.order.parents
            && self.matrices == other.matrices
            && self.shown == other.shown
    }
}

impl<P: Placing> TreeFrame<P> {
    pub(super) fn new(order: Arc<Order>, matrices: Vec<P::Matrix>, shown: Vec<bool>) -> Self {
        TreeFrame {
            order,
            matrices: matrices.into(),
            shown: shown.into(),
        }
    }

    /// A number for the nodes and their order. While it stays, each node keeps its position, and only
    /// matrices and visibility can change. It differs after nodes came, went or moved to another parent,
    /// and after a return to an earlier moment with other nodes: then a table by [`NodeId`] is out of date.
    pub fn layout(&self) -> u64 {
        self.order.layout
    }

    /// How many nodes there are.
    pub fn len(&self) -> usize {
        self.order.ids.len()
    }

    /// Whether there is no node.
    pub fn is_empty(&self) -> bool {
        self.order.ids.is_empty()
    }

    /// All nodes, parents first, hidden ones too.
    pub fn ids(&self) -> &[NodeId] {
        &self.order.ids
    }

    /// The position of each parent in [`ids`](Self::ids), or [`NO_PARENT`].
    pub fn parents(&self) -> &[u32] {
        &self.order.parents
    }

    /// Where each node is in the world.
    pub fn matrices(&self) -> &[P::Matrix] {
        &self.matrices
    }

    /// Whether each node is drawn. A node whose place grew beyond all numbers is not.
    pub fn shown(&self) -> &[bool] {
        &self.shown
    }

    /// The position of a node in the lists.
    pub fn position(&self, id: NodeId) -> Option<usize> {
        let position = *self.order.positions.get(id.slot())? as usize;
        (self.order.ids.get(position) == Some(&id)).then_some(position)
    }

    /// What lies between this frame and the next one, for drawing between two steps by
    /// [`SimClock::blend`](crate::SimClock::blend). A node that is new in `next` stands where it is there.
    pub fn blend(&self, next: &TreeFrame<P>, part: f64) -> TreeFrame<P> {
        let part = if part.is_nan() {
            1.0
        } else {
            part.clamp(0.0, 1.0) as f32
        };
        let between = |from: &P::Matrix, to: &P::Matrix| {
            // Most nodes of a large scene stand still.
            if from == to {
                *to
            } else {
                P::between(from, to, part)
            }
        };
        let matrices = if self.layout() == next.layout() {
            let pairs = self.matrices.iter().zip(next.matrices.iter());
            pairs.map(|(from, to)| between(from, to)).collect()
        } else {
            let all = next.ids().iter().zip(next.matrices.iter());
            all.map(|(id, to)| {
                let from = self.position(*id).and_then(|at| self.matrices.get(at));
                from.map_or(*to, |from| between(from, to))
            })
            .collect()
        };
        TreeFrame {
            order: Arc::clone(&next.order),
            matrices,
            shown: Arc::clone(&next.shown),
        }
    }
}
