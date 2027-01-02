//! `BulkPlan`: what an action on many rows will change, before it runs (`bulk-actions`).

use std::collections::{BTreeMap, BTreeSet};

use super::{CellChange, RowSource};
use crate::model::base::Id;

/// A row that an action does not touch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The row.
    pub row: Id,
    /// Why, for the user, such as "Already paid".
    pub reason: String,
}

/// What an action will do to the rows that the user selected. The host makes it, the user reads it and
/// decides, and only then the host carries it out.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BulkPlan {
    /// The action.
    pub action: Id,
    /// The rows that the user selected.
    pub rows: Vec<Id>,
    /// The cells that will change.
    pub changes: Vec<CellChange>,
    /// The rows that will be removed.
    pub removed: Vec<Id>,
    /// The rows that stay as they are.
    pub left_out: Vec<LeftOut>,
}

impl BulkPlan {
    /// A plan of this action for these rows that does nothing yet.
    pub fn new(action: Id, rows: Vec<Id>) -> BulkPlan {
        BulkPlan {
            action,
            rows,
            changes: Vec::new(),
            removed: Vec::new(),
            left_out: Vec::new(),
        }
    }

    /// Leaves a row out and says why.
    pub fn leave_out(&mut self, row: Id, reason: impl Into<String>) {
        self.left_out.push(LeftOut {
            row,
            reason: reason.into(),
        });
    }

    /// How many rows change or go.
    pub fn touched(&self) -> usize {
        let changed = self.changes.iter().map(|c| &c.row);
        changed.chain(&self.removed).collect::<BTreeSet<_>>().len()
    }

    /// Whether the plan does nothing.
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.removed.is_empty()
    }

    /// The reasons for leaving rows out and how many rows each has, the most frequent first.
    pub fn reasons(&self) -> Vec<(&str, usize)> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for left in &self.left_out {
            *counts.entry(&left.reason).or_default() += 1;
        }
        let mut all: Vec<(&str, usize)> = counts.into_iter().collect();
        all.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        all
    }

    /// Whether the plan still says what will happen: every row that it touches is loaded, and every
    /// cell that it changes still holds the value that the user read.
    pub fn is_current(&self, source: &impl RowSource) -> bool {
        // A row that a provider has not loaded has no identity here.
        let loaded = source.loaded_positions().into_iter();
        let at: BTreeMap<&Id, usize> = loaded.map(|row| (source.id(row), row)).collect();
        let holds = |c: &CellChange| {
            let row = at.get(&c.row);
            row.is_some_and(|row| source.value(*row, &c.column) == c.before)
        };
        self.changes.iter().all(holds) && self.removed.iter().all(|id| at.contains_key(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::CellValue;

    struct Rows(Vec<(Id, i64)>);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.0[row].0
        }
        fn value(&self, row: usize, _: &Id) -> CellValue {
            CellValue::Integer(self.0[row].1)
        }
    }

    fn plan() -> BulkPlan {
        let ids = ["a", "b", "c", "d", "e"].map(Id::new);
        let mut plan = BulkPlan::new(Id::new("raise"), ids.to_vec());
        for column in ["x", "y"] {
            plan.changes.push(CellChange {
                row: ids[0].clone(),
                column: Id::new(column),
                before: CellValue::Integer(1),
                after: CellValue::Integer(2),
            });
        }
        plan.removed.push(ids[1].clone());
        plan.leave_out(ids[2].clone(), "Locked");
        plan.leave_out(ids[3].clone(), "Paid");
        plan.leave_out(ids[4].clone(), "Paid");
        plan
    }

    #[test]
    fn bka001_a_plan_counts_rows_and_reasons() {
        let plan = plan();
        assert_eq!(
            plan.touched(),
            2,
            "two cells of one row, and one row that goes"
        );
        assert_eq!(plan.reasons(), [("Paid", 2), ("Locked", 1)]);
        assert!(!plan.is_empty() && BulkPlan::new(Id::new("x"), vec![]).is_empty());
    }

    #[test]
    fn bka002_a_plan_is_outdated_when_a_value_or_row_is_not_there() {
        let rows =
            |all: &[(&str, i64)]| Rows(all.iter().map(|(id, v)| (Id::new(*id), *v)).collect());
        assert!(plan().is_current(&rows(&[("a", 1), ("b", 9)])));
        assert!(!plan().is_current(&rows(&[("a", 3), ("b", 9)])));
        assert!(!plan().is_current(&rows(&[("a", 1)])));
    }
}
