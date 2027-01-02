//! Where the cells and headers of a pivot are, for what other views lay over it.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};

use rune::Tx;
use rune_kit::Kit;

use super::cells::Sizes;
use super::state::{PivotState, Spot};
use super::surface::{Link, PivotView, reveal};
use crate::model::base::Id;
use crate::model::grid::{CellValue, PivotAggregate, PivotAxis, RowSource};
use crate::model::marks::{MarkAnchor, MarkSpot};
use crate::view::marks::{MarkMap, MarkPart, MarkShown};

/// The names of the kinds of headers.
const ROW: &str = "row";
const COLUMN: &str = "column";
const MEASURE: &str = "measure";

/// The cells and headers of a `PivotView` for a `MarkLayer`: a mark remembers the members of the row and
/// of the column and the measure. So it stays at its value when members are folded, sorted or added. Where
/// another arrangement of the fields has no such value, the mark is lost.
#[must_use = "MarkLayer::map takes it"]
pub struct PivotMarks<S, R> {
    link: Link<S, R>,
    sizes: Sizes,
    /// The lines and the columns of values by what they stand for, once a mark asks for one that the
    /// view did not tell.
    lines: OnceCell<Found>,
}

/// The lines that show, and the members that there are.
struct Found {
    rows: HashMap<Id, usize>,
    columns: HashMap<Id, usize>,
    all_rows: BTreeSet<Id>,
    all_columns: BTreeSet<Id>,
}

/// A text with its length before it, so that two lists of texts are never written alike.
fn told(text: &str) -> String {
    format!("{}:{text}", text.len())
}

fn amount(value: &CellValue) -> String {
    match value {
        CellValue::Missing => "none".into(),
        CellValue::Text(text) => format!("text {text}"),
        CellValue::Boolean(yes) => format!("is {yes}"),
        // A whole number is the same with and without decimal places.
        CellValue::Integer(number) => format!("number {number}"),
        CellValue::Decimal(number) => format!("number {number}"),
        CellValue::Float(number) => format!("number {}", number.get()),
        CellValue::Date(date) => format!("date {date}"),
        CellValue::Instant(instant) => format!("time {}", instant.millis()),
    }
}

/// The name of a summary in a stored mark.
fn summary(aggregate: PivotAggregate) -> &'static str {
    match aggregate {
        PivotAggregate::Count => "count",
        PivotAggregate::Sum => "sum",
        PivotAggregate::Min => "min",
        PivotAggregate::Max => "max",
        PivotAggregate::Mean => "mean",
        PivotAggregate::Distinct => "distinct",
    }
}

impl PivotState {
    /// What a member stands for: the fields and values on the way to it.
    fn identity(&self, axis: PivotAxis, node: usize) -> Id {
        let path = self.pivot().path(axis, node);
        let parts = path
            .iter()
            .map(|(field, value)| told(field.as_str()) + &told(&amount(value)));
        // The grand total has no member, and says so.
        Id::new(format!("/{}", parts.collect::<String>()))
    }

    /// The same for a member of the columns with a measure.
    fn identity_with(&self, node: usize, measure: usize) -> Option<Id> {
        let measure = self.layout().measures.get(measure)?;
        let of = told(measure.column.as_str()) + &told(summary(measure.aggregate));
        let node = self.identity(PivotAxis::Columns, node);
        Some(Id::new(of + node.as_str()))
    }

    /// What an element stands for, by the part of its key after that of the view.
    fn marked(&self, part: &str) -> Option<MarkAnchor> {
        let mut words = part.split('/');
        let (kind, first) = (words.next()?, words.next()?.parse::<usize>().ok()?);
        let second = words.next().map(str::parse::<usize>);
        if words.next().is_some() {
            return None;
        }
        let column = |column: usize| {
            let (node, measure) = self.column_at(column)?;
            self.identity_with(node, measure)
        };
        let row = |line: usize| {
            let node = self.rows.nodes.get(line)?;
            Some(self.identity(PivotAxis::Rows, *node))
        };
        Some(match (kind, second) {
            ("cell", Some(Ok(second))) => MarkAnchor::Cell {
                row: row(first)?,
                column: column(second)?,
            },
            (ROW, None) => MarkAnchor::item(ROW, row(first)?),
            (MEASURE, None) => MarkAnchor::item(MEASURE, column(first)?),
            (COLUMN, Some(Ok(line))) => {
                let node = *self.across.nodes.get(line)?;
                MarkAnchor::item(COLUMN, self.identity(PivotAxis::Columns, node))
            }
            _ => return None,
        })
    }
}

