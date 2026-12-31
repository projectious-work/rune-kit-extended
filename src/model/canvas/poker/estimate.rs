//! Puts an estimate where it belongs: on a note or a card as a tag, or into a field of a list.

use super::{PokerCard, PokerSubject};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::{
    Canvas, FieldKind, Form, Object, RecordField, RecordValue, Records, Tag,
};

/// The place in a pattern where the estimate goes.
const VALUE: &str = "{value}";

fn missing(id: &Id) -> ModelError {
    ModelError::UnknownId { id: id.clone() }
}

/// Puts an estimate on a note or a card as a tag, in the place of the one before. `pattern` is the text
/// of the tag, with `{value}` for the estimate. Whether something changed.
///
/// # Errors
///
/// No element, one that is locked or no note or card, a card without an estimate, a pattern without
/// `{value}`, and too many tags.
pub fn set_estimate(
    canvas: &mut Canvas,
    element: &Id,
    card: &PokerCard,
    pattern: &str,
) -> Result<bool, ModelError> {
    let (PokerCard::Value(value), Some((start, end))) = (card, pattern.split_once(VALUE)) else {
        return Err(ModelError::InvalidDomain);
    };
    let old = canvas.get(element).ok_or_else(|| missing(element))?;
    let mut new = old.clone();
    let object = match &mut new.form {
        Form::Object(object) if !new.locked => object,
        _ => return Err(ModelError::InvalidDomain),
    };
    let tags = match &mut **object {
        Object::Note(note) => &mut note.tags,
        Object::Card(card) => &mut card.tags,
        _ => return Err(ModelError::InvalidDomain),
    };
    let tag = Tag::new(format!("{start}{value}{end}"), Tag::named(pattern).color);
    let is = |tag: &Tag| {
        let middle = tag.name.strip_prefix(start);
        middle.is_some_and(|rest| rest.ends_with(end)) && !(start.is_empty() && end.is_empty())
    };
    let at = tags.iter().position(is).unwrap_or(tags.len());
    tags.retain(|tag| !is(tag));
    tags.insert(at.min(tags.len()), tag);
    if new == *old {
        return Ok(false);
    }
    canvas.replace(new)?;
    Ok(true)
}

/// The list and the entry of a subject.
fn list_of<'a>(canvas: &'a Canvas, subject: &PokerSubject) -> Option<&'a Records> {
    let element = canvas.get(subject.element.as_ref()?)?;
    match &element.form {
        Form::Object(object) if !element.locked => match &**object {
            Object::Records(list) => list.record(subject.record.as_ref()?).map(|_| list),
            _ => None,
        },
        _ => None,
    }
}

/// The value of a card for a field, if the field can hold it.
fn value_for(field: &RecordField, card: &PokerCard) -> Option<RecordValue> {
    let PokerCard::Value(text) = card else {
        return None;
    };
    match &field.kind {
        FieldKind::Number => card.number().map(RecordValue::Number),
        FieldKind::Text => Some(RecordValue::Text(text.clone())),
        FieldKind::Choice(choices) => {
            let found = choices.iter().find(|choice| choice.name == *text);
            found.map(|choice| RecordValue::Choice(choice.id.clone()))
        }
        _ => None,
    }
}

/// The fields of the list of a subject that can hold an estimate, without the first one, which names
/// the entry. For a number these are the fields for numbers; the one that the list sums up comes first.
pub fn estimate_fields<'a>(
    canvas: &'a Canvas,
    subject: &PokerSubject,
    card: &PokerCard,
) -> Vec<&'a RecordField> {
    let list = list_of(canvas, subject);
    let fields = list.map_or(&[][..], Records::fields);
    let own = list.and_then(Records::estimate_field).map(|f| &f.id);
    let number = card.number().is_some();
    let fits = |field: &&RecordField| {
        let text = matches!(field.kind, FieldKind::Text);
        !(number && text) && value_for(field, card).is_some()
    };
    let mut fields: Vec<_> = fields.iter().skip(1).filter(fits).collect();
    fields.sort_by_key(|field| own != Some(&field.id));
    fields
}

/// Puts an estimate into a field of the entry of a subject, or into a new one with the name `new`.
/// Whether something changed.
///
/// # Errors
///
/// A subject that is no entry of a list, or is locked, an unknown field, one that cannot hold the
/// estimate, and more fields than a list may have.
pub fn set_estimate_field(
    canvas: &mut Canvas,
    subject: &PokerSubject,
    card: &PokerCard,
    field: Option<&Id>,
    new: &str,
) -> Result<bool, ModelError> {
    let list = list_of(canvas, subject).ok_or(ModelError::InvalidDomain)?;
    let (Some(element), Some(record)) = (&subject.element, &subject.record) else {
        return Err(ModelError::InvalidDomain);
    };
    let mut changed = list.clone();
    let field = match field {
        Some(field) => field.clone(),
        None => {
            let number = card.number().is_some();
            let kind = if number {
                FieldKind::Number
            } else {
                FieldKind::Text
            };
            let field = changed.add_field(new, kind)?;
            if number && changed.estimate_field().is_none() {
                // The columns of the list sum it up from now on.
                changed.estimate = Some(field.clone());
            }
            field
        }
    };
    let of = changed.field(&field).ok_or_else(|| missing(&field))?;
    let value = value_for(of, card).ok_or(ModelError::InvalidDomain)?;
    changed.set(record, &field, Some(value))?;
    if changed == *list {
        return Ok(false);
    }
    let mut element = canvas.get(element).ok_or_else(|| missing(element))?.clone();
    element.form = Form::Object(Box::new(Object::Records(changed)));
    canvas.replace(element)?;
    Ok(true)
}
