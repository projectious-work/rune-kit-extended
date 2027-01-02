//! The JSON of requests and answers.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Block, BlockRequest, CellChange, CellValue, Condition, ConditionGroup, Filter, FilterSpec,
    Join, RemoteRow,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    condition: Option<Group<'a>>,
    search: &'a str,
}

/// Tests joined by and (`all`) or by or (`any`).
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Group<'a> {
    All(Vec<Part<'a>>),
    Any(Vec<Part<'a>>),
}

#[derive(Serialize)]
#[serde(untagged)]
enum Part<'a> {
    Test(Test<'a>),
    Group(Group<'a>),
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
    IsNot(Vec<Value>),
    Contains(&'a str),
    NotContains(&'a str),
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
    let list = |all: &[CellValue]| all.iter().filter_map(|v| compared(kind, v)).collect();
    Ok(match &spec.filter {
        Filter::Is(all) => Rule::Is(list(all)),
        Filter::IsNot(all) => Rule::IsNot(list(all)),
        Filter::Contains(text) => Rule::Contains(text),
        Filter::NotContains(text) => Rule::NotContains(text),
        Filter::AtLeast(value) => limit(value, Rule::AtLeast),
        Filter::AtMost(value) => limit(value, Rule::AtMost),
        Filter::Missing => Rule::Missing(true),
        Filter::Present => Rule::Present(true),
        // A filter that is not known here must not count as one that lets everything pass.
        _ => {
            return Err(HttpError::Filter {
                column: spec.column.clone(),
            });
        }
    })
}

fn test<'a>(columns: &[(Id, Kind)], spec: &'a FilterSpec) -> Result<Test<'a>, HttpError> {
    Ok(Test {
        column: spec.column.as_str(),
        rule: rule(kind(columns, &spec.column)?, spec)?,
    })
}

/// The conditions of the group; nothing for a group without a test.
fn group<'a>(
    columns: &[(Id, Kind)],
    conditions: &'a ConditionGroup,
) -> Result<Option<Group<'a>>, HttpError> {
    let mut parts = Vec::new();
    for part in &conditions.parts {
        parts.extend(match part {
            Condition::Test(spec) => Some(Part::Test(test(columns, spec)?)),
            Condition::Group(inner) => group(columns, inner)?.map(Part::Group),
        });
    }
    Ok(match conditions.join {
        _ if parts.is_empty() => None,
        Join::All => Some(Group::All(parts)),
        Join::Any => Some(Group::Any(parts)),
    })
}

pub(crate) fn read(columns: &[(Id, Kind)], request: &BlockRequest) -> Result<String, HttpError> {
    let query = &request.query;
    if query.condition.check().is_err() {
        return Err(HttpError::TooLarge { limit: "condition" });
    }
    let mut size = 0;
    for spec in query.filters.iter().chain(query.condition.tests()) {
        size += match &spec.filter {
            Filter::Is(all) | Filter::IsNot(all) => all.len(),
            _ => 1,
        };
        if size > MOST_VALUES {
            return Err(HttpError::TooLarge { limit: "values" });
        }
    }
    let filters = query.filters.iter().map(|spec| test(columns, spec));
    let filters = filters.collect::<Result<_, _>>()?;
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
        condition: group(columns, &query.condition)?,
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
