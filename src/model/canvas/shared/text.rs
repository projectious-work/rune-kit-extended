//! Changes and what someone who joins begins with, as texts for the network of the host. They may come from
//! anyone.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::{Map, Value, json};

use super::super::drawing::Canvas;
use super::super::element::{Attachment, CanvasColor, Element, Form, TEXT};
use super::super::exchange::{
    color_of, color_text, drawing_of, drawing_value, elements_of, file_of, file_value, parse,
    values_of,
};
use super::super::merge::alike;
use super::super::slides::Deck;
use super::{CanvasChange, ELEMENTS, Part, Parts, Place, Step};
use crate::model::base::{CHANGES, Id, Joint, ModelError, Sent, Snapshot};

/// The version of the layout.
pub(super) const VERSION: u32 = 1;
/// The most bytes of a name.
pub(super) const NAME: usize = 200;
/// The most changes of the steps before that someone who joins gets.
const STEPS: usize = 100_000;
/// The most bytes of the steps before that someone who joins gets.
const PAST: usize = 4_000_000;
/// The greatest number that all readers of JSON keep exactly.
const LAST: u64 = 1 << 53;
/// The names of the parts of an element, from the lowest bit.
const PARTS: [&str; 8] = [
    "place", "form", "look", "label", "groups", "frame", "extra", "new",
];

pub(super) type Read<T> = Result<T, ModelError>;

/// Writes what a [`Shared`](crate::model::base::Shared) canvas sends.
pub fn write_message(message: &Sent<CanvasChange>) -> String {
    json!({
        "canvas": VERSION,
        "site": message.site.as_str(),
        "number": message.number,
        "base": message.base,
        "changes": message.changes.iter().map(write).collect::<Vec<_>>(),
    })
    .to_string()
}

/// Reads what [`write_message`] wrote. The host makes sure that `site` is the window that it came from.
///
/// # Errors
///
/// `invalid_domain` for another text, `unsupported_version` for one of a later release, and
/// `limit_exceeded` or `non_finite` for one beyond the limits of a canvas.
pub fn read_message(text: &str) -> Result<Sent<CanvasChange>, ModelError> {
    let root = root(text)?;
    Ok(Sent {
        site: name(&root["site"])?,
        number: number(&root["number"])?,
        base: number(&root["base"])?,
        changes: changes(&root["changes"], &mut { CHANGES })?,
    })
}

/// Writes what someone who joins begins with. The drawing in it is a file of Excalidraw.
pub fn write_snapshot(snapshot: &Snapshot<Canvas>) -> String {
    // The newest ones. With all of them, a text of many large steps could not be read any more.
    let (mut left, mut count) = (PAST, STEPS);
    let recent = snapshot.recent.iter().rev().map_while(|step| {
        count = count.checked_sub(step.len())?;
        let step = Value::Array(step.iter().map(write).collect());
        left = left.checked_sub(step.to_string().len())?;
        Some(step)
    });
    let mut recent: Vec<Value> = recent.collect();
    recent.reverse();
    let numbers = snapshot.numbers.iter();
    let numbers = numbers.map(|(site, number)| (site.to_string(), (*number).into()));
    // A file does not know the notes of frames that are gone and that may come back.
    let mut plain = snapshot.data.clone();
    plain.deck = Deck::new();
    let deck = CanvasChange::between(&plain, &snapshot.data);
    json!({
        "canvas": VERSION,
        "deck": deck.as_ref().map(write),
        "drawing": drawing_value(&snapshot.data),
        "version": snapshot.version,
        "recent": recent,
        "numbers": numbers.collect::<Map<_, _>>(),
    })
    .to_string()
}

/// Reads what [`write_snapshot`] wrote.
///
/// # Errors
///
/// As [`read_message`].
pub fn read_snapshot(text: &str) -> Result<Snapshot<Canvas>, ModelError> {
    let root = root(text)?;
    let mut left = STEPS;
    let recent = list(&root["recent"], STEPS)?;
    let recent: Read<Vec<_>> = recent.iter().map(|step| changes(step, &mut left)).collect();
    let numbers = root["numbers"]
        .as_object()
        .ok_or(ModelError::InvalidDomain)?;
    // The size of the text limits how many there are: each window that was ever open is one.
    if numbers.keys().any(|site| site.len() > NAME) {
        return Err(too_long());
    }
    let numbers = numbers.iter();
    let numbers = numbers.map(|(site, value)| Ok((Id::new(site.as_str()), number(value)?)));
    let mut data = drawing_of(&root["drawing"])?.canvas;
    data.deck = Deck::new();
    if !root["deck"].is_null() {
        data.apply(&read(&root["deck"])?);
    }
    Ok(Snapshot {
        data,
        version: number(&root["version"])?,
        recent: recent?,
        numbers: numbers.collect::<Read<BTreeMap<_, _>>>()?,
    })
}

