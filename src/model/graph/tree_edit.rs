//! What a user changes in a hierarchy (`graph-editing`).

use super::history::{Editable, check_name, free_id, insert, take, unknown};
use super::tree::{Tree, TreeItem};
use crate::model::base::{Id, ModelError};

/// One step of a user in a [`Tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeChange {
    /// New entries, each with its position among all entries; one beyond the end stands last.
    Add(Vec<(usize, TreeItem)>),
    /// Entries that go, with everything below them.
    Remove(Vec<Id>),
    /// Another place of an entry, with everything below it.
    Place {
        /// The entry.
        id: Id,
        /// The entry above it; none at the top.
        parent: Option<Id>,
        /// The entry that it stands before, among all entries; at the end without one.
        before: Option<Id>,
    },
    /// Another name and second line.
    Rename {
        /// The entry.
        id: Id,
        /// The name.
        name: String,
        /// The second line.
        detail: Option<String>,
    },
}

impl Tree {
    /// The change that adds an entry below another one, or at the top, after those that are there.
    pub fn added(
        &self,
        name: impl Into<String>,
        detail: Option<String>,
        parent: Option<&Id>,
    ) -> TreeChange {
        let id = free_id("entry", |id| self.position(id).is_some());
        let item = TreeItem {
            id,
            parent: parent.cloned(),
            name: name.into(),
            detail,
        };
        TreeChange::Add(vec![(self.items().len(), item)])
    }
}

impl Editable for Tree {
    type Change = TreeChange;

    /// # Errors
    ///
    /// Those of [`Tree::new`], [`ModelError::UnknownId`] for an entry that is not there,
    /// [`ModelError::LimitExceeded`] for a name above [`MOST_GRAPH_NAME`], and
    /// [`ModelError::InvalidDomain`] for a change of nothing.
    ///
    /// [`MOST_GRAPH_NAME`]: super::MOST_GRAPH_NAME
    fn apply(&mut self, change: &TreeChange) -> Result<TreeChange, ModelError> {
        self.make(change, false)
    }

    fn take_back(&mut self, change: &TreeChange) -> Result<TreeChange, ModelError> {
        self.make(change, true)
    }
}

impl Tree {
    fn make(&mut self, change: &TreeChange, takes_back: bool) -> Result<TreeChange, ModelError> {
        let find = |id: &Id| self.position(id).ok_or_else(|| unknown(id));
        match change {
            TreeChange::Add(new) => {
                if new.is_empty() {
                    return Err(ModelError::InvalidDomain);
                }
                for (_, item) in new {
                    check_name(&item.name, takes_back)?;
                    check_name(item.second_line().unwrap_or_default(), takes_back)?;
                }
                let mut items = self.items().to_vec();
                insert(&mut items, new);
                *self = Tree::new(items)?;
                let ids = new.iter().map(|(_, item)| item.id.clone());
                Ok(TreeChange::Remove(ids.collect()))
            }
            TreeChange::Remove(ids) => {
                let mut open = ids.iter().map(find).collect::<Result<Vec<_>, _>>()?;
                if open.is_empty() {
                    return Err(ModelError::InvalidDomain);
                }
                let mut goes = vec![false; self.items().len()];
                while let Some(at) = open.pop() {
                    if !std::mem::replace(&mut goes[at], true) {
                        open.extend(self.children(at));
                    }
                }
                let mut items = self.items().to_vec();
                let gone = take(&mut items, |at| goes[at]);
                *self = Tree::new(items)?;
                Ok(TreeChange::Add(gone))
            }
            TreeChange::Place { id, parent, before } => {
                let at = find(id)?;
                let mut items = self.items().to_vec();
                let mut item = items.remove(at);
                let back = TreeChange::Place {
                    id: id.clone(),
                    parent: item.parent.clone(),
                    before: items.get(at).map(|next| next.id.clone()),
                };
                item.parent.clone_from(parent);
                let to = match before {
                    // Before itself: where it is.
                    Some(before) if before == id => at,
                    Some(before) => {
                        let to = find(before)?;
                        // It is out of the list already.
                        to - usize::from(to > at)
                    }
                    None => items.len(),
                };
                items.insert(to, item);
                *self = Tree::new(items)?;
                Ok(back)
            }
            TreeChange::Rename { id, name, detail } => {
                let at = find(id)?;
                check_name(name, takes_back)?;
                check_name(detail.as_deref().unwrap_or_default(), takes_back)?;
                let (old, second) = self.rename(at, name.clone(), detail.clone());
                Ok(TreeChange::Rename {
                    id: id.clone(),
                    name: old,
                    detail: second,
                })
            }
        }
    }
}
