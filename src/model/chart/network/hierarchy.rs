//! A checked hierarchy with the sums of its parts (`HRC-001` to `HRC-005`). Nothing here
//! recurses, so that no input can exhaust the stack.

use std::collections::HashMap;

use super::{HIERARCHY_DEPTH, HIERARCHY_ITEMS, differs};
use crate::model::base::{Id, ModelError};

/// One item as the host gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct HierarchyItem {
    /// Its identity.
    pub id: Id,
    /// The identity of its parent; `None` for an item at the top.
    pub parent: Option<Id>,
    /// Its name.
    pub title: String,
    /// Its own value. A group needs none.
    pub value: Option<f64>,
}

impl HierarchyItem {
    /// An item at the top without a value.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> HierarchyItem {
        HierarchyItem {
            id: Id::new(id),
            parent: None,
            title: title.into(),
            value: None,
        }
    }

    /// The item below `parent`.
    pub fn parent(mut self, parent: impl Into<String>) -> HierarchyItem {
        self.parent = Some(Id::new(parent));
        self
    }

    /// The item with this value of its own.
    pub fn value(mut self, value: f64) -> HierarchyItem {
        self.value = Some(value);
        self
    }
}

/// What a given value is (`HRC-002`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Amount {
    /// A finite number of zero or more.
    Value(f64),
    /// No value.
    Missing,
    /// A finite number below zero.
    Negative(f64),
    /// Not a finite number.
    NotFinite,
}

impl Amount {
    /// The kind of `value`.
    pub fn of(value: Option<f64>) -> Amount {
        match value {
            None => Amount::Missing,
            Some(v) if !v.is_finite() => Amount::NotFinite,
            Some(v) if v < 0.0 => Amount::Negative(v),
            // Minus zero is written as zero.
            Some(v) => Amount::Value(v + 0.0),
        }
    }

    /// What the value takes of a picture: itself above zero, otherwise nothing.
    pub fn size(self) -> f64 {
        match self {
            Amount::Value(v) => v,
            _ => 0.0,
        }
    }
}

/// One item with its place and sums.
#[derive(Clone, Debug, PartialEq)]
pub struct HierarchyNode {
    /// The item as given.
    pub item: HierarchyItem,
    /// Where its parent is among the nodes.
    pub parent: Option<usize>,
    /// Its children, largest first, equal ones as given.
    pub children: Vec<usize>,
    /// The number of its ancestors.
    pub depth: usize,
    /// What it takes in a picture: the sum of its children, or its own value where that is
    /// larger (`HRC-003`).
    pub total: f64,
    /// The sum of the sizes of its children.
    pub parts: f64,
    /// Its own value minus `parts`, for a parent with a value that differs from that sum
    /// (`HRC-004`).
    pub difference: Option<f64>,
}

impl HierarchyNode {
    /// What its own value is.
    pub fn amount(&self) -> Amount {
        Amount::of(self.item.value)
    }

    /// The size of its own value that no child explains: drawn as "Not assigned".
    pub fn rest(&self) -> f64 {
        self.difference.map_or(0.0, |d| d.max(0.0))
    }

    /// Whether it has children that a picture shows.
    pub fn is_group(&self) -> bool {
        self.parts > 0.0
    }
}

/// What one part of a picture stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The item at this place among the nodes.
    Node(usize),
    /// What the own value of this item has beyond its children.
    Rest(usize),
    /// Parts of `parent` that are too small to be drawn alone.
    Other {
        /// The group whose parts they are.
        parent: Option<usize>,
        /// How many parts.
        count: usize,
    },
}

/// A checked hierarchy.
#[derive(Clone, Debug)]
pub struct Hierarchy {
    nodes: Vec<HierarchyNode>,
    roots: Vec<usize>,
    index: HashMap<Id, usize>,
    total: f64,
}