pub(super) fn too_long() -> ModelError {
    ModelError::LimitExceeded {
        limit: "canvas_change",
    }
}

pub(super) fn root(text: &str) -> Read<Value> {
    let root = parse(text)?;
    let version = root["canvas"].as_u64().ok_or(ModelError::InvalidDomain)?;
    if version != u64::from(VERSION) {
        let version = u32::try_from(version).unwrap_or(u32::MAX);
        return Err(ModelError::UnsupportedVersion { version });
    }
    Ok(root)
}

pub(super) fn name(value: &Value) -> Read<Id> {
    match value.as_str() {
        Some(text) if text.len() > NAME => Err(too_long()),
        Some(text) if !text.is_empty() => Ok(Id::new(text)),
        _ => Err(ModelError::InvalidDomain),
    }
}

fn maybe(value: &Value) -> Read<Option<Id>> {
    (!value.is_null()).then(|| name(value)).transpose()
}

pub(super) fn number(value: &Value) -> Read<u64> {
    let number = value.as_u64().filter(|number| *number <= LAST);
    number.ok_or(ModelError::InvalidDomain)
}

/// A list, or nothing where there is none.
fn list(value: &Value, most: usize) -> Read<&[Value]> {
    match value {
        Value::Null => Ok(&[]),
        Value::Array(all) if all.len() > most => Err(too_long()),
        Value::Array(all) => Ok(all),
        _ => Err(ModelError::InvalidDomain),
    }
}

/// `left` is how many there may still be, over several lists.
fn changes(value: &Value, left: &mut usize) -> Read<Vec<CanvasChange>> {
    let all = list(value, *left)?;
    *left -= all.len();
    all.iter().map(read).collect()
}

fn write(change: &CanvasChange) -> Value {
    // Without `..`, so that a new field is not forgotten.
    let Step {
        gone,
        left,
        elements,
        ground,
        slides,
        notes,
        left_out,
        images,
    } = &*change.0;
    let mut out = Map::new();
    let mut add = |name: &str, all: Vec<Value>| {
        if !all.is_empty() {
            out.insert(name.into(), Value::Array(all));
        }
    };
    let ids = |ids: &[Id]| ids.iter().map(|id| id.as_str().into()).collect();
    add("gone", ids(gone));
    let left = left.iter().map(|e| write_part(&Part::of(e)));
    add("left", left.collect());
    add("elements", elements.iter().map(write_part).collect());
    let notes = notes.iter().map(|(id, notes)| json!([id.as_str(), notes]));
    add("notes", notes.collect());
    let left_out = left_out.iter().map(|(id, out)| json!([id.as_str(), out]));
    add("leftOut", left_out.collect());
    let images = images.iter().map(|(id, image)| file_value(id, image));
    add("files", images.collect());
    if let Some(ground) = ground {
        out.insert(
            "ground".into(),
            ground.map_or(json!(""), |c| color_text(c).into()),
        );
    }
    if let Some(order) = slides {
        out.insert("slides".into(), Value::Array(ids(order)));
    }
    Value::Object(out)
}

impl Part {
    /// An element as it is.
    fn of(element: &Rc<Element>) -> Part {
        Part {
            element: Rc::clone(element),
            was: None,
            parts: 0,
            place: None,
        }
    }
}

fn write_part(part: &Part) -> Value {
    let mut element = (*part.element).clone();
    // What it holds on to stands beside it, because a list of elements lets go of what it does not hold.
    let frame = element.frame.take();
    let mut own: [Option<Attachment>; 2] = [None, None];
    if let Form::Line(line) = &mut element.form {
        own = std::mem::take(&mut line.ends);
    }
    let parts = PARTS.iter().enumerate();
    let parts = parts.filter(|(at, _)| part.parts & (1 << at) != 0);
    let mut out = json!({
        "parts": parts.map(|(_, name)| *name).collect::<Vec<_>>(),
        "element": values_of(std::slice::from_ref(&element)),
    });
    if let Some(was) = &part.was {
        let was = Element::new(was.id.clone(), was.form.clone(), was.area);
        out["was"] = values_of(&[was]).into();
    }
    if let Some(frame) = frame {
        out["frame"] = frame.as_str().into();
    }
    if own.iter().any(Option::is_some) {
        let end = |end: &Option<Attachment>| {
            let end = end.as_ref()?;
            Some(json!({ "to": end.to.as_str(), "at": end.at, "gap": end.gap }))
        };
        out["ends"] = own.iter().map(end).collect::<Vec<_>>().into();
    }
    if let Some(place) = &part.place {
        let id = |id: &Option<Id>| id.as_ref().map(Id::to_string);
        out["at"] = json!([id(&place.above), id(&place.below)]);
    }
    out
}

