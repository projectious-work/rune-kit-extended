//! `Tree`: nodes with parents, children and data of the host.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use super::frame::{NO_PARENT, Order};
use super::{MAX_DEPTH, MAX_NODES, Place3, Placing, TreeFrame};
use crate::{Digest, SimError};

static LAYOUT: AtomicU64 = AtomicU64::new(1);

/// The identity of a node in its [`Tree`]. After a removal it is never given to another node of that
/// tree. A run that goes back to an earlier moment gives the same identities again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NodeId {
    slot: u32,
    generation: u32,
}

impl NodeId {
    pub(super) fn slot(self) -> usize {
        self.slot as usize
    }
}

/// A node: a name, a place relative to its parent, and the data of the host.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Node<T, P = Place3> {
    /// Its name, for [`Tree::find`]. Names may repeat.
    pub name: String,
    /// Where it is, relative to its parent.
    pub place: P,
    /// Whether it and all below it are not drawn.
    pub hidden: bool,
    /// What the host keeps with it.
    pub data: T,
}

impl<T, P: Placing> Node<T, P> {
    /// A node without a name at the origin of its parent.
    pub fn new(data: T) -> Node<T, P> {
        Node {
            name: String::new(),
            place: P::default(),
            hidden: false,
            data,
        }
    }

    /// Gives it a name.
    pub fn named(mut self, name: impl Into<String>) -> Node<T, P> {
        self.name = name.into();
        self
    }

    /// Puts it to a whole place.
    pub fn placed(mut self, place: P) -> Node<T, P> {
        self.place = place;
        self
    }

    /// Puts its origin there.
    pub fn at(mut self, at: P::Point) -> Node<T, P> {
        self.place = self.place.at(at);
        self
    }

    /// Turns it.
    pub fn turned(mut self, turn: P::Turn) -> Node<T, P> {
        self.place = self.place.turned(turn);
        self
    }

    /// Makes it larger or smaller along its own axes.
    pub fn scaled(mut self, scale: P::Point) -> Node<T, P> {
        self.place = self.place.scaled(scale);
        self
    }

    /// Leaves it and all below it out of the picture.
    pub fn hidden(mut self) -> Node<T, P> {
        self.hidden = true;
        self
    }
}

#[derive(Clone, Debug)]
struct Item<T, P> {
    node: Node<T, P>,
    parent: Option<u32>,
    children: Vec<u32>,
    /// How many nodes stand above it.
    depth: usize,
}

#[derive(Clone, Debug)]
struct Slot<T, P> {
    generation: u32,
    item: Option<Item<T, P>>,
}

/// The nodes that [`Tree::remove`] took out, parents first.
pub type Removed<T, P = Place3> = Vec<(NodeId, Node<T, P>)>;

/// Nodes in the relation of parents and children, with any number of roots. Nodes are visited parents
/// first, and children in their order.
#[derive(Clone, Debug)]
pub struct Tree<T, P = Place3> {
    slots: Vec<Slot<T, P>>,
    free: Vec<u32>,
    roots: Vec<u32>,
    layout: u64,
    order: OnceLock<Arc<Order>>,
}

impl<T, P> Default for Tree<T, P> {
    fn default() -> Self {
        Tree {
            slots: Vec::new(),
            free: Vec::new(),
            roots: Vec::new(),
            layout: LAYOUT.fetch_add(1, Ordering::Relaxed),
            order: OnceLock::new(),
        }
    }
}

impl<T> Tree<T, Place3> {
    /// An empty tree in three dimensions; [`Tree::default`] makes one in two.
    pub fn new() -> Tree<T, Place3> {
        Tree::default()
    }
}

impl<T, P: Placing> Tree<T, P> {
    /// How many nodes there are.
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    /// Whether there is no node.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the node is there.
    pub fn contains(&self, id: NodeId) -> bool {
        self.item(id).is_some()
    }

