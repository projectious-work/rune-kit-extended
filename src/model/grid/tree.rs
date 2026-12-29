//! `plan_tree`: the rows of a table whose rows stand below each other (`tree-table`).

use std::collections::{BTreeMap, BTreeSet};

use super::plan::{aggregates, check, passing, sorted, unique};
use super::{CellValue, ColumnSpec, RowSource, ViewConfig};
use crate::model::base::{Id, ModelError};

/// The most rows that can stand below each other, the top one included.
pub const TREE_DEPTH: usize = 64;

/// One row of a planned tree.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRow {
    /// Its position in the source.
    pub row: usize,
    /// How many rows it stands below.
    pub depth: usize,
    /// How many lines after it stand below it, at any depth.
    pub below: usize,
    /// Whether it is here only because a row below it passed the filters.
    pub context: bool,
    /// For each column with an aggregate where the row has no value of its own: the aggregate of the
    /// rows below it.
    pub sums: Vec<(Id, CellValue)>,
}

/// A planned tree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreePlan {
    /// Every kept row, each before the rows below it.
    pub rows: Vec<TreeRow>,
    /// How many rows were kept, without those that are only context.
    pub count: usize,
    /// The aggregates of those rows. Every value counts once.
    pub totals: Vec<(Id, CellValue)>,
}

/// The row above each row and the depth of each.
struct Nesting {
    above: Vec<Option<usize>>,
    depth: Vec<usize>,
}

/// Finds the place of each row, or why there is none.
fn nesting(source: &impl RowSource) -> Result<Nesting, ModelError> {
    let count = source.len();
    unique((0..count).map(|row| source.id(row)))?;
    let at: BTreeMap<&Id, usize> = (0..count).map(|row| (source.id(row), row)).collect();
    let above = (0..count).map(|row| match source.parent(row) {
        None => Ok(None),
        Some(id) => {
            let found = at.get(id).copied();
            found
                .map(Some)
                .ok_or_else(|| ModelError::UnknownId { id: id.clone() })
        }
    });
    let above: Vec<Option<usize>> = above.collect::<Result<_, _>>()?;
    let mut depth: Vec<Option<usize>> = vec![None; count];
    let mut path = Vec::new();
    for row in 0..count {
        path.clear();
        let mut next = Some(row);
        // Up to a row whose depth is known, or past the top.
        let base = loop {
            let Some(at) = next else { break 0 };
            if let Some(known) = depth[at] {
                break known + 1;
            }
            if path.len() == count {
                return Err(ModelError::ParentCycle {
                    ids: around(source, &above, row),
                });
            }
            path.push(at);
            next = above[at];
        };
        if base + path.len() > TREE_DEPTH {
            return Err(ModelError::LimitExceeded {
                limit: "tree_depth",
            });
        }
        for (step, at) in path.iter().rev().enumerate() {
            depth[*at] = Some(base + step);
        }
    }
    let depth = depth.into_iter().map(Option::unwrap_or_default).collect();
    Ok(Nesting { above, depth })
}

/// The rows of the circle that the way up from `row` ends in.
fn around(source: &impl RowSource, above: &[Option<usize>], row: usize) -> Vec<Id> {
    let up = |row: usize| above[row].unwrap_or(row);
    let start = (0..above.len()).fold(row, |at, _| up(at));
    let mut ids = vec![source.id(start).clone()];
    let mut at = up(start);
    while at != start {
        ids.push(source.id(at).clone());
        at = up(at);
    }
    ids
}

/// The rows of a tree after filter and sort: rows below the same one are sorted among themselves.
///
/// A row that passes the filters keeps the rows below it, and the rows above it as context. The groups
/// of the arrangement are not used, because the rows have an order of their own.
///
/// # Errors
///
/// [`ModelError::UnknownId`] for a row above that does not exist, [`ModelError::ParentCycle`] when
/// rows stand below themselves, [`ModelError::LimitExceeded`] beyond [`TREE_DEPTH`], and the errors of
/// [`plan`](super::plan).
pub fn plan_tree(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    config: &ViewConfig,
) -> Result<TreePlan, ModelError> {
    check(columns, config)?;
    let shape = nesting(source)?;
    let count = source.len();
    let mut by_depth: Vec<usize> = (0..count).collect();
    by_depth.sort_by_key(|&row| shape.depth[row]);
    let mut kept = vec![false; count];
    for row in passing(source, columns, config, None) {
        kept[row] = true;
    }
    for &row in &by_depth {
        kept[row] |= shape.above[row].is_some_and(|above| kept[above]);
    }
    let mut context = vec![false; count];
    for &row in by_depth.iter().rev() {
        if let Some(above) = shape.above[row]
            && (kept[row] || context[row])
        {
            context[above] |= !kept[above];
        }
    }
    let mut config = config.clone();
    config.group.clear();
    let shown: Vec<usize> = (0..count).filter(|&r| kept[r] || context[r]).collect();
    // The rows below each one in their order. Those at the top have no key.
    let mut below: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new();
    for (_, row) in sorted(source, &config, &shown) {
        below.entry(shape.above[row]).or_default().push(row);
    }
    let mut rows: Vec<TreeRow> = Vec::with_capacity(shown.len());
    let mut next: Vec<usize> = below.remove(&None).unwrap_or_default();
    next.reverse();
    while let Some(row) = next.pop() {
        rows.push(TreeRow {
            row,
            depth: shape.depth[row],
            below: 0,
            context: context[row],
            sums: Vec::new(),
        });
        let inner = below.remove(&Some(row)).unwrap_or_default();
        next.extend(inner.into_iter().rev());
    }
    let counted: Vec<usize> = rows.iter().filter(|r| !r.context).map(|r| r.row).collect();
    let mut plan = TreePlan {
        count: counted.len(),
        totals: aggregates(source, columns, &counted)?,
        rows,
    };
    measure(&mut plan.rows);
    add_sums(source, columns, &mut plan.rows)?;
    Ok(plan)
}

