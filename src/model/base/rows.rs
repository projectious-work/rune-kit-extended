//! Rows of named values that several people change together: the rows of a table, the answers of a
//! form, the settings of an object or whatever else a host keeps in such a shape.

use std::collections::BTreeMap;

use super::{Id, Joint, ModelError};

/// Rows in an order, each with values by the name of their column. Everyone who changes them ends up
/// with the same (see [`Shared`](super::Shared)): two values of one row do not disturb each other,
/// and of two for the same cell the later one stays.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, JointRows, RowChange, Shared};
/// let id = Id::new;
/// let mut form = JointRows::default();
/// form.push(id("order 7"), [(id("name"), "Ann".to_owned())])?;
/// let mut ann = Shared::new(id("ann"), form.clone());
/// let mut ben = Shared::new(id("ben"), form);
/// let set = |column: &str, value: &str| RowChange::Set {
///     row: Id::new("order 7"),
///     column: Id::new(column),
///     value: Some(value.to_owned()),
/// };
/// ann.change(set("name", "Anna"), false);
/// ben.change(set("town", "Kiel"), false);
/// for message in [ann.outgoing().unwrap(), ben.outgoing().unwrap()] {
///     ann.receive(message.clone());
///     ben.receive(message);
/// }
/// assert_eq!(ann.data(), ben.data());
/// assert_eq!(ann.data().value(&id("order 7"), &id("town")).unwrap(), "Kiel");
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct JointRows<V> {
    order: Vec<Id>,
    cells: BTreeMap<Id, BTreeMap<Id, V>>,
}

impl<V> Default for JointRows<V> {
    fn default() -> JointRows<V> {
        JointRows {
            order: Vec::new(),
            cells: BTreeMap::new(),
        }
    }
}

/// A change of [`JointRows`].
#[derive(Clone, Debug, PartialEq)]
pub enum RowChange<V> {
    /// A new row.
    Put {
        /// Its identity, which no other row may ever have: two people may add one at the same time.
        row: Id,
        /// Its values.
        cells: BTreeMap<Id, V>,
        /// The row it stands before. At the end without one, or where that one is gone.
        before: Option<Id>,
    },
    /// A row goes.
    Take(Id),
    /// A row stands elsewhere.
    Move {
        /// The row.
        row: Id,
        /// The row it stands before, as for a new one.
        before: Option<Id>,
    },
    /// A value of a row.
    Set {
        /// The row.
        row: Id,
        /// The name of the value.
        column: Id,
        /// The value; none takes it away.
        value: Option<V>,
    },
}

impl<V: Clone> JointRows<V> {
    /// Adds a row at the end, for what a host begins with.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] for a row that is there.
    pub fn push(
        &mut self,
        row: Id,
        cells: impl IntoIterator<Item = (Id, V)>,
    ) -> Result<(), ModelError> {
        if self.cells.contains_key(&row) {
            return Err(ModelError::DuplicateId { id: row });
        }
        self.order.push(row.clone());
        self.cells.insert(row, cells.into_iter().collect());
        Ok(())
    }

    /// The rows in order.
    pub fn rows(&self) -> &[Id] {
        &self.order
    }

    /// The values of a row by their names.
    pub fn row(&self, row: &Id) -> Option<&BTreeMap<Id, V>> {
        self.cells.get(row)
    }

    /// One value.
    pub fn value(&self, row: &Id, column: &Id) -> Option<&V> {
        self.cells.get(row)?.get(column)
    }

    /// The row after this one.
    fn next(&self, row: &Id) -> Option<Id> {
        let at = self.order.iter().position(|id| id == row)?;
        self.order.get(at + 1).cloned()
    }

    fn insert(&mut self, row: &Id, before: Option<&Id>) {
        let at = before.and_then(|next| self.order.iter().position(|id| id == next));
        self.order
            .insert(at.unwrap_or(self.order.len()), row.clone());
    }
}

impl<V: Clone + PartialEq> Joint for JointRows<V> {
    type Change = RowChange<V>;

    fn apply(&mut self, change: &RowChange<V>) -> bool {
        match change {
            RowChange::Put { row, cells, before } => {
                if self.cells.contains_key(row) {
                    return false;
                }
                self.insert(row, before.as_ref());
                self.cells.insert(row.clone(), cells.clone());
            }
            RowChange::Take(row) => {
                if self.cells.remove(row).is_none() {
                    return false;
                }
                self.order.retain(|id| id != row);
            }
            RowChange::Move { row, before } => {
                if !self.cells.contains_key(row) || before.as_ref() == Some(row) {
                    return false;
                }
                self.order.retain(|id| id != row);
                self.insert(row, before.as_ref());
            }
            RowChange::Set { row, column, value } => {
                let Some(cells) = self.cells.get_mut(row) else {
                    return false;
                };
                match value {
                    Some(value) => cells.insert(column.clone(), value.clone()),
                    None => cells.remove(column),
                };
            }
        }
        true
    }

    fn inverse(&self, change: &RowChange<V>) -> Option<RowChange<V>> {
        Some(match change {
            RowChange::Put { row, .. } => RowChange::Take(row.clone()),
            RowChange::Take(row) => RowChange::Put {
                row: row.clone(),
                cells: self.cells.get(row)?.clone(),
                before: self.next(row),
            },
            RowChange::Move { row, .. } => {
                self.cells.get(row)?;
                RowChange::Move {
                    row: row.clone(),
                    before: self.next(row),
                }
            }
            RowChange::Set { row, column, .. } => RowChange::Set {
                row: row.clone(),
                column: column.clone(),
                value: self.cells.get(row)?.get(column).cloned(),
            },
        })
    }

    fn same(change: &RowChange<V>, other: &RowChange<V>) -> bool {
        match (change, other) {
            (
                RowChange::Set { row, column, .. },
                RowChange::Set {
                    row: of,
                    column: at,
                    ..
                },
            ) => row == of && column == at,
            (RowChange::Move { row, .. }, RowChange::Move { row: other, .. })
            | (RowChange::Take(row), RowChange::Set { row: other, .. }) => row == other,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> Id {
        Id::new(text)
    }

    #[test]
    fn coe014_every_change_of_rows_has_a_way_back() {
        let mut rows = JointRows::default();
        for name in ["a", "b", "c"] {
            rows.push(id(name), [(id("n"), 1)]).unwrap();
        }
        assert!(rows.push(id("a"), []).is_err());
        let set = |row: &str, value| RowChange::Set {
            row: id(row),
            column: id("n"),
            value,
        };
        let changes = [
            RowChange::Take(id("a")),
            RowChange::Take(id("c")),
            RowChange::Move {
                row: id("c"),
                before: Some(id("a")),
            },
            RowChange::Put {
                row: id("d"),
                cells: BTreeMap::new(),
                before: Some(id("gone")),
            },
            set("b", None),
            set("b", Some(5)),
        ];
        for change in changes {
            let mut now = rows.clone();
            let back = rows.inverse(&change).unwrap();
            assert!(now.apply(&change));
            assert_ne!(now, rows, "{change:?}");
            assert!(now.apply(&back));
            assert_eq!(now, rows, "{change:?}");
        }
        assert!(!rows.apply(&set("gone", Some(1))));
        assert!(!rows.apply(&RowChange::Take(id("gone"))));
    }
}
