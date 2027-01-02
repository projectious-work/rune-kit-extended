//! The statements. Only names of the [`Table`] and words written here get into their text.

use std::fmt::Write as _;

use rune_kit_extended::model::grid::{
    CellChange, CellValue, Condition, ConditionGroup, Filter, FilterSpec, Join, Query,
};
use rusqlite::types::Value;

use crate::functions::{collation, number};
use crate::table::{Column, Table};
use crate::{Kind, SqliteError, value};

/// The most values of all filters of a request.
const MOST_VALUES: usize = 10_000;

fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

impl Column {
    /// The column of the table `t`. Without a table SQLite takes a quoted name that does not exist for
    /// a text.
    fn cell(&self) -> String {
        format!("t.{}", quoted(&self.name))
    }

    /// The expression that is read and compared.
    fn shown(&self) -> String {
        let cell = self.cell();
        match self.kind {
            Kind::Decimal => format!("CAST({cell} AS TEXT)"),
            Kind::InstantSeconds => {
                format!("CASE typeof({cell}) WHEN 'integer' THEN {cell} * 1000 ELSE {cell} END")
            }
            _ => cell,
        }
    }
}

/// `SELECT key, columns FROM table`.
fn select(table: &Table) -> String {
    let mut out = format!("SELECT t.{}", quoted(&table.key));
    for column in &table.columns {
        out.push_str(", ");
        out.push_str(&column.shown());
    }
    out.push_str(&from(table));
    out
}

fn from(table: &Table) -> String {
    format!(" FROM {} AS t", quoted(&table.name))
}

/// A statement that fails if the table or a column does not exist.
pub(crate) fn probe(table: &Table) -> String {
    select(table) + " LIMIT 0"
}

/// The statements of a request.
pub(crate) struct Read {
    pub(crate) count: String,
    /// Takes the number of rows and the first row after `values`.
    pub(crate) rows: String,
    pub(crate) values: Vec<Value>,
}

impl Read {
    pub(crate) fn of(table: &Table, query: &Query) -> Result<Read, SqliteError> {
        let mut values = Vec::new();
        let mut tests = Vec::new();
        for filter in &query.filters {
            tests.push(condition(table, filter, &mut values)?);
        }
        if query.condition.check().is_err() {
            return Err(SqliteError::TooLarge { limit: "condition" });
        }
        tests.extend(joined(table, &query.condition, &mut values)?);
        if !query.search.is_empty() {
            let place = bind(&mut values, Value::Text(query.search.to_lowercase()));
            let columns = table.columns.iter().map(|c| contains(c, &place));
            let any = columns.collect::<Vec<_>>().join(" OR ");
            tests.push(if any.is_empty() { "0".into() } else { any });
        }
        if values.len() > MOST_VALUES {
            return Err(SqliteError::TooLarge { limit: "values" });
        }
        let mut wheres = String::new();
        for (at, test) in tests.iter().enumerate() {
            let word = if at == 0 { "WHERE" } else { "AND" };
            let _ = write!(wheres, " {word} ({test})");
        }
        let mut order = String::from(" ORDER BY ");
        for sort in &query.sort {
            let column = table.find(&sort.column)?;
            let shown = column.shown();
            let way = if sort.descending { "DESC" } else { "ASC" };
            let rule = collation(column.kind);
            let _ = write!(order, "{shown} IS NULL, {shown} COLLATE {rule} {way}, ");
        }
        // Without a last word of the key, rows with equal values could change places between blocks.
        let _ = write!(order, "t.{} COLLATE BINARY", quoted(&table.key));
        Ok(Read {
            count: format!("SELECT COUNT(*){}{wheres}", from(table)),
            rows: format!("{}{wheres}{order} LIMIT ? OFFSET ?", select(table)),
            values,
        })
    }
}

/// Adds a parameter and gives its place in the statement.
fn bind(values: &mut Vec<Value>, value: Value) -> String {
    values.push(value);
    format!("?{}", values.len())
}

fn contains(column: &Column, place: &str) -> String {
    let kind = number(column.kind);
    format!("rke_contains({kind}, {}, {place})", column.shown())
}

/// The conditions of the group; nothing for a group without a test.
fn joined(
    table: &Table,
    group: &ConditionGroup,
    values: &mut Vec<Value>,
) -> Result<Option<String>, SqliteError> {
    let mut parts = Vec::new();
    for part in &group.parts {
        let part = match part {
            Condition::Test(test) => Some(condition(table, test, values)?),
            Condition::Group(group) => joined(table, group, values)?,
        };
        parts.extend(part.map(|part| format!("({part})")));
    }
    let word = match group.join {
        Join::All => " AND ",
        Join::Any => " OR ",
    };
    Ok((!parts.is_empty()).then(|| parts.join(word)))
}

/// How many values the filter lists.
fn listed(filter: &Filter) -> usize {
    match filter {
        Filter::Is(all) | Filter::IsNot(all) => all.len(),
        _ => 0,
    }
}