/// Finds how many lines stand below each.
fn measure(rows: &mut [TreeRow]) {
    // The lines that later ones can still stand below.
    let mut open: Vec<usize> = Vec::new();
    for at in 0..=rows.len() {
        let depth = rows.get(at).map_or(0, |row| row.depth);
        while open.len() > depth {
            if let Some(ended) = open.pop() {
                rows[ended].below = at - ended - 1;
            }
        }
        open.push(at);
    }
}

fn add_sums(
    source: &impl RowSource,
    columns: &[ColumnSpec],
    rows: &mut [TreeRow],
) -> Result<(), ModelError> {
    for column in columns {
        let Some(aggregate) = column.aggregate else {
            continue;
        };
        let values: Vec<CellValue> = rows
            .iter()
            .map(|row| source.value(row.row, &column.id))
            .collect();
        for at in 0..rows.len() {
            let below = rows[at].below;
            if below == 0 || !values[at].is_missing() {
                continue;
            }
            // Every line is below at most `TREE_DEPTH` others, so this work stays bounded.
            let inner = rows[at + 1..=at + below].iter().zip(&values[at + 1..]);
            let present = inner.filter(|(row, value)| !row.context && !value.is_missing());
            let present: Vec<&CellValue> = present.map(|(_, value)| value).collect();
            let sum = aggregate.of_present(&present)?;
            rows[at].sums.push((column.id.clone(), sum));
        }
    }
    Ok(())
}

