//! Lists of records in files: fields, records, and what shows of them.

use serde_json::{Map, Value, json};

use super::colors;
use super::objects::{read_task, task};
use super::write::number;
use crate::model::base::Id;
use crate::model::canvas::{
    CanvasColor, FieldKind, FilterTest, Layout, Record, RecordChoice, RecordField, RecordFilter,
    RecordSort, RecordValue, Records, TimeScale,
};

/// The most records in what stands in for a list.
const LINES: usize = 100;
/// The most values that a filter lets pass: one for each record, and no value.
const PASSING: usize = 5_001;

const LAYOUTS: [(&str, Layout); 3] = [
    ("table", Layout::Table),
    ("columns", Layout::Columns),
    ("timeline", Layout::Timeline),
];
const SCALES: [(&str, TimeScale); 3] = [
    ("days", TimeScale::Days),
    ("weeks", TimeScale::Weeks),
    ("months", TimeScale::Months),
];

type Fields = Map<String, Value>;

fn name<T: PartialEq + Copy>(all: &[(&'static str, T)], value: T) -> &'static str {
    let found = all.iter().find(|(_, one)| *one == value);
    found.map_or("", |(name, _)| *name)
}

fn named<T: Copy>(all: &[(&'static str, T)], value: Option<&Value>) -> Option<T> {
    let text = value?.as_str()?;
    all.iter().find(|(name, _)| *name == text).map(|one| one.1)
}

/// The title and the records with their values between bars, for those who cannot see the list.
pub(super) fn summary(list: &Records) -> String {
    let line = |record: &Record| {
        let own = |field: &RecordField| match record.values.get(&field.id) {
            Some(value) => field.write(value, '.'),
            None => String::new(),
        };
        list.fields()
            .iter()
            .map(own)
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let lines = list.records().iter().take(LINES).map(line);
    let all: Vec<String> = std::iter::once(list.title.clone()).chain(lines).collect();
    all.join("\n")
}

fn value(value: &RecordValue) -> Value {
    match value {
        RecordValue::Text(text) => json!({ "text": text }),
        // As a text, because readers of JSON may round the last place.
        RecordValue::Number(number) => json!({ "number": number.to_string() }),
        RecordValue::Date(day) => json!({ "date": day }),
        RecordValue::Choice(id) => json!({ "choice": id.as_str() }),
        RecordValue::Person(name) => json!({ "person": name }),
        RecordValue::Check(yes) => json!({ "check": yes }),
        RecordValue::Tasks(tasks) => {
            json!({ "tasks": tasks.iter().map(task).collect::<Vec<_>>() })
        }
    }
}

fn read_value(value: &Value) -> Option<RecordValue> {
    let (kind, own) = value.as_object()?.iter().next()?;
    let text = || own.as_str().map(str::to_owned);
    Some(match kind.as_str() {
        "text" => RecordValue::Text(text()?),
        "number" => {
            let number: f64 = own.as_str()?.parse().ok()?;
            RecordValue::Number(Some(number).filter(|number| number.is_finite())?)
        }
        "date" => RecordValue::Date(own.as_i64()?),
        "choice" => RecordValue::Choice(Id::new(text()?)),
        "person" => RecordValue::Person(text()?),
        "check" => RecordValue::Check(own.as_bool()?),
        "tasks" => {
            let tasks = own.as_array()?.iter();
            let tasks = tasks.map(|task| read_task(task.as_object()?));
            RecordValue::Tasks(tasks.collect::<Option<_>>()?)
        }
        _ => return None,
    })
}

fn field(field: &RecordField) -> Value {
    let RecordField {
        id,
        name,
        kind,
        width,
    } = field;
    let mut out = json!({
        "id": id.as_str(),
        "name": name,
        "width": number(*width),
    });
    out["kind"] = match kind {
        FieldKind::Text => "text",
        FieldKind::Number => "number",
        FieldKind::Date => "date",
        FieldKind::Choice(_) => "choice",
        FieldKind::Person => "person",
        FieldKind::Check => "check",
        FieldKind::Tasks => "tasks",
    }
    .into();
    if let FieldKind::Choice(choices) = kind {
        let choice = |choice: &RecordChoice| {
            let RecordChoice {
                id,
                name,
                color,
                limit,
                rule,
            } = choice;
            let color = colors::own(CanvasColor::Named(*color));
            json!({
                "id": id.as_str(),
                "name": name,
                "color": color,
                "limit": limit,
                "rule": rule,
            })
        };
        out["choices"] = choices.iter().map(choice).collect();
    }
    out
}

fn text(value: &Value, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

fn read_field(value: &Value) -> Option<RecordField> {
    let choice = |choice: &Value| {
        let color = colors::from_own(choice.get("color")?.as_str()?)?;
        let CanvasColor::Named(color) = color else {
            return None;
        };
        Some(RecordChoice {
            id: Id::new(text(choice, "id")?),
            name: text(choice, "name")?,
            color,
            // Files from before columns had limits and rules do without.
            limit: match choice.get("limit") {
                None | Some(Value::Null) => None,
                Some(limit) => Some(u32::try_from(limit.as_u64()?).ok()?),
            },
            rule: match choice.get("rule") {
                None => String::new(),
                Some(rule) => rule.as_str()?.to_owned(),
            },
        })
    };
    let kind = match value.get("kind")?.as_str()? {
        "text" => FieldKind::Text,
        "number" => FieldKind::Number,
        "date" => FieldKind::Date,
        "choice" => {
            let choices = value.get("choices")?.as_array()?;
            FieldKind::Choice(choices.iter().map(choice).collect::<Option<_>>()?)
        }
        "person" => FieldKind::Person,
        "check" => FieldKind::Check,
        "tasks" => FieldKind::Tasks,
        _ => return None,
    };
    Some(RecordField {
        id: Id::new(text(value, "id")?),
        name: text(value, "name")?,
        kind,
        width: value.get("width")?.as_f64()? as f32,
    })
}

fn filter(filter: &RecordFilter) -> Value {
    let RecordFilter { field, test } = filter;
    let maybe = |one: &Option<RecordValue>| one.as_ref().map(value);
    let field = field.as_str();
    match test {
        FilterTest::Contains(text) => json!({ "field": field, "contains": text }),
        FilterTest::OneOf(all) => {
            let all: Vec<_> = all.iter().map(maybe).collect();
            json!({ "field": field, "one": all })
        }
        FilterTest::Between(edges) => {
            let edges: Vec<_> = edges.iter().map(maybe).collect();
            json!({ "field": field, "between": edges })
        }
    }
}

fn read_filter(value: &Value) -> Option<RecordFilter> {
    let maybe = |one: &Value| match one {
        Value::Null => Some(None),
        one => read_value(one).map(Some),
    };
    let test = if let Some(text) = value.get("contains") {
        FilterTest::Contains(text.as_str()?.to_owned())
    } else if let Some(all) = value.get("one") {
        let all = all.as_array().filter(|all| all.len() <= PASSING)?;
        FilterTest::OneOf(all.iter().map(maybe).collect::<Option<_>>()?)
    } else {
        let [low, high] = value.get("between")?.as_array()?.as_slice() else {
            return None;
        };
        FilterTest::Between([maybe(low)?, maybe(high)?])
    };
    Some(RecordFilter {
        field: Id::new(text(value, "field")?),
        test,
    })
}

pub(super) fn write(list: &Records) -> Value {
    let id = |id: &Option<Id>| id.as_ref().map(|id| id.as_str().to_owned());
    let record = |record: &Record| {
        let Record { id, values } = record;
        let values = values.iter();
        let values: Fields = values
            .map(|(field, own)| (field.as_str().to_owned(), value(own)))
            .collect();
        json!({ "id": id.as_str(), "values": values })
    };
    let sort = |sort: &RecordSort| {
        let RecordSort { field, falling } = sort;
        json!({ "field": field.as_str(), "falling": falling })
    };
    json!({
        "kind": "records",
        "title": list.title,
        "layout": name(&LAYOUTS, list.layout),
        "scale": name(&SCALES, list.scale),
        "columns": id(&list.columns),
        "sections": id(&list.sections),
        "estimate": id(&list.estimate),
        "span": list.span.each_ref().map(id),
        "sorts": list.sorts.iter().map(sort).collect::<Vec<_>>(),
        "filters": list.filters.iter().map(filter).collect::<Vec<_>>(),
        "fields": list.fields().iter().map(field).collect::<Vec<_>>(),
        "records": list.records().iter().map(record).collect::<Vec<_>>(),
    })
}

fn all<T>(value: &Fields, name: &str, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    value.get(name)?.as_array()?.iter().map(read).collect()
}

/// The list, unless a value is broken or beyond the limits of a list.
pub(super) fn read(value: &Fields) -> Option<Records> {
    let id = |value: &Value| match value {
        Value::Null => Some(None),
        value => value.as_str().map(|id| Some(Id::new(id))),
    };
    let record = |value: &Value| {
        let values = value.get("values")?.as_object()?.iter();
        let values = values.map(|(field, own)| Some((Id::new(field.as_str()), read_value(own)?)));
        Some(Record {
            id: Id::new(text(value, "id")?),
            values: values.collect::<Option<_>>()?,
        })
    };
    let sort = |value: &Value| {
        Some(RecordSort {
            field: Id::new(text(value, "field")?),
            falling: value.get("falling")?.as_bool()?,
        })
    };
    let mut list = Records::default();
    list.title = value.get("title")?.as_str()?.to_owned();
    list.layout = named(&LAYOUTS, value.get("layout"))?;
    list.scale = named(&SCALES, value.get("scale"))?;
    list.columns = id(value.get("columns")?)?;
    list.sections = id(value.get("sections")?)?;
    list.estimate = value.get("estimate").map_or(Some(None), id)?;
    list.span = all(value, "span", id)?.try_into().ok()?;
    list.sorts = all(value, "sorts", sort)?;
    list.filters = all(value, "filters", read_filter)?;
    let fields = all(value, "fields", read_field)?;
    let records = all(value, "records", record)?;
    list.with_parts(fields, records).ok()
}
