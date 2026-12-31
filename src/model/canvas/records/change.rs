//! What changes a list. Each change is made as a whole or not at all.

use std::collections::{BTreeMap, HashSet};

use super::field::WIDTHS;
use super::{FieldKind, FilterTest, Record, RecordChoice, RecordField, RecordValue, Records};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::Hue;
use crate::model::canvas::drawing::Mark;

/// The colors that new choices get, one after the other.
const COLORS: [Hue; 8] = [
    Hue::Gray,
    Hue::Blue,
    Hue::Green,
    Hue::Yellow,
    Hue::Violet,
    Hue::Orange,
    Hue::Teal,
    Hue::Red,
];

/// `start` with the first number that is free.
fn free<'a>(start: &str, taken: impl ExactSizeIterator<Item = &'a Id>) -> Id {
    let mut number = taken.len() + 1;
    let taken: HashSet<&str> = taken.map(Id::as_str).collect();
    while taken.contains(format!("{start}-{number}").as_str()) {
        number += 1;
    }
    Id::new(format!("{start}-{number}"))
}

impl Records {
    /// Makes a change, or takes it back where the list would not be allowed any more.
    pub(super) fn change<R>(
        &mut self,
        f: impl FnOnce(&mut Records) -> Result<R, ModelError>,
    ) -> Result<R, ModelError> {
        let mut next = self.clone();
        let out = f(&mut next)?;
        next.check()?;
        *self = next;
        Ok(out)
    }

    fn place(&self, record: &Id) -> Result<usize, ModelError> {
        let at = self.records.iter().position(|r| r.id == *record);
        at.ok_or_else(|| ModelError::UnknownId { id: record.clone() })
    }

    fn field_place(&self, field: &Id) -> Result<usize, ModelError> {
        let at = self.fields.iter().position(|f| f.id == *field);
        at.ok_or_else(|| ModelError::UnknownId { id: field.clone() })
    }

    /// Adds a record with this name behind another one, or at the end.
    ///
    /// # Errors
    ///
    /// A list without fields, an unknown record, and more than the limits allow.
    pub fn add(&mut self, name: &str, after: Option<&Id>) -> Result<Id, ModelError> {
        let Some(first) = self.fields.first().map(|field| field.id.clone()) else {
            return Err(ModelError::InvalidDomain);
        };
        let at = match after {
            Some(after) => self.place(after)? + 1,
            None => self.records.len(),
        };
        let id = free(
            &self.mark.start("record"),
            self.records.iter().map(|record| &record.id),
        );
        let mut values = BTreeMap::new();
        if !name.is_empty() {
            values.insert(first, RecordValue::Text(name.to_owned()));
        }
        let record = Record {
            id: id.clone(),
            values,
        };
        self.change(|list| {
            list.records.insert(at, record);
            Ok(())
        })?;
        Ok(id)
    }

    /// Puts in a record that comes from elsewhere, at the end.
    ///
    /// # Errors
    ///
    /// An identity that another record has, values that the fields cannot hold, and more than the limits
    /// allow.
    pub fn put(&mut self, record: Record) -> Result<(), ModelError> {
        self.change(|list| {
            list.records.push(record);
            Ok(())
        })
    }

    /// Takes a record away.
    pub fn remove(&mut self, record: &Id) -> bool {
        let before = self.records.len();
        self.records.retain(|r| r.id != *record);
        self.records.len() != before
    }

    /// Adds a copy of a record behind it.
    ///
    /// # Errors
    ///
    /// An unknown record, and more than the limits allow.
    pub fn duplicate(&mut self, record: &Id) -> Result<Id, ModelError> {
        let at = self.place(record)?;
        let id = free(
            &self.mark.start("record"),
            self.records.iter().map(|record| &record.id),
        );
        let copy = Record {
            id: id.clone(),
            values: self.records[at].values.clone(),
        };
        self.change(|list| {
            list.records.insert(at + 1, copy);
            Ok(())
        })?;
        Ok(id)
    }

