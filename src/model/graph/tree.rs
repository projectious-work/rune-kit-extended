//! A hierarchy such as an organization chart: its checks, what is folded and where its cards stand
//! (`tree-diagram`).

use std::collections::{BTreeMap, BTreeSet};

use super::arrange::Direction;
use crate::model::base::{Id, ModelError};

/// The most entries that a tree has.
pub const MOST_TREE_ITEMS: usize = 10_000;

/// One entry of a [`Tree`]: an identity, a name and the entry above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeItem {
    pub(super) id: Id,
    pub(super) parent: Option<Id>,
    pub(super) name: String,
    pub(super) detail: Option<String>,
}

impl TreeItem {
    /// An entry without one above it.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> TreeItem {
        TreeItem {
            id: Id::new(id),
            parent: None,
            name: name.into(),
            detail: None,
        }
    }

    /// The entry above it.
    #[must_use]
    pub fn below(mut self, parent: impl Into<String>) -> TreeItem {
        self.parent = Some(Id::new(parent));
        self
    }

    /// A second line, such as a role.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> TreeItem {
        self.detail = Some(detail.into());
        self
    }

    /// Its identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The entry above it.
    pub fn parent(&self) -> Option<&Id> {
        self.parent.as_ref()
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its second line.
    pub fn second_line(&self) -> Option<&str> {
        self.detail.as_deref()
    }
}

/// Entries that form one or more hierarchies, in the host's order among those of one parent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    items: Vec<TreeItem>,
    by_id: BTreeMap<Id, usize>,
    parents: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    roots: Vec<usize>,
    /// All entries, each before those below it, and those in order.
    walk: Vec<usize>,
    levels: Vec<usize>,
    /// How many entries stand below each, at any depth.
    below: Vec<usize>,
}

impl Tree {
    /// Checks the entries and orders them.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] above [`MOST_TREE_ITEMS`], [`ModelError::DuplicateId`] for an
    /// identity that two entries have, [`ModelError::UnknownId`] for an entry above that is not
    /// there, and [`ModelError::ParentCycle`] for entries that stand below themselves.
    pub fn new(items: Vec<TreeItem>) -> Result<Tree, ModelError> {
        if items.len() > MOST_TREE_ITEMS {
            return Err(ModelError::LimitExceeded {
                limit: "tree_items",
            });
        }
        let mut by_id = BTreeMap::new();
        for (at, item) in items.iter().enumerate() {
            if by_id.insert(item.id.clone(), at).is_some() {
                let id = item.id.clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let mut children = vec![Vec::new(); items.len()];
        let mut parents = Vec::with_capacity(items.len());
        let mut roots = Vec::new();
        for (at, item) in items.iter().enumerate() {
            let parent = match &item.parent {
                None => None,
                Some(id) => {
                    let parent = by_id.get(id).copied();
                    Some(parent.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?)
                }
            };
            match parent {
                Some(parent) => children[parent].push(at),
                None => roots.push(at),
            }
            parents.push(parent);
        }
        let (mut walk, mut levels) = (Vec::with_capacity(items.len()), vec![0; items.len()]);
        let mut open: Vec<usize> = roots.iter().rev().copied().collect();
        while let Some(at) = open.pop() {
            walk.push(at);
            levels[at] = parents[at].map_or(0, |p: usize| levels[p] + 1);
            open.extend(children[at].iter().rev());
        }
        if walk.len() < items.len() {
            // What no root leads to stands below itself, or below something that does.
            let reached: BTreeSet<usize> = walk.into_iter().collect();
            let rest = (0..items.len()).filter(|at| !reached.contains(at));
            let ids = rest.map(|at| items[at].id.clone()).collect();
            return Err(ModelError::ParentCycle { ids });
        }
        let mut below = vec![0; items.len()];
        for &at in walk.iter().rev() {
            if let Some(parent) = parents[at] {
                below[parent] += below[at] + 1;
            }
        }
        Ok(Tree {
            items,
            by_id,
            parents,
            children,
            roots,
            walk,
            levels,
            below,
        })
    }

    /// The entries, in the host's order.
    pub fn items(&self) -> &[TreeItem] {
        &self.items
    }

    /// Gives an entry another name and second line, and what it had.
    pub(super) fn rename(
        &mut self,
        at: usize,
        name: String,
        detail: Option<String>,
    ) -> (String, Option<String>) {
        let item = &mut self.items[at];
        let name = std::mem::replace(&mut item.name, name);
        (name, std::mem::replace(&mut item.detail, detail))
    }

    /// The position of an entry.
    pub fn position(&self, id: &Id) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// The position of the entry above the one at this position.
    pub fn parent(&self, at: usize) -> Option<usize> {
        self.parents.get(at).copied().flatten()
    }

    /// The positions of the entries directly below the one at this position.
    pub fn children(&self, at: usize) -> &[usize] {
        self.children.get(at).map_or(&[], Vec::as_slice)
    }

    /// The positions of the entries without one above them.
    pub fn roots(&self) -> &[usize] {
        &self.roots
    }

    /// The depth of the entry at this position; 0 for one without an entry above it.
    pub fn level(&self, at: usize) -> usize {
        self.levels.get(at).copied().unwrap_or_default()
    }

    /// How many entries stand below the one at this position, at any depth.
    pub fn below(&self, at: usize) -> usize {
        self.below.get(at).copied().unwrap_or_default()
    }

    /// Arranges the cards of the entries that show: each one in the middle above or beside those
    /// below it, and no two over each other. `folded` says at which positions those below are hidden.
    ///
    /// Every card has the size `card`. `gap` is the room between two cards beside and below each other.
    pub fn arranged(
        &self,
        folded: impl Fn(usize) -> bool,
        direction: Direction,
        card: [f32; 2],
        gap: [f32; 2],
    ) -> TreePlaces {
        let mut shown = vec![false; self.items.len()];
        for &at in &self.walk {
            shown[at] = self.parents[at].is_none_or(|p| shown[p] && !folded(p));
        }
        let order: Vec<usize> = self.walk.iter().copied().filter(|&at| shown[at]).collect();
        let offsets = self.offsets(&order, &shown);
        let along = direction.along();
        let step = [card[0] + gap[0], card[1] + gap[1]];
        let mut middles = vec![0.0_f64; self.items.len()];
        for &at in &order {
            middles[at] = offsets[at] + self.parents[at].map_or(0.0, |p| middles[p]);
        }
        let least = order.iter().map(|&at| middles[at]).fold(0.0, f64::min);
        let mut size = [0.0_f32; 2];
        let cards = order
            .iter()
            .map(|&at| {
                let mut place = [0.0; 2];
                place[along] = self.levels[at] as f32 * step[along];
                place[1 - along] = (middles[at] - least) as f32 * step[1 - along];
                for i in 0..2 {
                    size[i] = size[i].max(place[i] + card[i]);
                }
                (at, place)
            })
            .collect();
        TreePlaces { cards, size }
    }

    /// Where each entry stands across the levels, from the one above it, in steps of one card. The
    /// contour of each branch is kept as a list from its own level down, so that joining two
    /// branches costs no more than the depth of the flatter one.
    fn offsets(&self, order: &[usize], shown: &[bool]) -> Vec<f64> {
        let mut offsets = vec![0.0; self.items.len()];
        let mut contours: Vec<Option<Contour>> = Vec::new();
        contours.resize_with(self.items.len(), || None);
        for &at in order.iter().rev() {
            let below = self.children[at].iter().copied().filter(|&c| shown[c]);
            let (whole, places) = beside(below.filter_map(|c| Some((c, contours[c].take()?))));
            let middle = match (places.first(), places.last()) {
                (Some((_, first)), Some((_, last))) => f64::midpoint(*first, *last),
                _ => 0.0,
            };
            for (child, place) in places {
                offsets[child] = place - middle;
            }
            contours[at] = Some(whole.under(middle));
        }
        let roots = self.roots.iter().copied();
        let (_, places) = beside(roots.filter_map(|r| Some((r, contours[r].take()?))));
        for (root, place) in places {
            offsets[root] = place;
        }
        offsets
    }
}

/// Where the cards of a [`Tree`] stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreePlaces {
    cards: Vec<(usize, [f32; 2])>,
    size: [f32; 2],
}

impl TreePlaces {
    /// The position of each entry that shows and the top left corner of its card, each one before those
    /// below it.
    pub fn cards(&self) -> &[(usize, [f32; 2])] {
        &self.cards
    }

