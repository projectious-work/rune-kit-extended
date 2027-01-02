//! Items that are moved between two lists (`advanced-inputs`, ADV-030 to ADV-033).

use std::collections::BTreeSet;

use crate::model::base::{Id, ModelError};

/// One item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferItem {
    /// Its identity.
    pub id: Id,
    /// What it shows and what a search matches.
    pub label: String,
    /// It cannot be marked or moved.
    pub disabled: bool,
}

impl TransferItem {
    /// An item that can be moved.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> TransferItem {
        TransferItem {
            id: Id::new(id),
            label: label.into(),
            disabled: false,
        }
    }
}

/// One of the two lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The items that are not chosen, in the order of the host.
    Source,
    /// The chosen items, in the order in which they were moved.
    Chosen,
}

impl Side {
    fn at(self) -> usize {
        usize::from(self == Side::Chosen)
    }
}

/// Where the current item of a list goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    /// By this many places.
    By(isize),
    /// To the first item.
    First,
    /// To the last item.
    Last,
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransferEvent {
    /// Searched a list for this text.
    Searched(Side, String),
    /// Moved the current item of a list.
    Cursor(Side, Cursor),
    /// Marked or unmarked an item, which becomes the current one.
    Toggled(Side, Id),
    /// Marked all items that a list shows.
    MarkedAll(Side),
    /// Moved the marked items that this list shows to the other one.
    MoveMarked(Side),
    /// Moved all items that this list shows to the other one.
    MoveAll(Side),
    /// Moved this one item of this list to the other one.
    Move(Side, Id),
}

#[derive(Clone, Debug, Default)]
struct List {
    query: String,
    marked: BTreeSet<Id>,
    /// The places in `items` that the list shows.
    rows: Vec<usize>,
    cursor: usize,
    marked_shown: usize,
    movable_shown: usize,
}

/// The two lists. The rows that each shows are kept and made again only when the data, a search or
/// the choice changes.
#[derive(Clone, Debug)]
pub struct TransferState {
    items: Vec<TransferItem>,
    chosen: Vec<usize>,
    lists: [List; 2],
}

impl TransferState {
    /// The lists with nothing chosen.
    pub fn new(items: Vec<TransferItem>) -> Result<TransferState, ModelError> {
        unique(&items)?;
        let mut state = TransferState {
            items,
            chosen: Vec::new(),
            lists: [List::default(), List::default()],
        };
        state.refresh();
        Ok(state)
    }

    /// The same with these items chosen, in this order. Unknown and repeated identities are
    /// refused.
    pub fn with_chosen(mut self, ids: &[Id]) -> Result<TransferState, ModelError> {
        let mut seen = BTreeSet::new();
        let mut chosen = Vec::with_capacity(ids.len());
        for id in ids {
            if !seen.insert(id) {
                return Err(ModelError::DuplicateId { id: id.clone() });
            }
            let at = self.items.iter().position(|item| item.id == *id);
            chosen.push(at.ok_or_else(|| ModelError::UnknownId { id: id.clone() })?);
        }
        self.chosen = chosen;
        self.refresh();
        Ok(self)
    }

    /// The identities of the chosen items, in their order.
    pub fn chosen(&self) -> Vec<Id> {
        self.chosen
            .iter()
            .map(|&at| self.items[at].id.clone())
            .collect()
    }

    /// The searched text of a list.
    pub fn query(&self, side: Side) -> &str {
        &self.lists[side.at()].query
    }

    /// How many items a list shows.
    pub fn len(&self, side: Side) -> usize {
        self.lists[side.at()].rows.len()
    }

    /// Whether a list shows nothing.
    pub fn is_empty(&self, side: Side) -> bool {
        self.len(side) == 0
    }

    /// The item at a place of a list.
    pub fn item(&self, side: Side, row: usize) -> Option<&TransferItem> {
        let at = *self.lists[side.at()].rows.get(row)?;
        self.items.get(at)
    }

    /// The place of the current item of a list.
    pub fn cursor(&self, side: Side) -> usize {
        self.lists[side.at()].cursor
    }

