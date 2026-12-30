//! The conversations of a canvas as text, for a file or for the network.

use serde_json::{Map, Value, json};

use super::{RemarkAct, RemarkChange, RemarkNote, RemarkSpot};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::exchange::library_of;
use crate::model::time::Instant;

/// The most changes in a text that is read.
const CHANGES: usize = 1_000_000;

/// Writes changes with who made them, such as those of [`Remarks::log`](super::Remarks::log) or a single
/// one. [`read_remarks`] gives them again.
pub fn write_remarks(changes: &[(Id, RemarkChange)]) -> String {
    let changes = changes.iter().map(|(by, change)| {
        let mut out = Map::new();
        let mut put = |name: &str, value: Value| {
            out.insert(name.to_owned(), value);
        };
        put("by", by.as_str().into());
        put("stamp", change.stamp.into());
        put("thread", change.act.thread().as_str().into());
        let name = match &change.act {
            RemarkAct::Begin(_, spot, note) => {
                put("spot", spot_value(spot));
                put("note", note_value(note));
                "begin"
            }
            RemarkAct::Answer(_, note) => {
                put("note", note_value(note));
                "answer"
            }
            RemarkAct::Rewrite(_, note, text) => {
                put("comment", note.as_str().into());
                put("text", text.as_str().into());
                "rewrite"
            }
            RemarkAct::Remove(_, note) => {
                put("comment", note.as_str().into());
                "remove"
            }
            RemarkAct::Resolve(_, resolved) => {
                put("resolved", (*resolved).into());
                "resolve"
            }
            RemarkAct::Move(_, spot) => {
                put("spot", spot_value(spot));
                "move"
            }
        };
        put("act", name.into());
        Value::Object(out)
    });
    json!({ "remarks": 1, "changes": changes.collect::<Vec<_>>() }).to_string()
}

fn spot_value(spot: &RemarkSpot) -> Value {
    match &spot.on {
        Some((id, share)) => json!({ "at": spot.at, "on": id.as_str(), "share": share }),
        None => json!({ "at": spot.at }),
    }
}

fn note_value(note: &RemarkNote) -> Value {
    json!({
        "id": note.id.as_str(),
        "name": note.name,
        "when": note.when.map(Instant::millis),
        "text": note.text,
    })
}

/// Reads what [`write_remarks`] wrote. [`super::Remarks::catch_up`] takes it in and checks
/// the limits.
///
/// # Errors
///
/// `invalid_domain` for another text, and `limit_exceeded` for one that is too long.
pub fn read_remarks(text: &str) -> Result<Vec<(Id, RemarkChange)>, ModelError> {
    let root = library_of(text)?;
    let changes = root.get("changes").and_then(Value::as_array);
    let known = root.get("remarks").and_then(Value::as_u64) == Some(1);
    let changes = changes.filter(|_| known).ok_or(ModelError::InvalidDomain)?;
    if changes.len() > CHANGES {
        return Err(ModelError::LimitExceeded { limit: "remarks" });
    }
    let all = changes.iter().map(change);
    all.collect::<Option<Vec<_>>>()
        .ok_or(ModelError::InvalidDomain)
}

fn word(value: &Value, name: &str) -> Option<String> {
    Some(value.get(name)?.as_str()?.to_owned())
}

fn id(value: &Value, name: &str) -> Option<Id> {
    word(value, name).map(Id::new)
}

fn change(value: &Value) -> Option<(Id, RemarkChange)> {
    let thread = id(value, "thread")?;
    let act = match value.get("act")?.as_str()? {
        "begin" => RemarkAct::Begin(thread, spot(value)?, note(value)?),
        "answer" => RemarkAct::Answer(thread, note(value)?),
        "rewrite" => RemarkAct::Rewrite(thread, id(value, "comment")?, word(value, "text")?),
        "remove" => RemarkAct::Remove(thread, id(value, "comment")?),
        "resolve" => RemarkAct::Resolve(thread, value.get("resolved")?.as_bool()?),
        "move" => RemarkAct::Move(thread, spot(value)?),
        _ => return None,
    };
    let stamp = value.get("stamp")?.as_u64()?;
    Some((id(value, "by")?, RemarkChange { stamp, act }))
}

fn pair(value: &Value, name: &str) -> Option<[f32; 2]> {
    let [x, y] = value.get(name)?.as_array()?.as_slice() else {
        return None;
    };
    Some([x.as_f64()? as f32, y.as_f64()? as f32])
}

fn spot(value: &Value) -> Option<RemarkSpot> {
    let value = value.get("spot")?;
    let on = match value.get("on") {
        Some(_) => Some((id(value, "on")?, pair(value, "share")?)),
        None => None,
    };
    Some(RemarkSpot {
        at: pair(value, "at")?,
        on,
    })
}

fn note(value: &Value) -> Option<RemarkNote> {
    let value = value.get("note")?;
    let when = match value.get("when") {
        None | Some(Value::Null) => None,
        Some(when) => Some(Instant::from_millis(when.as_i64()?)?),
    };
    Some(RemarkNote {
        id: id(value, "id")?,
        name: word(value, "name")?,
        when,
        text: word(value, "text")?,
    })
}
