//! [`Pivot`]: the totals of every combination of members, each from the rows of the source.
//!
//! Each axis is a tree of members whose root is the grand total. A row belongs to one leaf of each
//! tree, and so to every pair of an ancestor of the one and an ancestor of the other. Every value is
//! computed from the rows of its pair, never from other values (`PVT-007`).

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};

use super::{PivotAggregate, PivotAxis, PivotField, PivotLayout, PivotLimits, PivotOrder, within};
use crate::model::base::{Id, ModelError};
use crate::model::grid::config::Prepared;
use crate::model::grid::value::SortKey;
use crate::model::grid::{Aggregate, CellValue, ColumnSpec, GroupPath, RowSource};

/// One member of an axis; node 0 is the root, which is the grand total.
#[derive(Clone, Debug, PartialEq)]
pub struct PivotNode {
    /// The node it is part of; `None` for the root.
    pub parent: Option<usize>,
    /// 0 for the root, 1 for a member of the first field.
    pub depth: usize,
    /// The value of the field; `Missing` for the root.
    pub value: CellValue,
    /// How many rows it covers.
    pub count: usize,
    /// Its members, in their order.
    pub children: Vec<usize>,
}

/// What the rows of a source give for a [`PivotLayout`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pivot {
    rows: Vec<PivotNode>,
    columns: Vec<PivotNode>,
    row_fields: Vec<Id>,
    column_fields: Vec<Id>,
    measures: usize,
    /// The values of each pair of nodes that has rows.
    cells: HashMap<(u32, u32), Box<[CellValue]>>,
    /// The identity and the two leaf nodes of each row that passed the filters.
    kept: Vec<(Id, u32, u32)>,
}

/// The members of one field: for each row the number of its value in ascending order, and the
/// value of each number.
struct Members {
    of_row: Vec<u32>,
    values: Vec<CellValue>,
}

fn members(source: &impl RowSource, rows: &[usize], column: &Id) -> Members {
    let keys: Vec<SortKey> = rows
        .iter()
        .map(|&row| SortKey::new(source.value(row, column)))
        .collect();
    let mut order: Vec<usize> = (0..rows.len()).collect();
    // A stable sort: of equal numbers with other scales the first row gives the value.
    order.sort_by(|&a, &b| keys[a].compare(&keys[b]));
    let mut out = Members {
        of_row: vec![0; rows.len()],
        values: Vec::new(),
    };
    let same = |a: &usize, b: &usize| keys[*a].compare(&keys[*b]) == Ordering::Equal;
    for (number, part) in (0..).zip(order.chunk_by(same)) {
        out.values.push(keys[part[0]].value.clone());
        for &at in part {
            out.of_row[at] = number;
        }
    }
    out
}

fn root() -> PivotNode {
    PivotNode {
        parent: None,
        depth: 0,
        value: CellValue::Missing,
        count: 0,
        children: Vec::new(),
    }
}

/// The tree of an axis and the leaf of each row. The children of a node are in ascending order of
/// their values.
fn tree(
    source: &impl RowSource,
    rows: &[usize],
    fields: &[PivotField],
    most: usize,
    limit: &'static str,
) -> Result<(Vec<PivotNode>, Vec<u32>), ModelError> {
    let mut nodes = vec![root()];
    nodes[0].count = rows.len();
    let mut leaf = vec![0_u32; rows.len()];
    for (depth, field) in (1..).zip(fields) {
        let found = members(source, rows, &field.column);
        let mut known: HashMap<(u32, u32), u32> = HashMap::new();
        let mut made: Vec<(u32, u32)> = Vec::new();
        for (at, node) in leaf.iter_mut().enumerate() {
            let pair = (*node, found.of_row[at]);
            let child = match known.get(&pair) {
                Some(child) => *child,
                None => {
                    // The limit does not count the root.
                    within(nodes.len() + made.len(), most, limit)?;
                    let child = number(nodes.len() + made.len())?;
                    made.push(pair);
                    known.insert(pair, child);
                    child
                }
            };
            *node = child;
        }
        let first = nodes.len();
        for &(parent, value) in &made {
            nodes.push(PivotNode {
                parent: Some(parent as usize),
                depth,
                value: found.values[value as usize].clone(),
                count: 0,
                children: Vec::new(),
            });
        }
        let mut sorted: Vec<usize> = (0..made.len()).collect();
        sorted.sort_by_key(|&at| made[at]);
        for at in sorted {
            nodes[made[at].0 as usize].children.push(first + at);
        }
        for &node in &leaf {
            nodes[node as usize].count += 1;
        }
    }
    Ok((nodes, leaf))
}

/// A position as the number that the cells are kept under.
fn number(at: usize) -> Result<u32, ModelError> {
    u32::try_from(at).map_err(|_| ModelError::LimitExceeded { limit: "cells" })
}

