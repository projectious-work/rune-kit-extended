//! The JSON of requests and answers.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Block, BlockRequest, CellChange, CellValue, Filter, FilterSpec, RemoteRow,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::value::{compared, read as read_value, write as write_value};
use crate::{HttpError, Kind, MOST_VALUES};

/// The version of the requests that this release sends.
const VERSION: u32 = 1;

#[derive(Serialize)]
struct Request<'a> {
    version: u32,
    #[serde(flatten)]
    task: Task<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Task<'a> {
    Read(Read<'a>),
    Write(Vec<Change<'a>>),
}

#[derive(Serialize)]
struct Read<'a> {
    columns: Vec<&'a str>,
    first: usize,
    count: usize,
    sort: Vec<Sort<'a>>,
    filters: Vec<Test<'a>>,
    search: &'a str,
}

#[derive(Serialize)]
struct Sort<'a> {
    column: &'a str,
    descending: bool,
}

#[derive(Serialize)]
struct Test<'a> {
    column: &'a str,
    #[serde(flatten)]
    rule: Rule<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Rule<'a> {
    Is(Vec<Value>),
    Contains(&'a str),
    AtLeast(Value),
    AtMost(Value),
    Missing(bool),
    Present(bool),
}

#[derive(Serialize)]
struct Change<'a> {
    row: &'a str,
    column: &'a str,
    before: Value,
    after: Value,
}

#[derive(Deserialize)]
struct Answer {
    rows: Vec<Row>,
    total: Option<usize>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    values: Vec<Value>,
}

fn kind(columns: &[(Id, Kind)], id: &Id) -> Result<Kind, HttpError> {
    let found = columns.iter().find(|(have, _)| have == id);
    let unknown = || HttpError::Column { column: id.clone() };
    found.map(|(_, kind)| *kind).ok_or_else(unknown)
}

fn text(task: Task<'_>) -> Result<String, HttpError> {
    let request = Request {
        version: VERSION,
        task,
    };
    serde_json::to_string(&request).map_err(|_| HttpError::Answer)
}

/// A limit of another kind than the column lets no value pass, as in the grid: `is` nothing.
fn rule<'a>(kind: Kind, spec: &'a FilterSpec) -> Result<Rule<'a>, HttpError> {
    let limit = |value: &CellValue, rule: fn(Value) -> Rule<'a>| match compared(kind, value) {
        Some(value) if !value.is_null() => rule(value),
        _ => Rule::Is(Vec::new()),
    };
    Ok(match &spec.filter {
        Filter::Is(all) => Rule::Is(all.iter().filter_map(|v| compared(kind, v)).collect()),
        Filter::Contains(text) => Rule::Contains(text),
        Filter::AtLeast(value) => limit(value, Rule::AtLeast),
        Filter::AtMost(value) => limit(value, Rule::AtMost),
        Filter::Missing => Rule::Missing(true),
        Filter::Present => Rule::Present(true),
        Filter::Custom(..) => {
            return Err(HttpError::Filter {
                column: spec.column.clone(),
            });
        }
    })
}

pub(crate) fn read(columns: &[(Id, Kind)], request: &BlockRequest) -> Result<String, HttpError> {
    let query = &request.query;
    let mut filters = Vec::new();
    let mut size = 0;
    for spec in &query.filters {
        size += match &spec.filter {
            Filter::Is(all) => all.len(),
            _ => 1,
        };
        if size > MOST_VALUES {
            return Err(HttpError::TooLarge { limit: "values" });
        }
        filters.push(Test {
            column: spec.column.as_str(),
            rule: rule(kind(columns, &spec.column)?, spec)?,
        });
    }
    let mut sort = Vec::new();
    for spec in &query.sort {
        kind(columns, &spec.column)?;
        sort.push(Sort {
            column: spec.column.as_str(),
            descending: spec.descending,
        });
    }
    text(Task::Read(Read {
        columns: columns.iter().map(|(id, _)| id.as_str()).collect(),
        first: request.first,
        count: request.count,
        sort,
        filters,
        search: &query.search,
    }))
}

pub(crate) fn write(columns: &[(Id, Kind)], changes: &[CellChange]) -> Result<String, HttpError> {
    if changes.len() > MOST_VALUES {
        return Err(HttpError::TooLarge { limit: "changes" });
    }
    let mut out = Vec::with_capacity(changes.len());
    for change in changes {
        let kind = kind(columns, &change.column)?;
        let value = |value| {
            write_value(kind, value).ok_or_else(|| HttpError::Value {
                column: change.column.clone(),
            })
        };
        out.push(Change {
            row: change.row.as_str(),
            column: change.column.as_str(),
            before: value(&change.before)?,
            after: value(&change.after)?,
        });
    }
    text(Task::Write(out))
}

pub(crate) fn block(
    columns: &[(Id, Kind)],
    answer: &[u8],
    count: usize,
) -> Result<Block, HttpError> {
    let answer: Answer = serde_json::from_slice(answer).map_err(|_| HttpError::Answer)?;
    if answer.rows.len() > count {
        return Err(HttpError::TooLarge { limit: "rows" });
    }
    let mut rows = Vec::with_capacity(answer.rows.len());
    for (at, row) in answer.rows.into_iter().enumerate() {
        if row.values.len() != columns.len() {
            return Err(HttpError::Answer);
        }
        let mut values = Vec::with_capacity(columns.len());
        for ((id, kind), value) in columns.iter().zip(row.values) {
            values.push(read_value(*kind, value).ok_or_else(|| HttpError::Cell {
                row: at,
                column: id.clone(),
            })?);
        }
        rows.push(RemoteRow {
            id: Id::new(row.id),
            values,
        });
    }
    Ok(Block {
        rows,
        total: answer.total,
    })
}
