//! `EditHistory`: the edits that the host accepted, and the way back.

use std::collections::{BTreeMap, VecDeque};

use super::{CellChange, CellValue, RowSource};
use crate::model::base::{Applied, Id};

/// How many steps a history keeps unless the host says otherwise.
const LIMIT: usize = 100;

/// Which way a step is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Back to the values before the edit.
    Undo,
    /// Forward again to the values of the edit.
    Redo,
}

/// The changes of one undo or redo, which the host applies or ignores as it does with an edit.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// Which way it goes.
    pub direction: Direction,
    /// The changes, from the present values to the wanted ones.
    pub changes: Vec<CellChange>,
    /// The step, so that an outdated proposal is known.
    step: u64,
}

/// A cell that does not hold what the step left there.
#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    /// The row.
    pub row: Id,
    /// The column.
    pub column: Id,
    /// The value that the step left.
    pub expected: CellValue,
    /// The value that is there; `None` when the row is not there.
    pub found: Option<CellValue>,
}

/// Why there is no proposal.
#[derive(Clone, Debug, PartialEq)]
pub enum Blocked {
    /// There is no step in this direction.
    Empty,
    /// These cells changed since the step. It stays where it is until the host
    /// [discards](EditHistory::discard) it.
    Changed(Vec<Conflict>),
}

#[derive(Clone, Debug)]
struct Step {
    id: u64,
    changes: Vec<CellChange>,
}

/// The edits of a table as steps to undo and redo. It changes no data: the host records what it
/// accepted, and takes each way back as a new proposal.
#[derive(Clone, Debug)]
pub struct EditHistory {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
    limit: usize,
    made: u64,
}

impl Default for EditHistory {
    fn default() -> EditHistory {
        EditHistory::new(LIMIT)
    }
}

/// Each cell once, from its first value to its last.
fn merged(changes: Vec<CellChange>) -> Vec<CellChange> {
    let mut at: BTreeMap<(Id, Id), usize> = BTreeMap::new();
    let mut out: Vec<CellChange> = Vec::with_capacity(changes.len());
    for change in changes {
        let cell = (change.row.clone(), change.column.clone());
        match at.get(&cell).and_then(|&i| out.get_mut(i)) {
            Some(first) => first.after = change.after,
            None => {
                at.insert(cell, out.len());
                out.push(change);
            }
        }
    }
    out.retain(|c| c.before != c.after);
    out
}

/// The cells of `changes` whose present value is not their `before`.
fn conflicts(source: &impl RowSource, changes: &[CellChange]) -> Vec<Conflict> {
    let mut places: BTreeMap<&Id, Option<usize>> = changes.iter().map(|c| (&c.row, None)).collect();
    for row in (0..source.len()).filter(|&row| source.is_loaded(row)) {
        if let Some(place) = places.get_mut(source.id(row)) {
            *place = Some(row);
        }
    }
    let found = changes.iter().filter_map(|change| {
        let row = places.get(&change.row).copied().flatten();
        let found = row.map(|row| source.value(row, &change.column));
        (found.as_ref() != Some(&change.before)).then(|| Conflict {
            row: change.row.clone(),
            column: change.column.clone(),
            expected: change.before.clone(),
            found,
        })
    });
    found.collect()
}

impl EditHistory {
    /// An empty history that keeps at most `limit` steps.
    pub fn new(limit: usize) -> EditHistory {
        EditHistory {
            undo: VecDeque::new(),
            redo: Vec::new(),
            limit,
            made: 0,
        }
    }

    /// Records the changes of one edit or paste that the host applied, with the values that it
    /// stored. The undone steps are gone then.
    ///
    /// The `before` of a change is what the user saw. A host that applies a change although it
    /// holds another value by then records that value as `before`, so that undo restores it.
    pub fn accepted(&mut self, changes: Vec<CellChange>) {
        let changes = merged(changes);
        if changes.is_empty() {
            return;
        }
        self.redo.clear();
        self.made += 1;
        self.undo.push_back(Step {
            id: self.made,
            changes,
        });
        while self.undo.len() > self.limit {
            self.undo.pop_front();
        }
    }

    /// The reverse of the latest step, as a proposal. The history stays as it is until
    /// [`EditHistory::accept`].
    pub fn undo(&self, source: &impl RowSource) -> Result<Proposal, Blocked> {
        let step = self.undo.back().ok_or(Blocked::Empty)?;
        let back = step.changes.iter().map(|c| CellChange {
            row: c.row.clone(),
            column: c.column.clone(),
            before: c.after.clone(),
            after: c.before.clone(),
        });
        propose(source, Direction::Undo, step.id, back.collect())
    }

    /// The latest undone step again, as a proposal.
    pub fn redo(&self, source: &impl RowSource) -> Result<Proposal, Blocked> {
        let step = self.redo.last().ok_or(Blocked::Empty)?;
        propose(source, Direction::Redo, step.id, step.changes.clone())
    }

    /// Whether the host may apply this proposal. After `Accepted` it stores the values; the step is
    /// then on the other side. A proposal that another step overtook is `Stale`.
    pub fn accept(&mut self, proposal: &Proposal) -> Applied {
        let latest = match proposal.direction {
            Direction::Undo => self.undo.back(),
            Direction::Redo => self.redo.last(),
        };
        if latest.is_none_or(|step| step.id != proposal.step) {
            return Applied::Stale;
        }
        match proposal.direction {
            Direction::Undo => self.redo.extend(self.undo.pop_back()),
            Direction::Redo => self.undo.extend(self.redo.pop()),
        }
        Applied::Accepted
    }

    /// Drops the latest step of this direction, such as one that is blocked by a later change.
    pub fn discard(&mut self, direction: Direction) {
        match direction {
            Direction::Undo => drop(self.undo.pop_back()),
            Direction::Redo => drop(self.redo.pop()),
        }
    }