    /// Whether an item of a list is marked.
    pub fn is_marked(&self, side: Side, id: &Id) -> bool {
        self.lists[side.at()].marked.contains(id)
    }

    /// How many of the shown items are marked.
    pub fn marked_shown(&self, side: Side) -> usize {
        self.lists[side.at()].marked_shown
    }

    /// How many of the shown items can be moved.
    pub fn movable_shown(&self, side: Side) -> usize {
        self.lists[side.at()].movable_shown
    }

    /// Applies what the user did. `true` if the choice changed.
    pub fn apply(&mut self, event: &TransferEvent) -> bool {
        match event {
            TransferEvent::Searched(side, query) => {
                self.lists[side.at()].query.clone_from(query);
                self.lists[side.at()].cursor = 0;
                self.refresh();
                false
            }
            TransferEvent::Cursor(side, to) => {
                let list = &mut self.lists[side.at()];
                let last = list.rows.len().saturating_sub(1);
                list.cursor = match to {
                    Cursor::By(by) => list.cursor.saturating_add_signed(*by).min(last),
                    Cursor::First => 0,
                    Cursor::Last => last,
                };
                false
            }
            TransferEvent::Toggled(side, id) => {
                self.toggle(*side, id);
                false
            }
            TransferEvent::MarkedAll(side) => {
                let ids: Vec<Id> = self.shown(*side).map(|item| item.id.clone()).collect();
                self.lists[side.at()].marked.extend(ids);
                self.count(*side);
                false
            }
            TransferEvent::MoveMarked(side) => {
                let marked = &self.lists[side.at()].marked;
                let ids = self.shown(*side).filter(|i| marked.contains(&i.id));
                let ids = ids.map(|i| i.id.clone()).collect();
                self.move_over(*side, &ids)
            }
            TransferEvent::MoveAll(side) => {
                let ids = self.shown(*side).map(|i| i.id.clone()).collect();
                self.move_over(*side, &ids)
            }
            TransferEvent::Move(side, id) => {
                let shown = self.shown(*side).any(|i| i.id == *id);
                shown && self.move_over(*side, &BTreeSet::from([id.clone()]))
            }
        }
    }

    /// The shown items that can be moved.
    fn shown(&self, side: Side) -> impl Iterator<Item = &TransferItem> {
        let rows = self.lists[side.at()].rows.iter();
        rows.map(|&at| &self.items[at])
            .filter(|item| !item.disabled)
    }

    fn toggle(&mut self, side: Side, id: &Id) {
        let found = |&at: &usize| self.items[at].id == *id;
        let Some(row) = self.lists[side.at()].rows.iter().position(found) else {
            return;
        };
        let disabled = self.item(side, row).is_some_and(|i| i.disabled);
        let list = &mut self.lists[side.at()];
        list.cursor = row;
        if !disabled && !list.marked.remove(id) {
            list.marked.insert(id.clone());
        }
        self.count(side);
    }

    /// Moves the items of `ids` from a list to the other. They keep their order in the list.
    fn move_over(&mut self, from: Side, ids: &BTreeSet<Id>) -> bool {
        let moved: Vec<usize> = self.lists[from.at()]
            .rows
            .iter()
            .copied()
            .filter(|&at| ids.contains(&self.items[at].id) && !self.items[at].disabled)
            .collect();
        if moved.is_empty() {
            return false;
        }
        match from {
            Side::Source => self.chosen.extend(moved),
            Side::Chosen => {
                let moved: BTreeSet<usize> = moved.into_iter().collect();
                self.chosen.retain(|at| !moved.contains(at));
            }
        }
        for list in &mut self.lists {
            list.marked.retain(|id| !ids.contains(id));
        }
        self.refresh();
        true
    }

