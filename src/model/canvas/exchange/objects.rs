//! Objects that Excalidraw does not know, as values beside what stands in for them.
//!
//! What is written takes each type apart by name, so that a new field cannot be forgotten here.

use serde_json::{Map, Value, json};

use super::colors;
use super::write::number;
use crate::model::canvas::{
    CanvasFont, Card, Layout, Mind, MindFlow, Note, Object, Records, Slot, Table, Tag, TextAlign,
    Topic, Words,
};

/// The most letters that stand in for an object.
const SHOWN: usize = 2_000;
/// The deepest topic of a mind map that is read.
const DEEP: usize = 200;

/// The text that Excalidraw shows for an object. That of a note can be changed there.
pub(super) fn summary(object: &Object) -> Option<Words> {
    let (text, align) = match object {
        Object::Note(note) => (note.text.clone(), TextAlign::Center),
        Object::Card(card) => (format!("{}\n{}", card.title, card.text), TextAlign::Left),
        Object::Table(table) => {
            let rows: Vec<String> = table.rows.iter().map(|row| row.join(" | ")).collect();
            (rows.join("\n"), TextAlign::Left)
        }
        Object::Records(records) => (records.title.clone(), TextAlign::Center),
        Object::Mind(mind) => (outline(mind), TextAlign::Left),
        Object::Slot(slot) => (slot.name.clone(), TextAlign::Center),
    };
    let text = if matches!(object, Object::Note(_)) {
        text
    } else {
        text.trim().chars().take(SHOWN).collect()
    };
    (!text.is_empty()).then(|| Words {
        size: 16.0,
        font: CanvasFont::Plain,
        align,
        ..Words::new(text)
    })
}

/// Goes through topics from top to bottom, without calling itself, as they can be deep.
fn topics(mind: &Mind) -> impl Iterator<Item = (usize, &Topic)> {
    let mut open = vec![(0, &mind.root)];
    std::iter::from_fn(move || {
        let (depth, topic) = open.pop()?;
        open.extend(topic.topics.iter().rev().map(|t| (depth + 1, t)));
        Some((depth, topic))
    })
}

fn outline(mind: &Mind) -> String {
    let line = |(depth, topic): (usize, &Topic)| format!("{}{}\n", "  ".repeat(depth), topic.text);
    topics(mind).take(SHOWN).map(line).collect()
}

fn tags(tags: &[Tag]) -> Value {
    let tag = |tag: &Tag| {
        let Tag { name, color } = tag;
        json!({ "name": name, "color": colors::own(*color) })
    };
    tags.iter().map(tag).collect()
}

pub(super) fn write(object: &Object) -> Value {
    match object {
        // Its text is the label, which can be changed elsewhere.
        Object::Note(Note {
            text: _,
            tags: own,
            author,
        }) => json!({ "kind": "note", "tags": tags(own), "author": author }),
        Object::Card(Card {
            title,
            text,
            tags: own,
            person,
        }) => json!({
            "kind": "card",
            "title": title,
            "text": text,
            "tags": tags(own),
            "person": person,
        }),
        Object::Table(Table { columns, rows }) => {
            let columns: Vec<Value> = columns.iter().map(|w| number(*w)).collect();
            json!({ "kind": "table", "columns": columns, "rows": rows })
        }
        Object::Records(Records { title, layout }) => {
            let layout = match layout {
                Layout::Table => "table",
                Layout::Columns => "columns",
                Layout::Timeline => "timeline",
            };
            json!({ "kind": "records", "title": title, "layout": layout })
        }
        Object::Mind(mind) => {
            // A flat list, because a reader of JSON takes only so many levels.
            let topic = |(depth, topic): (usize, &Topic)| {
                let Topic {
                    text,
                    topics: _,
                    folded,
                    color,
                    left,
                } = topic;
                json!({
                    "depth": depth,
                    "text": text,
                    "folded": folded,
                    "color": color.map(colors::own),
                    "left": left,
                })
            };
            let flow = match mind.flow {
                MindFlow::Right => "right",
                MindFlow::Both => "both",
                MindFlow::Down => "down",
            };
            let all: Vec<Value> = topics(mind).map(topic).collect();
            json!({ "kind": "mind", "flow": flow, "topics": all })
        }
        Object::Slot(Slot { kind, data, name }) => {
            json!({ "kind": "slot", "view": kind, "data": data, "name": name })
        }
    }
}