    /// The width and height of all cards together.
    pub fn size(&self) -> [f32; 2] {
        self.size
    }
}

/// The least and greatest middle of a branch in each level, the deepest first. All are meant with
/// `shift` added, so that a branch moves without touching its levels.
#[derive(Clone, Debug, Default)]
struct Contour {
    levels: Vec<[f64; 2]>,
    shift: f64,
}

impl Contour {
    fn level(&self, depth: usize) -> Option<[f64; 2]> {
        let at = self.levels.len().checked_sub(depth + 1)?;
        Some(self.levels[at].map(|v| v + self.shift))
    }

    /// This contour below an entry that stands at `middle`, from which it is then measured.
    fn under(mut self, middle: f64) -> Contour {
        self.shift -= middle;
        self.levels.push([-self.shift, -self.shift]);
        self
    }
}

/// Puts branches beside each other, as close as one card allows, and gives their common contour and the
/// place of each.
fn beside(branches: impl Iterator<Item = (usize, Contour)>) -> (Contour, Vec<(usize, f64)>) {
    let mut whole = Contour::default();
    let mut places = Vec::new();
    for (at, mut next) in branches {
        let common = whole.levels.len().min(next.levels.len());
        let mut push = f64::NEG_INFINITY;
        for depth in 0..common {
            if let (Some([_, right]), Some([left, _])) = (whole.level(depth), next.level(depth)) {
                push = push.max(right + 1.0 - left);
            }
        }
        let push = if places.is_empty() { 0.0 } else { push };
        next.shift += push;
        places.push((at, push));
        // The deeper one takes the levels of the other.
        let next_deeper = next.levels.len() > whole.levels.len();
        let (mut deep, flat) = if next_deeper {
            (next, whole)
        } else {
            (whole, next)
        };
        for depth in 0..common {
            if let Some([a, b]) = flat.level(depth) {
                let at = deep.levels.len() - depth - 1;
                let [x, y] = &mut deep.levels[at];
                *x = x.min(a - deep.shift);
                *y = y.max(b - deep.shift);
            }
        }
        whole = deep;
    }
    (whole, places)
}