    fn refresh(&mut self) {
        let chosen: BTreeSet<usize> = self.chosen.iter().copied().collect();
        for side in [Side::Source, Side::Chosen] {
            let query = self.lists[side.at()].query.trim().to_lowercase();
            let matches = |at: &usize| {
                query.is_empty() || self.items[*at].label.to_lowercase().contains(&query)
            };
            let rows: Vec<usize> = match side {
                Side::Source => (0..self.items.len())
                    .filter(|at| !chosen.contains(at) && matches(at))
                    .collect(),
                Side::Chosen => self.chosen.iter().copied().filter(matches).collect(),
            };
            let list = &mut self.lists[side.at()];
            list.cursor = list.cursor.min(rows.len().saturating_sub(1));
            list.rows = rows;
            self.count(side);
        }
    }

    fn count(&mut self, side: Side) {
        let marked = &self.lists[side.at()].marked;
        let marked_shown = self.shown(side).filter(|i| marked.contains(&i.id)).count();
        let movable_shown = self.shown(side).count();
        let list = &mut self.lists[side.at()];
        list.marked_shown = marked_shown;
        list.movable_shown = movable_shown;
    }
}

fn unique(items: &[TransferItem]) -> Result<(), ModelError> {
    let mut seen = BTreeSet::new();
    match items.iter().find(|item| !seen.insert(&item.id)) {
        Some(item) => Err(ModelError::DuplicateId {
            id: item.id.clone(),
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> TransferState {
        let mut items: Vec<_> = ["anna", "bo", "cy", "dee"]
            .map(|n| TransferItem::new(n, n))
            .into();
        items[3].disabled = true;
        TransferState::new(items).unwrap_or_else(|e| panic!("{e}"))
    }

    fn names(state: &TransferState, side: Side) -> Vec<String> {
        let rows = 0..state.len(side);
        rows.filter_map(|r| state.item(side, r))
            .map(|i| i.label.clone())
            .collect()
    }

    fn id(name: &str) -> Id {
        Id::new(name)
    }

    #[test]
    fn adv030_moved_items_keep_their_order() {
        let mut s = state();
        s.apply(&TransferEvent::Toggled(Side::Source, id("cy")));
        s.apply(&TransferEvent::Toggled(Side::Source, id("anna")));
        assert!(s.apply(&TransferEvent::MoveMarked(Side::Source)));
        assert!(s.apply(&TransferEvent::Move(Side::Source, id("bo"))));
        assert_eq!(names(&s, Side::Chosen), ["anna", "cy", "bo"]);
        assert!(s.apply(&TransferEvent::Move(Side::Chosen, id("cy"))));
        assert_eq!(names(&s, Side::Source), ["cy", "dee"]);
        assert_eq!(s.chosen(), [id("anna"), id("bo")]);
    }

    #[test]
    fn adv032_only_what_the_search_shows_moves_and_disabled_stays() {
        let mut s = state();
        s.apply(&TransferEvent::Toggled(Side::Source, id("anna")));
        s.apply(&TransferEvent::Toggled(Side::Source, id("dee")));
        assert!(!s.is_marked(Side::Source, &id("dee")));
        s.apply(&TransferEvent::Searched(Side::Source, "B".into()));
        assert_eq!(names(&s, Side::Source), ["bo"]);
        assert!(!s.apply(&TransferEvent::MoveMarked(Side::Source)));
        assert!(s.apply(&TransferEvent::MoveAll(Side::Source)));
        s.apply(&TransferEvent::Searched(Side::Source, String::new()));
        assert_eq!(names(&s, Side::Source), ["anna", "cy", "dee"]);
        assert!(
            s.is_marked(Side::Source, &id("anna")),
            "a hidden mark stays"
        );
        s.apply(&TransferEvent::MarkedAll(Side::Source));
        assert_eq!(s.marked_shown(Side::Source), 2);
    }

    #[test]
    fn adv030_identities_are_unique_and_known() {
        let items = vec![TransferItem::new("a", "A"), TransferItem::new("a", "B")];
        assert!(TransferState::new(items).is_err());
        assert!(state().with_chosen(&[id("zed")]).is_err());
        assert!(state().with_chosen(&[id("bo"), id("bo")]).is_err());
    }
}