impl<S: 'static, R: RowSource + 'static> PivotMarks<S, R> {
    /// For this pivot.
    pub fn new(pivot: &PivotView<S, R>, kit: &Kit) -> PivotMarks<S, R> {
        PivotMarks {
            link: pivot.link.clone(),
            sizes: pivot.sizes(kit),
            lines: OnceCell::new(),
        }
    }

    fn found(&self, s: &S) -> &Found {
        self.lines.get_or_init(|| {
            let state = (self.link.get)(s);
            let (pivot, open) = (state.pivot(), BTreeSet::new());
            let all = |axis| pivot.lines(axis, &open).into_iter();
            let rows = state.rows.nodes.iter().enumerate();
            let columns = 0..state.value_columns();
            let measures = 0..pivot.measures();
            let across = all(PivotAxis::Columns);
            Found {
                rows: rows
                    .map(|(line, node)| (state.identity(PivotAxis::Rows, *node), line))
                    .collect(),
                columns: columns
                    .filter_map(|column| {
                        let (node, measure) = state.column_at(column)?;
                        Some((state.identity_with(node, measure)?, column))
                    })
                    .collect(),
                all_rows: all(PivotAxis::Rows)
                    .map(|node| state.identity(PivotAxis::Rows, node))
                    .collect(),
                all_columns: across
                    .flat_map(|node| {
                        let with = measures
                            .clone()
                            .filter_map(move |at| state.identity_with(node, at));
                        with.chain([state.identity(PivotAxis::Columns, node)])
                    })
                    .collect(),
            }
        })
    }

    /// The spot of a cell or header that shows or could be scrolled to, and the rest of its key.
    fn spot(&self, s: &S, anchor: &MarkAnchor) -> Option<(Spot, String)> {
        let (state, found) = ((self.link.get)(s), self.found(s));
        Some(match anchor {
            MarkAnchor::Cell { row, column } => {
                let (line, column) = (*found.rows.get(row)?, *found.columns.get(column)?);
                (
                    Spot::Value { line, column },
                    format!("cell/{line}/{column}"),
                )
            }
            MarkAnchor::Item { kind, id } if kind == ROW => {
                let line = *found.rows.get(id)?;
                (Spot::Row { line }, format!("{ROW}/{line}"))
            }
            MarkAnchor::Item { kind, id } if kind == MEASURE => {
                let column = *found.columns.get(id)?;
                (
                    Spot::Value { line: 0, column },
                    format!("{MEASURE}/{column}"),
                )
            }
            MarkAnchor::Item { kind, id } if kind == COLUMN => {
                let nodes = state.across.nodes.iter().enumerate();
                let same =
                    |(_, node): &(usize, &usize)| state.identity(PivotAxis::Columns, **node) == *id;
                let (line, node) = nodes.into_iter().find(same)?;
                let depth = state.pivot().node(PivotAxis::Columns, *node)?.depth;
                let level = depth.saturating_sub(1);
                (
                    Spot::Column { level, line },
                    format!("{COLUMN}/{level}/{line}"),
                )
            }
            _ => return None,
        })
    }
}

impl<S: 'static, R: RowSource + 'static> MarkMap<S> for PivotMarks<S, R> {
    fn parts(&self, s: &S, shown: &MarkShown<'_>) -> Vec<MarkPart> {
        let state = (self.link.get)(s);
        let (grid, before) = (format!("{}/grid", state.key), format!("{}/", state.key));
        let parts = shown.keys_in(&grid).filter_map(|key| {
            let anchor = state.marked(key.strip_prefix(&before)?)?;
            Some(MarkPart::new(anchor, key))
        });
        parts.collect()
    }

    fn part(&self, s: &S, anchor: &MarkAnchor) -> Option<MarkPart> {
        let (_, key) = self.spot(s, anchor)?;
        let state = (self.link.get)(s);
        Some(MarkPart::new(
            anchor.clone(),
            format!("{}/{key}", state.key),
        ))
    }

    fn has(&self, s: &S, anchor: &MarkAnchor) -> Option<bool> {
        let found = self.found(s);
        match anchor {
            MarkAnchor::Cell { row, column } => {
                Some(found.all_rows.contains(row) && found.all_columns.contains(column))
            }
            MarkAnchor::Item { kind, id } if kind == ROW => Some(found.all_rows.contains(id)),
            MarkAnchor::Item { kind, id } if kind == MEASURE || kind == COLUMN => {
                Some(found.all_columns.contains(id))
            }
            _ => None,
        }
    }

    fn reveal(&self, s: &mut S, spot: &MarkSpot, tx: &mut Tx) -> bool {
        let Some((spot, _)) = self.spot(s, &spot.anchor) else {
            return false;
        };
        let state = (self.link.get_mut)(s);
        state.cursor = spot;
        reveal(state, self.sizes, tx);
        true
    }
}