    fn item(&self, id: NodeId) -> Option<&Item<T, P>> {
        let slot = self.slots.get(id.slot as usize)?;
        slot.item
            .as_ref()
            .filter(|_| slot.generation == id.generation)
    }

    fn item_mut(&mut self, id: NodeId) -> Result<&mut Item<T, P>, SimError> {
        let slot = self.slots.get_mut(id.slot as usize);
        slot.filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.item.as_mut())
            .ok_or(SimError::UnknownId)
    }

    fn inside(&self, slot: u32) -> Option<&Item<T, P>> {
        self.slots.get(slot as usize)?.item.as_ref()
    }

    fn id(&self, slot: u32) -> NodeId {
        let generation = self.slots.get(slot as usize).map_or(0, |s| s.generation);
        NodeId { slot, generation }
    }

    fn siblings(&mut self, parent: Option<u32>) -> &mut Vec<u32> {
        let above = parent.and_then(|p| self.slots.get_mut(p as usize)?.item.as_mut());
        match above {
            Some(item) => &mut item.children,
            None => &mut self.roots,
        }
    }

    /// The nodes changed, so the order is another one.
    fn rebuilt(&mut self) {
        self.layout = LAYOUT.fetch_add(1, Ordering::Relaxed);
        self.order = OnceLock::new();
    }

    pub(super) fn depth_below(&self, parent: Option<NodeId>) -> Result<usize, SimError> {
        let Some(parent) = parent else { return Ok(0) };
        Ok(self.item(parent).ok_or(SimError::UnknownId)?.depth + 1)
    }

    pub(super) fn check_room(&self, more: usize, deepest: usize) -> Result<(), SimError> {
        let limit = |what, limit: usize| SimError::LimitExceeded {
            what,
            limit: limit as u64,
        };
        // Slots whose numbers are used up stay out of use and count.
        if self.len() + more > MAX_NODES {
            return Err(limit("nodes", MAX_NODES));
        }
        if deepest >= MAX_DEPTH {
            return Err(limit("depth of the tree", MAX_DEPTH));
        }
        Ok(())
    }

    /// Puts a node below a parent, or as a root, behind its siblings.
    pub fn insert(
        &mut self,
        parent: Option<NodeId>,
        mut node: Node<T, P>,
    ) -> Result<NodeId, SimError> {
        let depth = self.depth_below(parent)?;
        self.check_room(1, depth)?;
        node.place = node.place.checked()?;
        let parent = parent.map(|p| p.slot);
        let item = Item {
            node,
            parent,
            children: Vec::new(),
            depth,
        };
        let slot = if let Some(slot) = self.free.pop() {
            if let Some(free) = self.slots.get_mut(slot as usize) {
                free.item = Some(item);
            }
            slot
        } else {
            self.slots.push(Slot {
                generation: 0,
                item: Some(item),
            });
            // At most `MAX_NODES`.
            u32::try_from(self.slots.len() - 1).unwrap_or(u32::MAX)
        };
        self.siblings(parent).push(slot);
        self.rebuilt();
        Ok(self.id(slot))
    }

    /// Takes a node out with all below it and returns them, parents first.
    pub fn remove(&mut self, id: NodeId) -> Result<Removed<T, P>, SimError> {
        let parent = self.item(id).ok_or(SimError::UnknownId)?.parent;
        let slots = self.below(id.slot);
        take_out(self.siblings(parent), id.slot);
        let mut taken = Vec::with_capacity(slots.len());
        for at in slots {
            let id = self.id(at);
            let Some(slot) = self.slots.get_mut(at as usize) else {
                continue;
            };
            if let Some(item) = slot.item.take() {
                taken.push((id, item.node));
            }
            // After four thousand million removals in one slot the number starts again.
            slot.generation = slot.generation.wrapping_add(1);
            self.free.push(at);
        }
        self.rebuilt();
        Ok(taken)
    }

    /// The slots of a node and all below it, parents first.
    fn below(&self, slot: u32) -> Vec<u32> {
        let mut found = Vec::new();
        let mut open = vec![slot];
        while let Some(slot) = open.pop() {
            found.push(slot);
            if let Some(item) = self.inside(slot) {
                open.extend(item.children.iter().rev());
            }
        }
        found
    }

    /// A node.
    pub fn get(&self, id: NodeId) -> Option<&Node<T, P>> {
        self.item(id).map(|item| &item.node)
    }

    /// The data of a node, to change it.
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut T> {
        self.item_mut(id).ok().map(|item| &mut item.node.data)
    }

    /// Where a node is, relative to its parent.
    pub fn place(&self, id: NodeId) -> Option<P> {
        self.get(id).map(|node| node.place)
    }

    /// Puts a node to another place, relative to its parent. All below it moves too.
    pub fn set_place(&mut self, id: NodeId, place: P) -> Result<(), SimError> {
        let item = self.item_mut(id)?;
        item.node.place = place.checked()?;
        Ok(())
    }

    /// Hides or shows a node with all below it.
    pub fn set_hidden(&mut self, id: NodeId, hidden: bool) -> Result<(), SimError> {
        self.item_mut(id)?.node.hidden = hidden;
        Ok(())
    }

    /// Gives a node another name.
    pub fn rename(&mut self, id: NodeId, name: impl Into<String>) -> Result<(), SimError> {
        self.item_mut(id)?.node.name = name.into();
        Ok(())
    }

    /// The parent of a node; nothing for a root.
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.item(id)?.parent.map(|slot| self.id(slot))
    }

    /// The children of a node in their order.
    pub fn children(&self, id: NodeId) -> impl Iterator<Item = NodeId> {
        let children = self.item(id).map_or(&[][..], |item| &item.children);
        children.iter().map(|slot| self.id(*slot))
    }

    /// The nodes without a parent in their order.
    pub fn roots(&self) -> impl Iterator<Item = NodeId> {
        self.roots.iter().map(|slot| self.id(*slot))
    }

    /// All nodes, parents first.
    pub fn walk(&self) -> impl Iterator<Item = (NodeId, &Node<T, P>)> {
        self.visit(self.roots.iter().rev().copied().collect())
    }

    /// A node and all below it, parents first. Nothing if it is not there.
    pub fn branch(&self, id: NodeId) -> impl Iterator<Item = (NodeId, &Node<T, P>)> {
        self.visit(if self.contains(id) {
            vec![id.slot]
        } else {
            Vec::new()
        })
    }

    fn visit(&self, mut open: Vec<u32>) -> impl Iterator<Item = (NodeId, &Node<T, P>)> {
        std::iter::from_fn(move || {
            let slot = open.pop()?;
            let item = self.inside(slot)?;
            open.extend(item.children.iter().rev());
            Some((self.id(slot), &item.node))
        })
    }

    /// The first node on a path of names such as `arm/hand`, from a node or from the roots.
    pub fn find(&self, from: Option<NodeId>, path: &str) -> Option<NodeId> {
        let mut names = path.split('/').filter(|name| !name.is_empty());
        let named = |slots: &[u32], name: &str| {
            let fits = |slot: &&u32| self.inside(**slot).is_some_and(|i| i.node.name == name);
            slots.iter().find(fits).copied()
        };
        let mut at = match from {
            Some(id) => self.item(id).map(|_| id.slot)?,
            None => named(&self.roots, names.next()?)?,
        };
        for name in names {
            at = named(&self.inside(at)?.children, name)?;
        }
        Some(self.id(at))
    }

    /// Gives a node another parent, or none. Its place relative to the parent stays, so it jumps.
    pub fn move_under(&mut self, id: NodeId, parent: Option<NodeId>) -> Result<(), SimError> {
        let (old, depth) = {
            let item = self.item(id).ok_or(SimError::UnknownId)?;
            (item.parent, item.depth)
        };
        let to = self.depth_below(parent)?;
        let mut above = parent.map(|p| p.slot);
        while let Some(slot) = above {
            if slot == id.slot {
                return Err(SimError::Cycle);
            }
            above = self.inside(slot).and_then(|item| item.parent);
        }
        let moved = self.below(id.slot);
        let depths = moved.iter().filter_map(|s| Some(self.inside(*s)?.depth));
        let deepest = depths.max().unwrap_or(depth) - depth + to;
        self.check_room(0, deepest)?;
        for slot in moved {
            if let Some(item) = self
                .slots
                .get_mut(slot as usize)
                .and_then(|s| s.item.as_mut())
            {
                item.depth = item.depth - depth + to;
            }
        }
        take_out(self.siblings(old), id.slot);
        let parent = parent.map(|p| p.slot);
        self.siblings(parent).push(id.slot);
        self.item_mut(id)?.parent = parent;
        self.rebuilt();
        Ok(())
    }

    /// Gives a node another parent, or none, and leaves it where it is in the world: a hand takes a cup.
    /// Below a turned parent of unequal size along its axes the shape can only be kept nearly. A parent
    /// without size is refused.
    pub fn hand_to(&mut self, id: NodeId, parent: Option<NodeId>) -> Result<(), SimError> {
        let world = self.matrix(id).ok_or(SimError::UnknownId)?;
        let place = match parent {
            None => P::nearest(&world),
            Some(parent) => {
                let parent = self.matrix(parent).ok_or(SimError::UnknownId)?;
                P::nearest(&P::join(&back::<P>(&parent)?, &world))
            }
        };
        let place = place.checked()?;
        self.move_under(id, parent)?;
        self.set_place(id, place)
    }

    /// Puts a node to another position among its siblings; a number beyond the last puts it last.
    pub fn set_order(&mut self, id: NodeId, index: usize) -> Result<(), SimError> {
        let parent = self.item(id).ok_or(SimError::UnknownId)?.parent;
        let siblings = self.siblings(parent);
        take_out(siblings, id.slot);
        siblings.insert(index.min(siblings.len()), id.slot);
        self.rebuilt();
        Ok(())
    }

    /// Where a node is in the world.
    pub fn matrix(&self, id: NodeId) -> Option<P::Matrix> {
        let mut item = self.item(id)?;
        let mut matrix = item.node.place.matrix();
        while let Some(above) = item.parent.and_then(|slot| self.inside(slot)) {
            matrix = P::join(&above.node.place.matrix(), &matrix);
            item = above;
        }
        Some(matrix)
    }

    /// Whether neither the node nor one above it is hidden.
    pub fn is_shown(&self, id: NodeId) -> bool {
        let mut item = self.item(id);
        let there = item.is_some();
        while let Some(now) = item {
            if now.node.hidden {
                return false;
            }
            item = now.parent.and_then(|slot| self.inside(slot));
        }
        there
    }

    /// Puts nodes to places in the world, such as those of their bodies in the physics. Their sizes stay.
    /// A node below another that is moved too ends where it was asked to be. If one of the places is
    /// refused, all nodes stay.
    pub fn follow(
        &mut self,
        places: impl IntoIterator<Item = (NodeId, P::Point, P::Turn)>,
    ) -> Result<(), SimError> {
        let mut asked: Vec<Option<P>> = Vec::new();
        let mut deep = false;
        for (id, at, turn) in places {
            deep |= self.item(id).ok_or(SimError::UnknownId)?.parent.is_some();
            let slot = id.slot as usize;
            if asked.len() <= slot {
                asked.resize(slot + 1, None);
            }
            if let Some(place) = asked.get_mut(slot) {
                *place = Some(P::default().at(at).turned(turn).checked()?);
            }
        }
        if deep {
            asked = self.relative(&asked)?;
        }
        for (slot, place) in self.slots.iter_mut().zip(asked) {
            if let (Some(item), Some(place)) = (slot.item.as_mut(), place) {
                item.node.place = place.with_size_of(&item.node.place);
            }
        }
        Ok(())
    }

    /// Turns places in the world into places relative to the parents, with what moves above them.
    fn relative(&self, asked: &[Option<P>]) -> Result<Vec<Option<P>>, SimError> {
        let order = self.order();
        let mut found = vec![None; asked.len()];
        let mut world: Vec<P::Matrix> = Vec::with_capacity(order.ids.len());
        for (id, parent) in order.ids.iter().zip(&order.parents) {
            let slot = id.slot as usize;
            let mut place = self.place(*id).unwrap_or_default();
            let above = world.get(*parent as usize).copied();
            if let Some(Some(wanted)) = asked.get(slot) {
                let own = match &above {
                    Some(above) => {
                        P::nearest(&P::join(&back::<P>(above)?, &wanted.matrix())).checked()?
                    }
                    None => *wanted,
                };
                place = own.with_size_of(&place);
                if let Some(found) = found.get_mut(slot) {
                    *found = Some(own);
                }
            }
            let own = place.matrix();
            world.push(above.map_or(own, |above| P::join(&above, &own)));
        }
        Ok(found)
    }

    fn order(&self) -> Arc<Order> {
        let order = self.order.get_or_init(|| {
            let mut ids = Vec::with_capacity(self.len());
            let mut parents = Vec::with_capacity(self.len());
            let mut positions = vec![NO_PARENT; self.slots.len()];
            for (id, _) in self.walk() {
                // At most `MAX_NODES`.
                let position = u32::try_from(ids.len()).unwrap_or(NO_PARENT);
                let parent = self.parent(id).and_then(|p| positions.get(p.slot as usize));
                parents.push(parent.copied().unwrap_or(NO_PARENT));
                if let Some(own) = positions.get_mut(id.slot as usize) {
                    *own = position;
                }
                ids.push(id);
            }
            Arc::new(Order {
                layout: self.layout,
                ids,
                parents,
                positions,
            })
        });
        Arc::clone(order)
    }

    /// Where all nodes are now, for views. It stays as it is when the tree changes.
    pub fn frame(&self) -> TreeFrame<P> {
        let order = self.order();
        let mut matrices: Vec<P::Matrix> = Vec::with_capacity(order.ids.len());
        let mut shown = Vec::with_capacity(order.ids.len());
        for (id, parent) in order.ids.iter().zip(&order.parents) {
            let Some(node) = self.get(*id) else { continue };
            let parent = *parent as usize;
            let own = node.place.matrix();
            let mut matrix = match matrices.get(parent) {
                Some(above) => P::join(above, &own),
                None => own,
            };
            let mut visible = !node.hidden && shown.get(parent).copied().unwrap_or(true);
            if !P::is_finite(&matrix) {
                matrix = P::NOTHING;
                visible = false;
            }
            matrices.push(matrix);
            shown.push(visible);
        }
        TreeFrame::new(order, matrices, shown)
    }

    /// Adds all nodes with their places to the digest of a model; `data` adds what the host keeps.
    pub fn digest(&self, digest: &mut Digest, mut data: impl FnMut(&T, &mut Digest)) {
        digest.u64(self.len() as u64);
        for (id, node) in self.walk() {
            digest.u64(u64::from(id.slot) << 32 | u64::from(id.generation));
            let parent = self.parent(id).map_or(u64::MAX, |p| u64::from(p.slot));
            digest.u64(parent);
            node.place.digest(digest);
            digest.u64(u64::from(node.hidden));
            data(&node.data, digest);
        }
    }
}

/// The way back from a parent, which needs a size along each axis.
fn back<P: Placing>(matrix: &P::Matrix) -> Result<P::Matrix, SimError> {
    P::inverse(matrix).ok_or(SimError::InvalidNumber {
        what: "size of the parent",
    })
}

fn take_out(siblings: &mut Vec<u32>, slot: u32) {
    if let Some(at) = siblings.iter().position(|s| *s == slot) {
        siblings.remove(at);
    }
}