impl Hierarchy {
    /// The hierarchy of `items`, in any order.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::UnknownId`] for a parent that no item is,
    /// [`ModelError::ParentCycle`], [`ModelError::Overflow`] for sums that no number holds, and
    /// [`ModelError::LimitExceeded`].
    pub fn new(items: Vec<HierarchyItem>) -> Result<Hierarchy, ModelError> {
        if items.len() > HIERARCHY_ITEMS {
            return Err(ModelError::LimitExceeded {
                limit: "hierarchy.items",
            });
        }
        let mut index = HashMap::with_capacity(items.len());
        for (at, item) in items.iter().enumerate() {
            if index.insert(item.id.clone(), at).is_some() {
                let id = item.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut nodes = Vec::with_capacity(items.len());
        for item in items {
            let parent = match &item.parent {
                Some(id) => Some(
                    *index
                        .get(id)
                        .ok_or_else(|| ModelError::UnknownId { id: id.clone() })?,
                ),
                None => None,
            };
            nodes.push(HierarchyNode {
                item,
                parent,
                children: Vec::new(),
                depth: 0,
                total: 0.0,
                parts: 0.0,
                difference: None,
            });
        }
        let mut roots = Vec::new();
        for at in 0..nodes.len() {
            match nodes[at].parent {
                Some(parent) => nodes[parent].children.push(at),
                None => roots.push(at),
            }
        }
        let order = downwards(&mut nodes, &roots)?;
        let total = sum_up(&mut nodes, &order, &mut roots)?;
        Ok(Hierarchy {
            nodes,
            roots,
            index,
            total,
        })
    }

    /// All nodes, in the order of the items.
    pub fn nodes(&self) -> &[HierarchyNode] {
        &self.nodes
    }

    /// Where the item with this identity is among the nodes.
    pub fn find(&self, id: &Id) -> Option<usize> {
        self.index.get(id).copied()
    }

    /// The children of `focus`, or the items at the top; largest first.
    pub fn children(&self, focus: Option<usize>) -> &[usize] {
        match focus {
            Some(at) => self.nodes.get(at).map_or(&[], |n| &n.children),
            None => &self.roots,
        }
    }

    /// The size of `focus`, or of all data.
    pub fn total(&self, focus: Option<usize>) -> f64 {
        match focus {
            Some(at) => self.nodes.get(at).map_or(0.0, |n| n.total),
            None => self.total,
        }
    }

    /// The size of a part.
    pub fn size_of(&self, part: Part) -> f64 {
        match part {
            Part::Node(at) => self.total(Some(at)),
            Part::Rest(at) => self.nodes.get(at).map_or(0.0, HierarchyNode::rest),
            Part::Other { .. } => 0.0,
        }
    }

    /// The parts of `focus` that have a size, largest first: its children and what its own
    /// value has beyond them (`HRC-010`).
    pub fn parts(&self, focus: Option<usize>) -> Vec<(Part, f64)> {
        let children = self.children(focus).iter().map(|&c| Part::Node(c));
        let rest = focus.map(Part::Rest);
        let mut parts: Vec<_> = children
            .chain(rest)
            .map(|p| (p, self.size_of(p)))
            .filter(|&(_, size)| size > 0.0)
            .collect();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        parts
    }

    /// The nodes from the top down to `at`.
    pub fn path(&self, at: Option<usize>) -> Vec<usize> {
        let mut path = Vec::new();
        let mut next = at.filter(|&a| a < self.nodes.len());
        while let Some(a) = next {
            path.push(a);
            next = self.nodes[a].parent;
        }
        path.reverse();
        path
    }

    /// The items below `focus`, each before its children.
    pub fn below(&self, focus: Option<usize>) -> Vec<usize> {
        let mut stack: Vec<usize> = self.children(focus).iter().rev().copied().collect();
        let mut out = Vec::new();
        while let Some(at) = stack.pop() {
            out.push(at);
            stack.extend(self.nodes[at].children.iter().rev());
        }
        out
    }
}

/// All nodes, each after its parent, with their depths set. A node that no root leads to is on
/// or below a cycle.
fn downwards(nodes: &mut [HierarchyNode], roots: &[usize]) -> Result<Vec<usize>, ModelError> {
    let mut order = roots.to_vec();
    let mut next = 0;
    while let Some(&at) = order.get(next) {
        next += 1;
        let depth = nodes[at].depth + 1;
        for c in 0..nodes[at].children.len() {
            let child = nodes[at].children[c];
            if depth >= HIERARCHY_DEPTH {
                return Err(ModelError::LimitExceeded {
                    limit: "hierarchy.depth",
                });
            }
            nodes[child].depth = depth;
            order.push(child);
        }
    }
    if order.len() == nodes.len() {
        return Ok(order);
    }
    let mut reached = vec![false; nodes.len()];
    for &at in &order {
        reached[at] = true;
    }
    Err(ModelError::ParentCycle {
        ids: cycle(nodes, &reached),
    })
}

/// The identities of one cycle among the nodes that no root leads to.
fn cycle(nodes: &[HierarchyNode], reached: &[bool]) -> Vec<Id> {
    let Some(start) = reached.iter().position(|&r| !r) else {
        return Vec::new();
    };
    // Every ancestor of such a node is one too, so the walk up comes back to a node it saw.
    let mut seen = vec![false; nodes.len()];
    let mut at = start;
    while !seen[at] {
        seen[at] = true;
        at = nodes[at].parent.unwrap_or(at);
    }
    let mut ids = vec![nodes[at].item.id.clone()];
    let mut next = nodes[at].parent.unwrap_or(at);
    while next != at {
        ids.push(nodes[next].item.id.clone());
        next = nodes[next].parent.unwrap_or(at);
    }
    ids
}

/// Sets sums and differences from the leaves up, orders all children and gives the sum of the
/// roots.
fn sum_up(
    nodes: &mut [HierarchyNode],
    order: &[usize],
    roots: &mut [usize],
) -> Result<f64, ModelError> {
    for &at in order.iter().rev() {
        let mut children = std::mem::take(&mut nodes[at].children);
        children.sort_by(|&a, &b| nodes[b].total.total_cmp(&nodes[a].total));
        let parts: f64 = children.iter().map(|&c| nodes[c].total).sum();
        let node = &mut nodes[at];
        let own = node.amount();
        node.parts = parts;
        node.total = parts.max(own.size());
        if !node.total.is_finite() {
            return Err(ModelError::Overflow);
        }
        if let Amount::Value(v) | Amount::Negative(v) = own
            && !children.is_empty()
            && differs(v, parts)
        {
            node.difference = Some(v - parts);
        }
        node.children = children;
    }
    roots.sort_by(|&a, &b| nodes[b].total.total_cmp(&nodes[a].total));
    let total: f64 = roots.iter().map(|&r| nodes[r].total).sum();
    if total.is_finite() {
        Ok(total)
    } else {
        Err(ModelError::Overflow)
    }
}
