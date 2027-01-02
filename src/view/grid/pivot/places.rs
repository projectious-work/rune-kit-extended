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

/// A cell or a header by what it stands for: the members of its row and of its column and the measure.
/// Where another arrangement of the fields has no such value, there is no such place.
pub(in crate::view) enum PivotPlace {
    Cell {
        row: Id,
        column: Id,
    },
    Row(Id),
    Column(Id),
    /// The title of a measure below a member of the columns.
    Measure(Id),
}

/// The cells and headers of a pivot by what they stand for.
pub(in crate::view) struct PivotPlaces<S, R> {
    link: Link<S, R>,
    sizes: Sizes,
    /// The lines and the columns of values by what they stand for, once a place is asked for that the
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
    fn standing(&self, part: &str) -> Option<PivotPlace> {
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
            ("cell", Some(Ok(second))) => PivotPlace::Cell {
                row: row(first)?,
                column: column(second)?,
            },
            ("row", None) => PivotPlace::Row(row(first)?),
            ("measure", None) => PivotPlace::Measure(column(first)?),
            ("column", Some(Ok(line))) => {
                let node = *self.across.nodes.get(line)?;
                PivotPlace::Column(self.identity(PivotAxis::Columns, node))
            }
            _ => return None,
        })
    }
}

impl<S: 'static, R: RowSource + 'static> PivotPlaces<S, R> {
    /// For this pivot.
    pub(in crate::view) fn new(pivot: &PivotView<S, R>, kit: &Kit) -> PivotPlaces<S, R> {
        PivotPlaces {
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
    fn spot(&self, s: &S, place: &PivotPlace) -> Option<(Spot, String)> {
        let (state, found) = ((self.link.get)(s), self.found(s));
        Some(match place {
            PivotPlace::Cell { row, column } => {
                let (line, column) = (*found.rows.get(row)?, *found.columns.get(column)?);
                (
                    Spot::Value { line, column },
                    format!("cell/{line}/{column}"),
                )
            }
            PivotPlace::Row(id) => {
                let line = *found.rows.get(id)?;
                (Spot::Row { line }, format!("row/{line}"))
            }
            PivotPlace::Measure(id) => {
                let column = *found.columns.get(id)?;
                (Spot::Value { line: 0, column }, format!("measure/{column}"))
            }
            PivotPlace::Column(id) => {
                let nodes = state.across.nodes.iter().enumerate();
                let same =
                    |(_, node): &(usize, &usize)| state.identity(PivotAxis::Columns, **node) == *id;
                let (line, node) = nodes.into_iter().find(same)?;
                let depth = state.pivot().node(PivotAxis::Columns, *node)?.depth;
                let level = depth.saturating_sub(1);
                (
                    Spot::Column { level, line },
                    format!("column/{level}/{line}"),
                )
            }
        })
    }

    /// The key of the table.
    pub(in crate::view) fn key(&self, s: &S) -> String {
        format!("{}/grid", (self.link.get)(s).key)
    }

    /// What the element with this key stands for.
    pub(in crate::view) fn at(&self, s: &S, key: &str) -> Option<PivotPlace> {
        let state = (self.link.get)(s);
        let part = key.strip_prefix(&state.key)?.strip_prefix('/')?;
        state.standing(part)
    }

    /// The key of a place, if it is not folded away.
    pub(in crate::view) fn key_of(&self, s: &S, place: &PivotPlace) -> Option<String> {
        let (_, part) = self.spot(s, place)?;
        Some(format!("{}/{part}", (self.link.get)(s).key))
    }

    /// Whether there is such a place, also one that is folded away.
    pub(in crate::view) fn has(&self, s: &S, place: &PivotPlace) -> bool {
        let found = self.found(s);
        match place {
            PivotPlace::Cell { row, column } => {
                found.all_rows.contains(row) && found.all_columns.contains(column)
            }
            PivotPlace::Row(id) => found.all_rows.contains(id),
            PivotPlace::Column(id) | PivotPlace::Measure(id) => found.all_columns.contains(id),
        }
    }

    /// Moves the cursor to a place and brings it into view. `false` if it is folded away.
    pub(in crate::view) fn show(&self, s: &mut S, place: &PivotPlace, tx: &mut Tx) -> bool {
        let Some((spot, _)) = self.spot(s, place) else {
            return false;
        };
        let state = (self.link.get_mut)(s);
        state.cursor = spot;
        reveal(state, self.sizes, tx);
        true
    }
}