/// The node and its ancestors up to the root.
fn up(nodes: &[PivotNode], leaf: u32) -> impl Iterator<Item = u32> + '_ {
    std::iter::successors(Some(leaf), |&node| {
        let parent = nodes[node as usize].parent?;
        u32::try_from(parent).ok()
    })
}

/// One measure's value for these rows.
fn measure(
    aggregate: PivotAggregate,
    values: &[CellValue],
    rows: &[u32],
) -> Result<CellValue, ModelError> {
    let mut present: Vec<&CellValue> = rows
        .iter()
        .map(|&row| &values[row as usize])
        .filter(|v| !v.is_missing())
        .collect();
    let aggregate = match aggregate {
        PivotAggregate::Count => Aggregate::Count,
        PivotAggregate::Sum => Aggregate::Sum,
        PivotAggregate::Min => Aggregate::Min,
        PivotAggregate::Max => Aggregate::Max,
        PivotAggregate::Mean => Aggregate::Mean,
        PivotAggregate::Distinct => {
            present.sort_by(|a, b| a.compare(b));
            present.dedup_by(|a, b| a.compare(b) == Ordering::Equal);
            Aggregate::Count
        }
    };
    aggregate.of_present(&present)
}

/// Orders the members of every node by the totals of a measure where a field asks for it, and turns
/// those around that descend.
fn order(
    nodes: &mut [PivotNode],
    fields: &[PivotField],
    total: impl Fn(usize, usize) -> CellValue,
) {
    for at in 0..nodes.len() {
        let Some(field) = fields.get(nodes[at].depth) else {
            continue;
        };
        let PivotOrder {
            measure,
            descending,
        } = field.order;
        if measure.is_none() && !descending {
            continue;
        }
        let mut children = std::mem::take(&mut nodes[at].children);
        let keys: HashMap<usize, CellValue> = children
            .iter()
            .map(|&c| {
                let key = measure.map_or_else(|| nodes[c].value.clone(), |m| total(c, m));
                (c, key)
            })
            .collect();
        // Stable, and the children start in ascending order of their values: that decides ties.
        children.sort_by(|a, b| {
            let (a, b) = (&keys[a], &keys[b]);
            let by = a.compare(b);
            if descending && !a.is_missing() && !b.is_missing() {
                by.reverse()
            } else {
                by
            }
        });
        nodes[at].children = children;
    }
}

/// The positions of the rows that pass every filter.
fn passing(source: &impl RowSource, layout: &PivotLayout) -> Vec<usize> {
    let filters = layout.filters.iter();
    let filters: Vec<_> = filters
        .map(|f| (&f.column, Prepared::new(&f.filter)))
        .collect();
    let passes = |row: usize| {
        filters
            .iter()
            .all(|(column, filter)| filter.accepts(&source.value(row, column)))
    };
    (0..source.len()).filter(|&row| passes(row)).collect()
}

impl Pivot {
    /// The pivot of the rows for this layout.
    pub fn new(
        source: &impl RowSource,
        columns: &[ColumnSpec],
        layout: &PivotLayout,
        limits: PivotLimits,
    ) -> Result<Pivot, ModelError> {
        within(source.len(), limits.source_rows, "source_rows")?;
        layout.check(columns, limits)?;
        let mut seen = BTreeSet::new();
        for row in 0..source.len() {
            if !seen.insert(source.id(row)) {
                let id = source.id(row).clone();
                return Err(ModelError::DuplicateId { id });
            }
        }
        let rows = passing(source, layout);
        let (row_nodes, row_leaf) = tree(
            source,
            &rows,
            &layout.rows,
            limits.row_headers,
            "row_headers",
        )?;
        let (column_nodes, column_leaf) = tree(
            source,
            &rows,
            &layout.columns,
            limits.column_headers,
            "column_headers",
        )?;
        let kept = rows.iter().zip(row_leaf.iter().zip(&column_leaf));
        let kept: Vec<(Id, u32, u32)> = kept
            .map(|(&row, (&r, &c))| (source.id(row).clone(), r, c))
            .collect();
        let ids = |fields: &[PivotField]| fields.iter().map(|f| f.column.clone()).collect();
        let mut pivot = Pivot {
            row_fields: ids(&layout.rows),
            column_fields: ids(&layout.columns),
            measures: layout.measures.len(),
            rows: row_nodes,
            columns: column_nodes,
            cells: HashMap::new(),
            kept,
        };
        pivot.fill(source, &rows, layout, limits.cells)?;
        pivot.sort(layout);
        Ok(pivot)
    }

