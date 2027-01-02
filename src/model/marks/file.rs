//! Marks as text in JSON, for a file, a database or the network.

use serde_json::{Map, Value, json};

use super::{Mark, MarkAnchor, MarkBook, MarkKind, MarkNote, MarkSpot, MarkWords};
use crate::model::base::{Id, ModelError};
use crate::model::time::Instant;

/// The version of the format that [`write_marks`] and [`write_mark`] write.
pub const MARK_FORMAT: u32 = 1;
/// The most bytes of a text that is read.
const BYTES: usize = 64 * 1024 * 1024;
/// The most values in it, so that a small text cannot become very large in memory.
const VALUES: usize = 2_000_000;
/// Room for what stands around the marks in a file.
const AROUND: usize = 64;

/// Writes all marks: `{"marks": 1, "items": [..]}`. [`read_marks`] gives them again.
pub fn write_marks(book: &MarkBook) -> String {
    let items = book.marks().iter().map(mark_value);
    json!({ "marks": MARK_FORMAT, "items": items.collect::<Vec<_>>() }).to_string()
}

/// Writes one mark, such as for a row of a database: `{"mark": 1, ..}`. [`read_mark`] gives it again.
pub fn write_mark(mark: &Mark) -> String {
    let mut value = mark_value(mark);
    if let Value::Object(fields) = &mut value {
        fields.insert("mark".to_owned(), MARK_FORMAT.into());
    }
    value.to_string()
}

/// Reads what [`write_marks`] wrote.
///
/// # Errors
///
/// `unsupported_version` for a later format, `limit_exceeded` for too much, `invalid_domain` for
/// another text, and the errors of [`MarkBook::of`].
pub fn read_marks(text: &str) -> Result<MarkBook, ModelError> {
    let root = parsed(text, "marks")?;
    let items = root.get("items").and_then(Value::as_array);
    let items = items.ok_or(ModelError::InvalidDomain)?;
    let marks = items.iter().map(mark).collect::<Option<Vec<_>>>();
    MarkBook::of(marks.ok_or(ModelError::InvalidDomain)?)
}

/// Reads what [`write_mark`] wrote.
///
/// # Errors
///
/// As [`read_marks`].
pub fn read_mark(text: &str) -> Result<Mark, ModelError> {
    let mark = mark(&parsed(text, "mark")?).ok_or(ModelError::InvalidDomain)?;
    mark.check()?;
    Ok(mark)
}

/// The signs that begin or part values, outside of texts.
fn values(text: &str) -> usize {
    let (mut quoted, mut escaped, mut values) = (false, false, 0_usize);
    for byte in text.bytes() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b',' | b':' | b'[' | b'{' if !quoted => values += 1,
            _ => {}
        }
    }
    values
}

/// How much of a file a mark takes: its bytes and its values, each with what parts it from the next.
pub(super) fn size(mark: &Mark) -> [usize; 2] {
    let text = mark_value(mark).to_string();
    [text.len() + 1, values(&text) + 1]
}

/// Whether marks of this size together are more than [`read_marks`] takes.
pub(super) fn is_too_large([bytes, values]: [usize; 2]) -> bool {
    bytes > BYTES - AROUND || values > VALUES - AROUND
}

/// The value of a text whose field `name` holds the version.
fn parsed(text: &str, name: &str) -> Result<Value, ModelError> {
    if text.len() > BYTES || values(text) > VALUES {
        return Err(ModelError::LimitExceeded { limit: "mark_file" });
    }
    let root: Value = serde_json::from_str(text).map_err(|_| ModelError::InvalidDomain)?;
    let version = root.get(name).and_then(Value::as_u64);
    match version.map(u32::try_from) {
        Some(Ok(MARK_FORMAT)) => Ok(root),
        Some(Ok(version)) if version > MARK_FORMAT => {
            Err(ModelError::UnsupportedVersion { version })
        }
        _ => Err(ModelError::InvalidDomain),
    }
}

/// A share with the fewest digits that give it again.
fn share(side: f32) -> Value {
    side.to_string()
        .parse::<f64>()
        .map_or(Value::Null, Value::from)
}

fn mark_value(mark: &Mark) -> Value {
    let mut out = Map::new();
    let mut put = |name: &str, value: Value| out.insert(name.to_owned(), value);
    put("id", mark.id.as_str().into());
    put("number", mark.number.into());
    put("kind", mark.kind.name().into());
    put("spots", mark.spots.iter().map(spot_value).collect());
    put("by", mark.by.as_str().into());
    put("tint", mark.tint.into());
    if !mark.label.is_empty() {
        put("label", mark.label.as_str().into());
    }
    if let Some(when) = mark.when {
        put("when", when.to_string().into());
    }
    if mark.resolved {
        put("resolved", true.into());
    }
    if !mark.notes.is_empty() {
        put("notes", mark.notes.iter().map(note_value).collect());
    }
    Value::Object(out)
}

fn note_value(note: &MarkNote) -> Value {
    let mut out = json!({
        "id": note.id.as_str(),
        "by": note.by.as_str(),
        "name": note.name,
        "text": note.text,
    });
    if let Some(when) = note.when {
        out["when"] = when.to_string().into();
    }
    if note.edited {
        out["edited"] = true.into();
    }
    out
}