    /// Sets a field of a record, or empties it.
    ///
    /// # Errors
    ///
    /// An unknown record or field, and a value that the field cannot hold.
    pub fn set(
        &mut self,
        record: &Id,
        field: &Id,
        value: Option<RecordValue>,
    ) -> Result<(), ModelError> {
        let at = self.place(record)?;
        let of = &self.fields[self.field_place(field)?];
        match value.filter(|value| !value.is_empty()) {
            Some(value) => {
                of.takes(&value)?;
                self.change(|list| {
                    list.records[at].values.insert(field.clone(), value);
                    Ok(())
                })
            }
            None => {
                self.records[at].values.remove(field);
                Ok(())
            }
        }
    }

    /// Moves a record to the place in front of another one, or to the end, and gives it the values that
    /// it has there, such as that of its column. Where the list is sorted, only the values change what
    /// shows.
    ///
    /// # Errors
    ///
    /// An unknown record or field, and a value that the field cannot hold.
    pub fn move_to(
        &mut self,
        record: &Id,
        values: &[(Id, Option<RecordValue>)],
        before: Option<&Id>,
    ) -> Result<(), ModelError> {
        self.change(|list| {
            for (field, value) in values {
                list.set(record, field, value.clone())?;
            }
            if before == Some(record) {
                return Ok(());
            }
            let moved = list.records.remove(list.place(record)?);
            let at = match before {
                Some(before) => list.place(before)?,
                None => list.records.len(),
            };
            list.records.insert(at, moved);
            Ok(())
        })
    }

    /// Adds a field at the end.
    ///
    /// # Errors
    ///
    /// More than the limits allow. The first field of a list holds a text.
    pub fn add_field(
        &mut self,
        name: impl Into<String>,
        kind: FieldKind,
    ) -> Result<Id, ModelError> {
        let id = free(
            &self.mark.start("field"),
            self.fields.iter().map(|field| &field.id),
        );
        let field = RecordField::new(id.as_str(), name, kind);
        self.change(|list| {
            list.fields.push(field);
            Ok(())
        })?;
        Ok(id)
    }

    /// Takes a field away with what the records have in it. The first field stays.
    pub fn remove_field(&mut self, field: &Id) -> bool {
        let Ok(at @ 1..) = self.field_place(field) else {
            return false;
        };
        self.fields.remove(at);
        for record in &mut self.records {
            record.values.remove(field);
        }
        self.sorts.retain(|sort| sort.field != *field);
        self.filters.retain(|filter| filter.field != *field);
        let uses = [&mut self.columns, &mut self.sections, &mut self.estimate];
        for used in uses.into_iter().chain(&mut self.span) {
            if used.as_ref() == Some(field) {
                *used = None;
            }
        }
        true
    }

    /// Gives a field another name.
    ///
    /// # Errors
    ///
    /// An unknown field, and more text than the limits allow.
    pub fn rename_field(&mut self, field: &Id, name: &str) -> Result<(), ModelError> {
        let at = self.field_place(field)?;
        self.change(|list| {
            name.clone_into(&mut list.fields[at].name);
            Ok(())
        })
    }

    /// Moves a field by some places. The first one stays the first.
    pub fn move_field(&mut self, field: &Id, by: i32) -> bool {
        let Ok(at @ 1..) = self.field_place(field) else {
            return false;
        };
        let to = at.saturating_add_signed(by as isize);
        let to = to.clamp(1, self.fields.len() - 1);
        let moved = self.fields.remove(at);
        self.fields.insert(to, moved);
        to != at
    }

    /// Sets the width of a field in a table, within the limits.
    pub fn set_width(&mut self, field: &Id, width: f32) -> bool {
        match self.field_place(field) {
            Ok(at) if width.is_finite() => {
                self.fields[at].width = width.clamp(WIDTHS[0], WIDTHS[1]);
                true
            }
            _ => false,
        }
    }