    /// Collects the rows of every pair of nodes and computes its values.
    fn fill(
        &mut self,
        source: &impl RowSource,
        rows: &[usize],
        layout: &PivotLayout,
        most: usize,
    ) -> Result<(), ModelError> {
        // Each value of a measure is read once, however many totals use it.
        let values: Vec<Vec<CellValue>> = layout
            .measures
            .iter()
            .map(|m| {
                rows.iter()
                    .map(|&row| source.value(row, &m.column))
                    .collect()
            })
            .collect();
        let mut behind: HashMap<(u32, u32), Vec<u32>> = HashMap::new();
        for (at, (_, row_leaf, column_leaf)) in (0..).zip(&self.kept) {
            for r in up(&self.rows, *row_leaf) {
                for c in up(&self.columns, *column_leaf) {
                    behind.entry((r, c)).or_default().push(at);
                }
            }
            within(behind.len(), most, "cells")?;
        }
        self.cells.reserve(behind.len());
        for (pair, rows) in behind {
            let cell: Result<Box<[CellValue]>, ModelError> = layout
                .measures
                .iter()
                .zip(&values)
                .map(|(m, values)| measure(m.aggregate, values, &rows))
                .collect();
            self.cells.insert(pair, cell?);
        }
        Ok(())
    }

    fn sort(&mut self, layout: &PivotLayout) {
        let cells = &self.cells;
        let total = |pair: (usize, usize), measure: usize| {
            let pair = number(pair.0).ok().zip(number(pair.1).ok());
            let cell = pair.and_then(|pair| cells.get(&pair));
            cell.and_then(|c| c.get(measure))
                .cloned()
                .unwrap_or(CellValue::Missing)
        };
        order(&mut self.rows, &layout.rows, |node, m| total((node, 0), m));
        order(&mut self.columns, &layout.columns, |node, m| {
            total((0, node), m)
        });
    }

    fn nodes(&self, axis: PivotAxis) -> &[PivotNode] {
        match axis {
            PivotAxis::Rows => &self.rows,
            PivotAxis::Columns => &self.columns,
        }
    }

    /// The member at this position of an axis; 0 is the grand total.
    pub fn node(&self, axis: PivotAxis, node: usize) -> Option<&PivotNode> {
        self.nodes(axis).get(node)
    }

    /// The columns that are the fields of an axis, the outermost first.
    pub fn fields(&self, axis: PivotAxis) -> &[Id] {
        match axis {
            PivotAxis::Rows => &self.row_fields,
            PivotAxis::Columns => &self.column_fields,
        }
    }

    /// How many measures each cell has.
    pub fn measures(&self) -> usize {
        self.measures
    }

    /// How many rows passed the filters.
    pub fn count(&self) -> usize {
        self.kept.len()
    }

    /// Whether any row is behind this pair of members.
    pub fn has_rows(&self, row: usize, column: usize) -> bool {
        let pair = number(row).ok().zip(number(column).ok());
        pair.is_some_and(|pair| self.cells.contains_key(&pair))
    }

    /// The value of a measure for a row and a column member; `None` where no row is behind them,
    /// which is not zero (`PVT-008`).
    pub fn value(&self, row: usize, column: usize, measure: usize) -> Option<&CellValue> {
        let pair = number(row).ok().zip(number(column).ok())?;
        self.cells.get(&pair)?.get(measure)
    }

    /// The identities of the source rows behind a pair of members, in the order of the source.
    pub fn rows(&self, row: usize, column: usize) -> Vec<Id> {
        let under = |nodes: &[PivotNode], leaf: u32, node: usize| {
            up(nodes, leaf).any(|n| n as usize == node)
        };
        let behind = self
            .kept
            .iter()
            .filter(|(_, r, c)| under(&self.rows, *r, row) && under(&self.columns, *c, column));
        behind.map(|(id, _, _)| id.clone()).collect()
    }

    /// The fields and values of a member and of those it is part of, the outermost first; empty for
    /// the grand total.
    pub fn path(&self, axis: PivotAxis, node: usize) -> Vec<(Id, CellValue)> {
        let nodes = self.nodes(axis);
        let mut path: Vec<(Id, CellValue)> =
            std::iter::successors(nodes.get(node), |n| nodes.get(n.parent?))
                .filter_map(|n| {
                    let field = self.fields(axis).get(n.depth.checked_sub(1)?)?;
                    Some((field.clone(), n.value.clone()))
                })
                .collect();
        path.reverse();
        path
    }

    /// The nodes of an axis in the order of their lines: each before its members and the grand
    /// total last. A folded node has its line and none of its members.
    pub fn lines(&self, axis: PivotAxis, folded: &BTreeSet<GroupPath>) -> Vec<usize> {
        let nodes = self.nodes(axis);
        let Some(root) = nodes.first() else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(nodes.len());
        let mut open: Vec<usize> = root.children.iter().rev().copied().collect();
        while let Some(node) = open.pop() {
            out.push(node);
            let children = &nodes[node].children;
            let shut = !children.is_empty()
                && !folded.is_empty()
                && folded.contains(&GroupPath::new(self.path(axis, node)));
            if !shut {
                open.extend(children.iter().rev());
            }
        }
        out.push(0);
        out
    }
}