fn condition(
    table: &Table,
    spec: &FilterSpec,
    values: &mut Vec<Value>,
) -> Result<String, SqliteError> {
    let column = table.find(&spec.column)?;
    let shown = column.shown();
    if values.len() + listed(&spec.filter) > MOST_VALUES {
        return Err(SqliteError::TooLarge { limit: "values" });
    }
    // A test of a cell without a value is NULL in SQL, and its opposite is true in the grid.
    let opposite = |test: String| format!("NOT COALESCE({test}, 0)");
    Ok(match &spec.filter {
        Filter::Missing => format!("{shown} IS NULL"),
        Filter::Present => format!("{shown} IS NOT NULL"),
        Filter::Contains(text) => {
            let place = bind(values, Value::Text(text.to_lowercase()));
            contains(column, &place)
        }
        Filter::NotContains(text) => {
            let place = bind(values, Value::Text(text.to_lowercase()));
            opposite(contains(column, &place))
        }
        Filter::Is(all) => one_of(column, all, values),
        Filter::IsNot(all) => opposite(one_of(column, all, values)),
        Filter::AtLeast(limit) => bounded(column, ">=", limit, values),
        Filter::AtMost(limit) => bounded(column, "<=", limit, values),
        // A filter that is not known here must not count as one that lets everything pass.
        _ => {
            return Err(SqliteError::Filter {
                column: spec.column.clone(),
            });
        }
    })
}

/// The expression and its collation for a comparison with `value`; `None` if they have no order. A
/// column of whole numbers is compared with a decimal number as one.
fn operand(column: &Column, value: &CellValue) -> Option<(String, &'static str, Value)> {
    let shown = column.shown();
    if column.kind == Kind::Integer && matches!(value, CellValue::Decimal(_)) {
        let value = Value::Text(value.to_string());
        return Some((format!("CAST({shown} AS TEXT)"), "rke_decimal", value));
    }
    let bound = value::compared(column.kind, value)?;
    Some((shown, collation(column.kind), bound))
}

fn bounded(column: &Column, sign: &str, limit: &CellValue, values: &mut Vec<Value>) -> String {
    match operand(column, limit) {
        Some((shown, rule, value)) if value != Value::Null => {
            let place = bind(values, value);
            format!("{shown} COLLATE {rule} {sign} {place}")
        }
        _ => "0".into(),
    }
}

fn one_of(column: &Column, all: &[CellValue], values: &mut Vec<Value>) -> String {
    let mut tests = Vec::new();
    if all.contains(&CellValue::Missing) {
        tests.push(format!("{} IS NULL", column.shown()));
    }
    // At most two lists: the numbers of a column of whole numbers can be decimal ones.
    let mut lists: Vec<(String, Vec<String>)> = Vec::new();
    for value in all.iter().filter(|v| !v.is_missing()) {
        let Some((shown, rule, bound)) = operand(column, value) else {
            continue;
        };
        let left = format!("{shown} COLLATE {rule}");
        let place = bind(values, bound);
        match lists.iter_mut().find(|(have, _)| *have == left) {
            Some((_, places)) => places.push(place),
            None => lists.push((left, vec![place])),
        }
    }
    for (left, places) in lists {
        tests.push(format!("{left} IN ({})", places.join(", ")));
    }
    if tests.is_empty() {
        return "0".into();
    }
    tests.join(" OR ")
}

/// The statement of a change.
pub(crate) struct Update {
    pub(crate) text: String,
    pub(crate) values: Vec<Value>,
}

/// Changes the cell only if it still has the value that the user saw.
pub(crate) fn update(table: &Table, change: &CellChange) -> Result<Update, SqliteError> {
    let column = table.find(&change.column)?;
    let wrong = || SqliteError::Value {
        column: change.column.clone(),
    };
    let after = value::stored(column.kind, &change.after).ok_or_else(wrong)?;
    // A cell that does not fit its column was shown as it is stored.
    let seen = value::compared(column.kind, &change.before).or_else(|| match &change.before {
        CellValue::Integer(v) => Some(Value::Integer(*v)),
        CellValue::Float(v) => Some(Value::Real(v.get())),
        CellValue::Text(v) => Some(Value::Text(v.clone())),
        _ => None,
    });
    let text = format!(
        "UPDATE {} AS t SET {} = ?1 WHERE t.{} IN (?2, ?4) AND {} COLLATE {} IS ?3",
        quoted(&table.name),
        quoted(&column.name),
        quoted(&table.key),
        column.shown(),
        collation(column.kind),
    );
    // The identity does not say how the key is stored. Where the column has no type, SQLite does not
    // take the text 1 for the number 1.
    let row = change.row.as_str();
    let key = Value::Text(row.to_owned());
    let number = row.parse().ok().filter(|n: &i64| n.to_string() == row);
    let number = number.map_or_else(|| key.clone(), Value::Integer);
    Ok(Update {
        text,
        values: vec![after, key, seen.ok_or_else(wrong)?, number],
    })
}