fn read(value: &Value) -> Read<CanvasChange> {
    let pair = |value: &Value| -> Read<(Id, Value)> {
        match value.as_array().map(Vec::as_slice) {
            Some([id, value]) => Ok((name(id)?, value.clone())),
            _ => Err(ModelError::InvalidDomain),
        }
    };
    if !value.is_object() {
        return Err(ModelError::InvalidDomain);
    }
    let ids = |value: &Value| {
        list(value, ELEMENTS)?
            .iter()
            .map(name)
            .collect::<Read<Vec<Id>>>()
    };
    let notes = list(&value["notes"], 2 * ELEMENTS)?.iter().map(|v| {
        let (id, notes) = pair(v)?;
        match notes {
            Value::String(notes) if notes.len() <= TEXT => Ok((id, notes)),
            Value::String(_) => Err(too_long()),
            _ => Err(ModelError::InvalidDomain),
        }
    });
    let left_out = list(&value["leftOut"], 2 * ELEMENTS)?.iter().map(|v| {
        let (id, out) = pair(v)?;
        Ok((id, out.as_bool().ok_or(ModelError::InvalidDomain)?))
    });
    let files = list(&value["files"], ELEMENTS)?.iter();
    let elements = list(&value["elements"], ELEMENTS)?.iter();
    let left = list(&value["left"], ELEMENTS)?.iter();
    let left = left.map(|value| Ok(read_part(value)?.element));
    Ok(CanvasChange(Rc::new(Step {
        gone: ids(&value["gone"])?,
        left: left.collect::<Read<_>>()?,
        elements: elements.map(read_part).collect::<Read<_>>()?,
        ground: ground(&value["ground"])?,
        slides: match &value["slides"] {
            Value::Null => None,
            order => Some(ids(order)?),
        },
        notes: notes.collect::<Read<_>>()?,
        left_out: left_out.collect::<Read<_>>()?,
        images: files.map(file_of).collect::<Read<_>>()?,
    })))
}

fn ground(value: &Value) -> Read<Option<Option<CanvasColor>>> {
    match value.as_str() {
        None if value.is_null() => Ok(None),
        Some("") => Ok(Some(None)),
        Some(text) => Ok(Some(Some(color_of(text).ok_or(ModelError::InvalidDomain)?))),
        None => Err(ModelError::InvalidDomain),
    }
}

fn read_element(value: &Value) -> Read<Element> {
    // The element, and its label as another one.
    let read = elements_of(list(value, 2)?)?;
    let [element] = <[Element; 1]>::try_from(read).map_err(|_| ModelError::InvalidDomain)?;
    Ok(element)
}

fn read_part(value: &Value) -> Read<Part> {
    let mut parts: Parts = 0;
    for part in list(&value["parts"], PARTS.len())? {
        let at = PARTS.iter().position(|name| part == name);
        parts |= 1 << at.ok_or(ModelError::InvalidDomain)?;
    }
    let mut element = read_element(&value["element"])?;
    let was = &value["was"];
    let was = (!was.is_null()).then(|| read_element(was)).transpose()?;
    if was.as_ref().is_some_and(|was| !alike(was, &element)) {
        return Err(ModelError::InvalidDomain);
    }
    element.frame = maybe(&value["frame"])?;
    let ends = list(&value["ends"], 2)?;
    if let Form::Line(line) = &mut element.form {
        for (own, end) in line.ends.iter_mut().zip(ends) {
            *own = (!end.is_null()).then(|| read_end(end)).transpose()?;
        }
    }
    element.check()?;
    was.iter().try_for_each(Element::check)?;
    let place = match list(&value["at"], 2)? {
        [] => None,
        [above, below] => Some(Place {
            above: maybe(above)?,
            below: maybe(below)?,
        }),
        _ => return Err(ModelError::InvalidDomain),
    };
    Ok(Part {
        element: Rc::new(element),
        was: was.map(Rc::new),
        parts,
        place,
    })
}

fn read_end(value: &Value) -> Read<Attachment> {
    let number = |value: &Value| value.as_f64().ok_or(ModelError::InvalidDomain);
    Ok(Attachment {
        to: name(&value["to"])?,
        at: [
            number(&value["at"][0])? as f32,
            number(&value["at"][1])? as f32,
        ],
        gap: number(&value["gap"])? as f32,
    })
}