    /// Lets a field hold something else. What the records have in it is read anew and falls away where
    /// it cannot be; a field that becomes a choice offers what stood in it.
    ///
    /// # Errors
    ///
    /// An unknown field, the first one, and more choices than the limits allow.
    pub fn set_kind(&mut self, field: &Id, kind: FieldKind) -> Result<(), ModelError> {
        let at = self.field_place(field)?;
        if at == 0 {
            return Err(ModelError::InvalidDomain);
        }
        self.change(|list| {
            let old = list.fields[at].clone();
            let texts: Vec<Option<String>> = list
                .records
                .iter()
                .map(|record| Some(old.write(record.values.get(field)?, '.')))
                .collect();
            list.fields[at].kind = kind;
            let mark = list.mark.clone();
            if let FieldKind::Choice(choices) = &mut list.fields[at].kind {
                for text in texts.iter().flatten().map(|text| text.trim()) {
                    let same = |c: &RecordChoice| c.name.to_lowercase() == text.to_lowercase();
                    if !text.is_empty() && !choices.iter().any(same) {
                        choices.push(new_choice(choices, text, &mark));
                    }
                }
            }
            let new = list.fields[at].clone();
            for (record, text) in list.records.iter_mut().zip(texts) {
                let value = text.and_then(|text| new.read(&text, '.').ok().flatten());
                match value {
                    Some(value) => record.values.insert(field.clone(), value),
                    None => record.values.remove(field),
                };
            }
            // Tests are for what the field held.
            list.filters.retain(|filter| filter.field != *field);
            Ok(())
        })
    }

    /// The choices of a field, to change them.
    fn choices_mut(&mut self, field: &Id) -> Result<&mut Vec<RecordChoice>, ModelError> {
        let at = self.field_place(field)?;
        match &mut self.fields[at].kind {
            FieldKind::Choice(choices) => Ok(choices),
            _ => Err(ModelError::InvalidDomain),
        }
    }

    /// Adds a choice to a field, in the next color, or finds the one with this name.
    ///
    /// # Errors
    ///
    /// A field without choices, a name without letters, and more than the limits allow.
    pub fn add_choice(&mut self, field: &Id, name: &str) -> Result<Id, ModelError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(ModelError::InvalidDomain);
        }
        self.change(|list| {
            let mark = list.mark.clone();
            let choices = list.choices_mut(field)?;
            let same = |c: &&RecordChoice| c.name.to_lowercase() == name.to_lowercase();
            if let Some(found) = choices.iter().find(same) {
                return Ok(found.id.clone());
            }
            let choice = new_choice(choices, name, &mark);
            let id = choice.id.clone();
            choices.push(choice);
            Ok(id)
        })
    }

    /// Changes the name, the color, the limit and the rule of a choice.
    ///
    /// # Errors
    ///
    /// An unknown field or choice, a limit of no record, and more text than the limits allow.
    pub fn set_choice(&mut self, field: &Id, choice: RecordChoice) -> Result<(), ModelError> {
        self.change(|list| {
            let choices = list.choices_mut(field)?;
            match choices.iter_mut().find(|c| c.id == choice.id) {
                Some(found) => {
                    *found = choice;
                    Ok(())
                }
                None => Err(ModelError::UnknownId { id: choice.id }),
            }
        })
    }

    /// Moves a choice by some places, and with it its column.
    pub fn move_choice(&mut self, field: &Id, choice: &Id, by: i32) -> bool {
        let Ok(choices) = self.choices_mut(field) else {
            return false;
        };
        let Some(at) = choices.iter().position(|c| c.id == *choice) else {
            return false;
        };
        let to = at.saturating_add_signed(by as isize).min(choices.len() - 1);
        let moved = choices.remove(at);
        choices.insert(to, moved);
        to != at
    }

    /// Takes a choice away. Records that had it have none then.
    pub fn remove_choice(&mut self, field: &Id, choice: &Id) -> bool {
        let Ok(choices) = self.choices_mut(field) else {
            return false;
        };
        let before = choices.len();
        choices.retain(|c| c.id != *choice);
        if choices.len() == before {
            return false;
        }
        let gone = RecordValue::Choice(choice.clone());
        for record in &mut self.records {
            if record.values.get(field) == Some(&gone) {
                record.values.remove(field);
            }
        }
        for filter in &mut self.filters {
            if let FilterTest::OneOf(all) = &mut filter.test {
                all.retain(|value| value.as_ref() != Some(&gone));
            }
        }
        true
    }
}

fn new_choice(choices: &[RecordChoice], name: &str, mark: &Mark) -> RecordChoice {
    let id = free(
        &mark.start("choice"),
        choices.iter().map(|choice| &choice.id),
    );
    RecordChoice::new(id.as_str(), name, COLORS[choices.len() % COLORS.len()])
}