fn spot_value(spot: &MarkSpot) -> Value {
    let on = match &spot.anchor {
        MarkAnchor::Whole => "whole".into(),
        MarkAnchor::Element(key) => json!({ "element": key }),
        MarkAnchor::Page(page) => json!({ "page": page }),
        MarkAnchor::Cell { row, column } => {
            json!({ "row": row.as_str(), "column": column.as_str() })
        }
        MarkAnchor::Item { kind, id } => json!({ "item": kind, "id": id.as_str() }),
        MarkAnchor::Value { series, at, nth } => {
            let mut on = json!({ "series": series.as_str(), "at": at });
            if *nth > 0 {
                on["nth"] = (*nth).into();
            }
            on
        }
    };
    let mut out = json!({ "on": on });
    if !spot.areas.is_empty() {
        let areas = spot.areas.iter();
        out["areas"] = areas.map(|area| area.map(share).to_vec()).collect();
    }
    if let Some(words) = &spot.words {
        out["words"] = json!({
            "start": words.range.start,
            "quote": words.quote,
            "before": words.before,
            "after": words.after,
        });
    }
    if !spot.text.is_empty() {
        out["text"] = spot.text.as_str().into();
    }
    out
}

fn word(value: &Value, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

fn id(value: &Value, name: &str) -> Option<Id> {
    word(value, name).map(Id::new)
}

/// What a field holds that may be missing, or `None` if it holds something else.
fn may<T>(value: &Value, name: &str, read: impl Fn(&Value) -> Option<T>) -> Option<Option<T>> {
    match value.get(name) {
        None => Some(None),
        Some(value) => read(value).map(Some),
    }
}

fn when(value: &Value) -> Option<Option<Instant>> {
    may(value, "when", |when| Instant::parse(when.as_str()?))
}

fn mark(value: &Value) -> Option<Mark> {
    let spots = value.get("spots")?.as_array()?;
    let notes = may(value, "notes", |notes| {
        notes.as_array()?.iter().map(note).collect()
    })?;
    Some(Mark {
        id: id(value, "id")?,
        number: value.get("number")?.as_u64()?.try_into().ok()?,
        kind: MarkKind::named(value.get("kind")?.as_str()?)?,
        spots: spots.iter().map(spot).collect::<Option<_>>()?,
        label: may(value, "label", |l| Some(l.as_str()?.to_owned()))?.unwrap_or_default(),
        tint: value.get("tint")?.as_u64()?.try_into().ok()?,
        by: id(value, "by")?,
        when: when(value)?,
        resolved: may(value, "resolved", Value::as_bool)?.unwrap_or_default(),
        notes: notes.unwrap_or_default(),
    })
}

fn note(value: &Value) -> Option<MarkNote> {
    Some(MarkNote {
        id: id(value, "id")?,
        by: id(value, "by")?,
        name: word(value, "name")?,
        when: when(value)?,
        text: word(value, "text")?,
        edited: may(value, "edited", Value::as_bool)?.unwrap_or_default(),
    })
}

fn anchor(on: &Value) -> Option<MarkAnchor> {
    if on.as_str() == Some("whole") {
        Some(MarkAnchor::Whole)
    } else if let Some(key) = word(on, "element") {
        Some(MarkAnchor::Element(key))
    } else if let Some(page) = on.get("page") {
        Some(MarkAnchor::Page(page.as_u64()?.try_into().ok()?))
    } else if let Some(row) = id(on, "row") {
        let column = id(on, "column")?;
        Some(MarkAnchor::Cell { row, column })
    } else if let Some(kind) = word(on, "item") {
        Some(MarkAnchor::item(kind, id(on, "id")?))
    } else {
        let series = id(on, "series")?;
        let at = on.get("at")?.as_f64()?;
        let nth = may(on, "nth", |nth| usize::try_from(nth.as_u64()?).ok())?;
        let nth = nth.unwrap_or_default();
        Some(MarkAnchor::Value { series, at, nth })
    }
}

fn spot(value: &Value) -> Option<MarkSpot> {
    let area = |area: &Value| {
        let sides = area.as_array()?.iter();
        let sides = sides.map(|side| side.as_f64().map(|side| side as f32));
        sides.collect::<Option<Vec<_>>>()?.try_into().ok()
    };
    let areas = may(value, "areas", |all| {
        all.as_array()?.iter().map(area).collect::<Option<Vec<_>>>()
    })?;
    Some(MarkSpot {
        anchor: anchor(value.get("on")?)?,
        areas: areas.unwrap_or_default(),
        words: may(value, "words", words)?,
        text: may(value, "text", |t| Some(t.as_str()?.to_owned()))?.unwrap_or_default(),
    })
}

fn words(value: &Value) -> Option<MarkWords> {
    let start = usize::try_from(value.get("start")?.as_u64()?).ok()?;
    let quote = word(value, "quote")?;
    Some(MarkWords {
        range: start..start.checked_add(quote.len())?,
        quote,
        before: word(value, "before")?,
        after: word(value, "after")?,
    })
}