/// The positions of the lines that do not stand below a closed row. Context is always open, because
/// what was found stands below it.
pub fn shown_rows(rows: &[TreeRow], source: &impl RowSource, closed: &BTreeSet<Id>) -> Vec<usize> {
    let mut out = Vec::with_capacity(rows.len());
    let mut at = 0;
    while let Some(row) = rows.get(at) {
        out.push(at);
        let shut = row.below > 0 && !row.context && closed.contains(source.id(row.row));
        at += if shut { row.below + 1 } else { 1 };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::{Aggregate, Decimal, Filter, FilterSpec, SortSpec};

    /// Rows of identity, row above and amount.
    struct Rows(Vec<(Id, Option<Id>, CellValue)>);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.0[row].0
        }
        fn value(&self, row: usize, column: &Id) -> CellValue {
            match column.as_str() {
                "name" => CellValue::Text(self.0[row].0.to_string()),
                _ => self.0[row].2.clone(),
            }
        }
        fn parent(&self, row: usize) -> Option<&Id> {
            self.0[row].1.as_ref()
        }
    }

    fn rows(all: &[(&str, &str, &str)]) -> Rows {
        let row = |&(id, above, amount): &(&str, &str, &str)| {
            let above = (!above.is_empty()).then(|| Id::new(above));
            let amount = Decimal::parse(amount).map_or(CellValue::Missing, CellValue::Decimal);
            (Id::new(id), above, amount)
        };
        Rows(all.iter().map(row).collect())
    }

    fn sample() -> Rows {
        rows(&[
            ("b1", "b", "2"),
            ("a", "", ""),
            ("a1", "a", ""),
            ("a11", "a1", "0.1"),
            ("a12", "a1", "0.20"),
            ("a2", "a", "5"),
            ("b", "", "7"),
        ])
    }

    fn columns() -> Vec<ColumnSpec> {
        let column = |id: &str, aggregate| ColumnSpec {
            id: Id::new(id),
            title: id.into(),
            width: 80.0,
            editor: None,
            aggregate,
        };
        vec![column("name", None), column("amount", Some(Aggregate::Sum))]
    }

    fn names(source: &Rows, plan: &TreePlan) -> Vec<String> {
        let line = |r: &TreeRow| {
            let sum = r
                .sums
                .first()
                .map_or(String::new(), |(_, v)| format!("={v}"));
            let context = if r.context { "?" } else { "" };
            format!("{}{}{context}{sum}", " ".repeat(r.depth), source.id(r.row))
        };
        plan.rows.iter().map(line).collect()
    }

    #[test]
    fn trt001_rows_stand_below_theirs_and_are_sorted_there() {
        let source = sample();
        let plan = plan_tree(&source, &columns(), &ViewConfig::default()).unwrap();
        let all = ["a=5.30", " a1=0.30", "  a11", "  a12", " a2", "b", " b1"];
        assert_eq!(names(&source, &plan), all);
        assert_eq!(plan.count, 7);
        assert_eq!(plan.totals[0].1.to_string(), "14.30", "each value once");
        let config = ViewConfig {
            sort: vec![SortSpec {
                column: Id::new("name"),
                descending: true,
            }],
            ..ViewConfig::default()
        };
        let plan = plan_tree(&source, &columns(), &config).unwrap();
        let all = ["b", " b1", "a=5.30", " a2", " a1=0.30", "  a12", "  a11"];
        assert_eq!(names(&source, &plan), all);
    }

    #[test]
    fn trt002_a_filter_keeps_what_is_above_and_below() {
        let source = sample();
        let find = |search: &str| {
            let config = ViewConfig {
                search: search.into(),
                ..ViewConfig::default()
            };
            plan_tree(&source, &columns(), &config).unwrap()
        };
        let plan = find("a12");
        assert_eq!(names(&source, &plan), ["a?=0.20", " a1?=0.20", "  a12"]);
        assert_eq!(
            (plan.count, plan.totals[0].1.to_string().as_str()),
            (1, "0.20")
        );
        let plan = find("a1");
        let all = ["a?=0.30", " a1=0.30", "  a11", "  a12"];
        assert_eq!(names(&source, &plan), all);
        assert_eq!(plan.count, 3);
        let config = ViewConfig {
            filters: vec![FilterSpec {
                column: Id::new("amount"),
                filter: Filter::AtLeast(CellValue::Integer(100)),
            }],
            ..ViewConfig::default()
        };
        assert_eq!(plan_tree(&source, &columns(), &config).unwrap().rows, []);
    }

    #[test]
    fn trt003_a_closed_row_hides_what_is_below_it() {
        let source = sample();
        let plan = plan_tree(&source, &columns(), &ViewConfig::default()).unwrap();
        let shown = |closed: &[&str]| {
            let closed = closed.iter().map(|id| Id::new(*id)).collect();
            shown_rows(&plan.rows, &source, &closed)
        };
        assert_eq!(shown(&[]), [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(shown(&["a1"]), [0, 1, 4, 5, 6]);
        assert_eq!(shown(&["a", "a1", "b", "b1"]), [0, 5]);
    }

    #[test]
    fn trt004_a_wrong_tree_is_an_error() {
        let code = |all: &[(&str, &str, &str)]| {
            let error = plan_tree(&rows(all), &columns(), &ViewConfig::default());
            error.unwrap_err().code()
        };
        assert_eq!(code(&[("a", "z", "")]), "unknown_id");
        assert_eq!(code(&[("a", "", ""), ("a", "", "")]), "duplicate_id");
        let cycle = "dependency_cycle";
        assert_eq!(code(&[("a", "a", "")]), cycle);
        assert_eq!(
            code(&[("c", "a", ""), ("a", "b", ""), ("b", "a", "")]),
            cycle
        );
    }

    #[test]
    fn trt005_a_deep_or_wide_tree_does_not_stall() {
        let id = |n: usize| Id::new(format!("{n}"));
        let chain = |count: usize| {
            let above = |n: usize| n.checked_sub(1).map(id);
            Rows(
                (0..count)
                    .map(|n| (id(n), above(n), CellValue::Integer(1)))
                    .collect(),
            )
        };
        assert!(plan_tree(&chain(TREE_DEPTH), &columns(), &ViewConfig::default()).is_ok());
        let error = plan_tree(&chain(50_000), &columns(), &ViewConfig::default()).unwrap_err();
        assert_eq!(error.code(), "limit_exceeded");
        let wide = (0..50_000).map(|n: usize| {
            let above = n.checked_sub(1).map(|n| id(n / 10));
            (id(n), above, CellValue::Missing)
        });
        let plan = plan_tree(&Rows(wide.collect()), &columns(), &ViewConfig::default());
        assert_eq!(plan.unwrap().rows.len(), 50_000);
    }
}