fn text(value: &Map<String, Value>, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

fn read_tags(value: &Map<String, Value>) -> Option<Vec<Tag>> {
    let tag = |tag: &Value| {
        let tag = tag.as_object()?;
        Some(Tag {
            name: text(tag, "name")?,
            color: colors::from_own(tag.get("color")?.as_str()?)?,
        })
    };
    value.get("tags")?.as_array()?.iter().map(tag).collect()
}

/// The object, unless its values are broken. The canvas checks its limits.
pub(super) fn read(value: &Value) -> Option<Object> {
    let value = value.as_object()?;
    Some(match value.get("kind")?.as_str()? {
        "note" => Object::Note(Note {
            text: String::new(),
            tags: read_tags(value)?,
            author: text(value, "author"),
        }),
        "card" => Object::Card(Card {
            title: text(value, "title")?,
            text: text(value, "text")?,
            tags: read_tags(value)?,
            person: text(value, "person"),
        }),
        "table" => Object::Table(read_table(value)?),
        "records" => Object::Records(Records {
            title: text(value, "title")?,
            layout: match value.get("layout")?.as_str()? {
                "columns" => Layout::Columns,
                "timeline" => Layout::Timeline,
                _ => Layout::Table,
            },
        }),
        "mind" => Object::Mind(Mind {
            root: read_topics(value.get("topics")?.as_array()?)?,
            flow: match value.get("flow").and_then(Value::as_str) {
                Some("right") => MindFlow::Right,
                Some("down") => MindFlow::Down,
                _ => MindFlow::default(),
            },
        }),
        "slot" => Object::Slot(Slot {
            kind: text(value, "view")?,
            data: text(value, "data")?,
            name: text(value, "name")?,
        }),
        _ => return None,
    })
}

fn read_table(value: &Map<String, Value>) -> Option<Table> {
    let columns = value.get("columns")?.as_array()?.iter();
    let columns: Option<Vec<f32>> = columns.map(|w| Some(w.as_f64()? as f32)).collect();
    let columns = columns?;
    let cell = |cell: &Value| Some(cell.as_str()?.to_owned());
    let row = |row: &Value| {
        let row: Option<Vec<String>> = row.as_array()?.iter().map(cell).collect();
        row.filter(|row| row.len() == columns.len())
    };
    let rows: Option<Vec<Vec<String>>> = value.get("rows")?.as_array()?.iter().map(row).collect();
    let good = |w: &f32| w.is_finite() && *w >= 0.0;
    let rows = rows.filter(|_| columns.iter().all(good))?;
    Some(Table { columns, rows })
}

fn read_topics(all: &[Value]) -> Option<Topic> {
    // The topics from the root down to the one that was read last.
    let mut open: Vec<Topic> = Vec::new();
    let close = |open: &mut Vec<Topic>, depth: usize| {
        while open.len() > depth.max(1) {
            if let (Some(done), Some(above)) = (open.pop(), open.last_mut()) {
                above.topics.push(done);
            }
        }
    };
    for value in all {
        let value = value.as_object()?;
        let depth = usize::try_from(value.get("depth")?.as_u64()?).ok()?;
        // The first one is the root, and the only one at its level.
        if depth > DEEP || (depth == 0) != open.is_empty() {
            return None;
        }
        close(&mut open, depth);
        if depth > open.len() {
            return None;
        }
        open.push(Topic {
            text: text(value, "text")?,
            topics: Vec::new(),
            folded: value.get("folded")?.as_bool()?,
            color: (value.get("color").and_then(Value::as_str)).and_then(colors::from_own),
            left: value.get("left").and_then(Value::as_bool),
        });
    }
    close(&mut open, 1);
    open.pop()
}