    /// Forgets every step, such as when the host loads other data.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// How many steps can be undone.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// How many steps can be redone.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}

fn propose(
    source: &impl RowSource,
    direction: Direction,
    step: u64,
    changes: Vec<CellChange>,
) -> Result<Proposal, Blocked> {
    let changed = conflicts(source, &changes);
    if !changed.is_empty() {
        return Err(Blocked::Changed(changed));
    }
    Ok(Proposal {
        direction,
        changes,
        step,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One column of numbers.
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

    impl Rows {
        fn apply(&mut self, changes: &[CellChange]) {
            for change in changes {
                let row = self.0.iter_mut().find(|r| r.0 == change.row).unwrap();
                let CellValue::Integer(value) = change.after else {
                    panic!("{change:?}");
                };
                row.1 = value;
            }
        }

        fn values(&self) -> Vec<i64> {
            self.0.iter().map(|r| r.1).collect()
        }
    }

    fn rows() -> Rows {
        Rows(vec![(Id::new("a"), 1), (Id::new("b"), 2)])
    }

    fn change(row: &str, before: i64, after: i64) -> CellChange {
        CellChange {
            row: Id::new(row),
            column: Id::new("n"),
            before: CellValue::Integer(before),
            after: CellValue::Integer(after),
        }
    }

    fn edit(history: &mut EditHistory, rows: &mut Rows, changes: Vec<CellChange>) {
        rows.apply(&changes);
        history.accepted(changes);
    }

    fn take(history: &mut EditHistory, rows: &mut Rows, proposal: &Proposal) {
        assert_eq!(history.accept(proposal), Applied::Accepted);
        rows.apply(&proposal.changes);
    }

    #[test]
    fn gra030_and_gra032_a_paste_is_one_step_there_and_back() {
        let (mut history, mut rows) = (EditHistory::default(), rows());
        assert_eq!(history.undo(&rows), Err(Blocked::Empty));
        let paste = vec![change("a", 1, 10), change("b", 2, 20)];
        edit(&mut history, &mut rows, paste);
        let back = history.undo(&rows).unwrap();
        assert_eq!(back.changes, [change("a", 10, 1), change("b", 20, 2)]);
        assert_eq!(history.undo_len(), 1, "a proposal changes nothing");
        take(&mut history, &mut rows, &back);
        assert_eq!((rows.values(), history.redo_len()), (vec![1, 2], 1));
        assert_eq!(history.accept(&back), Applied::Stale);
        let again = history.redo(&rows).unwrap();
        take(&mut history, &mut rows, &again);
        assert_eq!(rows.values(), [10, 20]);
        assert_eq!((history.undo_len(), history.redo_len()), (1, 0));
    }

    #[test]
    fn gra030_a_new_edit_drops_the_redo_steps() {
        let (mut history, mut rows) = (EditHistory::default(), rows());
        edit(&mut history, &mut rows, vec![change("a", 1, 3)]);
        let back = history.undo(&rows).unwrap();
        take(&mut history, &mut rows, &back);
        let old = history.redo(&rows).unwrap();
        history.accepted(Vec::new());
        assert_eq!(history.redo_len(), 1, "no changes are no step");
        edit(&mut history, &mut rows, vec![change("b", 2, 4)]);
        assert_eq!(history.redo(&rows), Err(Blocked::Empty));
        assert_eq!(history.accept(&old), Applied::Stale);
    }

    #[test]
    fn gra033_a_later_change_blocks_the_step_until_it_is_dropped() {
        let (mut history, mut rows) = (EditHistory::default(), rows());
        edit(&mut history, &mut rows, vec![change("b", 2, 4)]);
        edit(
            &mut history,
            &mut rows,
            vec![change("a", 1, 3), change("b", 4, 5)],
        );
        rows.0[0].1 = 7;
        let conflict = |found| Conflict {
            row: Id::new("a"),
            column: Id::new("n"),
            expected: CellValue::Integer(3),
            found,
        };
        let changed = Blocked::Changed(vec![conflict(Some(CellValue::Integer(7)))]);
        assert_eq!(history.undo(&rows), Err(changed));
        rows.0.remove(0);
        let gone = Blocked::Changed(vec![conflict(None)]);
        assert_eq!(history.undo(&rows), Err(gone));
        history.discard(Direction::Undo);
        // The older step expects 4, and the dropped one left 5.
        assert!(matches!(history.undo(&rows), Err(Blocked::Changed(_))));
        rows.0[0].1 = 4;
        assert_eq!(history.undo(&rows).unwrap().changes, [change("b", 4, 2)]);
    }

    #[test]
    fn gra031_the_oldest_step_goes_first() {
        let (mut history, mut rows) = (EditHistory::new(2), rows());
        for value in [1, 2, 3] {
            edit(&mut history, &mut rows, vec![change("a", value, value + 1)]);
        }
        assert_eq!(history.undo_len(), 2);
        for wanted in [3, 2] {
            let back = history.undo(&rows).unwrap();
            take(&mut history, &mut rows, &back);
            assert_eq!(rows.0[0].1, wanted);
        }
        assert_eq!(history.undo(&rows), Err(Blocked::Empty));
        let mut none = EditHistory::new(0);
        none.accepted(vec![change("a", 1, 2)]);
        assert_eq!(none.undo_len(), 0);
    }

    #[test]
    fn gra030_a_cell_named_twice_goes_from_first_to_last() {
        let (mut history, mut rows) = (EditHistory::default(), rows());
        let changes = vec![change("a", 1, 3), change("a", 3, 5)];
        edit(&mut history, &mut rows, changes);
        assert_eq!(history.undo(&rows).unwrap().changes, [change("a", 5, 1)]);
    }
}
