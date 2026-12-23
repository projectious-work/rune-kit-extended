//! `GroupPath`: which group is which, so that a folded one stays folded when the table changes.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::{CellValue, PlanRow, RowPlan};
use crate::model::base::Id;

/// A group, named by the columns and values of it and of its outer groups, the outermost first.
///
/// Paths are equal where the plan would group the values together, so 12.5 and 12.50 are one group.
#[derive(Clone, Debug)]
pub struct GroupPath(Vec<(Id, CellValue)>);

impl GroupPath {
    /// The path of these columns and values, the outermost first.
    pub fn new(levels: impl IntoIterator<Item = (Id, CellValue)>) -> GroupPath {
        GroupPath(levels.into_iter().collect())
    }

    /// The columns and values, the outermost first.
    pub fn levels(&self) -> &[(Id, CellValue)] {
        &self.0
    }

    /// The path of each group line of the plan, in the order of the lines.
    pub fn of(plan: &RowPlan) -> Vec<GroupPath> {
        let mut open: Vec<(Id, CellValue)> = Vec::new();
        let groups = plan.rows.iter().filter_map(|row| match row {
            PlanRow::Group {
                depth,
                column,
                value,
                ..
            } => {
                open.truncate(*depth);
                open.push((column.clone(), value.clone()));
                Some(GroupPath(open.clone()))
            }
            PlanRow::Data { .. } => None,
        });
        groups.collect()
    }
}

impl Ord for GroupPath {
    fn cmp(&self, other: &GroupPath) -> Ordering {
        let levels = self.0.iter().zip(&other.0);
        levels
            .map(|((a, x), (b, y))| a.cmp(b).then_with(|| x.compare(y)))
            .find(|order| *order != Ordering::Equal)
            .unwrap_or_else(|| self.0.len().cmp(&other.0.len()))
    }
}

impl PartialOrd for GroupPath {
    fn partial_cmp(&self, other: &GroupPath) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for GroupPath {
    fn eq(&self, other: &GroupPath) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for GroupPath {}

/// The positions of the lines of the plan that are not inside a folded group. A folded group keeps
/// its own line.
pub fn shown(plan: &RowPlan, folded: &BTreeSet<GroupPath>) -> Vec<usize> {
    if folded.is_empty() {
        return (0..plan.rows.len()).collect();
    }
    let mut paths = GroupPath::of(plan).into_iter();
    // The depth of the folded group that the lines are inside.
    let mut inside: Option<usize> = None;
    let lines = plan.rows.iter().enumerate().filter_map(|(line, row)| {
        let PlanRow::Group { depth, .. } = row else {
            return inside.is_none().then_some(line);
        };
        let path = paths.next();
        if inside.is_some_and(|outer| *depth > outer) {
            return None;
        }
        inside = path.is_some_and(|p| folded.contains(&p)).then_some(*depth);
        Some(line)
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::Decimal;

    fn path(values: &[&str]) -> GroupPath {
        let levels = values.iter().enumerate();
        GroupPath::new(
            levels.map(|(at, v)| (Id::new(format!("c{at}")), CellValue::Text((*v).into()))),
        )
    }

    fn group(depth: usize, value: &str) -> PlanRow {
        PlanRow::Group {
            depth,
            column: Id::new(format!("c{depth}")),
            value: CellValue::Text(value.into()),
            count: 1,
            aggregates: Vec::new(),
        }
    }

    fn data(row: usize) -> PlanRow {
        PlanRow::Data { row }
    }

    fn plan() -> RowPlan {
        RowPlan {
            rows: vec![
                group(0, "a"),
                group(1, "x"),
                data(0),
                group(1, "y"),
                data(1),
                group(0, "b"),
                group(1, "x"),
                data(2),
            ],
            count: 3,
            totals: Vec::new(),
        }
    }

    #[test]
    fn gra001_a_group_is_its_path_of_values() {
        let all = GroupPath::of(&plan());
        assert_eq!(all[1], path(&["a", "x"]));
        assert_ne!(all[1], all[4], "the same inner value in another group");
        let number = |text| {
            let value = CellValue::Decimal(Decimal::parse(text).unwrap());
            GroupPath::new([(Id::new("c"), value)])
        };
        assert_eq!(number("12.5"), number("12.50"));
        assert!(path(&["a"]) < path(&["a", "x"]) && path(&["a", "x"]) < path(&["b"]));
    }

    #[test]
    fn gra002_a_folded_group_keeps_only_its_own_line() {
        let shown = |folded: &[&[&str]]| {
            let folded = folded.iter().map(|p| path(p)).collect();
            super::shown(&plan(), &folded)
        };
        assert_eq!(shown(&[]), [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(shown(&[&["a", "x"]]), [0, 1, 3, 4, 5, 6, 7]);
        assert_eq!(shown(&[&["a"]]), [0, 5, 6, 7]);
        // An inner group stays folded when its outer one is folded and opened again.
        assert_eq!(shown(&[&["a"], &["a", "y"], &["b"]]), [0, 5]);
        assert_eq!(shown(&[&["z"]]), [0, 1, 2, 3, 4, 5, 6, 7]);
    }
}
