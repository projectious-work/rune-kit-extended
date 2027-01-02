//! Groups of fields that repeat, such as the lines of an invoice (`form-groups`).

use super::spec::{Condition, FieldSpec, Rule};
use crate::model::base::{Id, ModelError};

/// The most rows of a group, whatever the host asks for. Every row is drawn.
pub const ROW_LIMIT: usize = 500;

/// Rows of a group that the host does not limit.
const USUAL_ROWS: usize = 100;

/// A group of fields that the user repeats in rows.
///
/// The fields of a row are fields of the form like all others. Their identity is
/// `<group>/<row>/<field>`, where `<row>` is a number that the form gives and never gives again.
/// Rules, conditions and custom functions of a field name the other fields of its row by their
/// short identity, and otherwise the fields of the form.
#[derive(Clone, Debug)]
pub struct GroupSpec {
    /// Its identity.
    pub id: Id,
    /// Its visible and accessible name, such as "Invoice lines".
    pub label: String,
    /// What one row is called, such as "Line".
    pub item: String,
    /// The fields of each row.
    pub fields: Vec<FieldSpec>,
    /// The fewest rows. A new form starts with them.
    pub min: usize,
    /// The most rows, at most [`ROW_LIMIT`].
    pub max: usize,
    /// When it is shown; `None` is always.
    pub condition: Option<Condition>,
}

impl GroupSpec {
    /// A group that starts without rows and may have up to 100.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        item: impl Into<String>,
        fields: Vec<FieldSpec>,
    ) -> GroupSpec {
        GroupSpec {
            id: Id::new(id),
            label: label.into(),
            item: item.into(),
            fields,
            min: 0,
            max: USUAL_ROWS,
            condition: None,
        }
    }

    /// The fewest and the most rows.
    pub fn rows(mut self, min: usize, max: usize) -> GroupSpec {
        self.min = min;
        self.max = max;
        self
    }

    /// Shows the group only while the condition holds. It refers to earlier fields of the form.
    pub fn visible_if(mut self, condition: Condition) -> GroupSpec {
        self.condition = Some(condition);
        self
    }

    fn has(&self, id: &Id) -> bool {
        self.fields.iter().any(|f| f.id == *id)
    }

    /// The field of a row, with its full identity and those of the fields that it names.
    pub(super) fn field(&self, field: &FieldSpec, row: u64) -> FieldSpec {
        let full = |id: &Id| {
            if self.has(id) {
                full_id(&self.id, row, id)
            } else {
                id.clone()
            }
        };
        let mut spec = field.clone();
        spec.id = full(&field.id);
        for other in spec.rules.iter_mut().filter_map(Rule::other_mut) {
            *other = full(other);
        }
        if let Some(other) = spec.condition.as_mut().and_then(Condition::other_mut) {
            *other = full(other);
        }
        spec
    }
}

/// The identity of a field in a row.
pub(super) fn full_id(group: &Id, row: u64, field: &Id) -> Id {
    Id::new(format!("{group}/{row}/{field}"))
}

/// A part of a form, in the order in which it shows.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum FormPart {
    /// One field.
    Field(FieldSpec),
    /// Fields that repeat.
    Group(GroupSpec),
}

impl From<FieldSpec> for FormPart {
    fn from(field: FieldSpec) -> FormPart {
        FormPart::Field(field)
    }
}

impl From<GroupSpec> for FormPart {
    fn from(group: GroupSpec) -> FormPart {
        FormPart::Group(group)
    }
}

/// The rows of a group in a form.
#[derive(Clone, Debug)]
pub struct GroupState {
    pub(super) spec: GroupSpec,
    /// The numbers of the rows, in order.
    pub(super) rows: Vec<u64>,
    /// The number of the next new row.
    pub(super) next: u64,
    pub(super) visible: bool,
    /// The rows that the form starts with, by the values of their fields in order.
    pub(super) start: Vec<Vec<super::spec::FieldValue>>,
}

impl GroupState {
    pub(super) fn new(spec: GroupSpec) -> GroupState {
        let first: Vec<_> = spec.fields.iter().map(FieldSpec::first_value).collect();
        GroupState {
            start: vec![first; spec.min],
            rows: Vec::new(),
            next: 1,
            visible: true,
            spec,
        }
    }

    /// The description.
    pub fn spec(&self) -> &GroupSpec {
        &self.spec
    }

    /// The numbers of the rows, in order.
    pub fn rows(&self) -> &[u64] {
        &self.rows
    }

    /// Whether the condition of the group holds.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Whether the user may add a row.
    pub fn can_add(&self) -> bool {
        self.visible && self.rows.len() < self.spec.max
    }

    /// Whether the user may remove a row.
    pub fn can_remove(&self) -> bool {
        self.visible && self.rows.len() > self.spec.min
    }

    /// The number that the next new row gets.
    pub fn next_row(&self) -> u64 {
        self.next
    }

    /// Where the row stands.
    pub(super) fn place(&self, row: u64) -> Option<usize> {
        self.rows.iter().position(|r| *r == row)
    }
}

/// Checks what the parts say about each other.
pub(super) fn validate(parts: &[FormPart]) -> Result<(), ModelError> {
    let ids = parts.iter().map(|part| match part {
        FormPart::Field(field) => &field.id,
        FormPart::Group(group) => &group.id,
    });
    let ids: Vec<&Id> = ids.collect();
    for (index, part) in parts.iter().enumerate() {
        let id = ids[index];
        if ids[..index].contains(&id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
        match part {
            FormPart::Field(field) => check(field, index, None, parts)?,
            FormPart::Group(group) => {
                // A field `<group>/1/a` of the form could not be told from one of a row.
                let inside = format!("{id}/");
                if let Some(id) = ids.iter().find(|other| other.as_str().starts_with(&inside)) {
                    return Err(ModelError::DuplicateId { id: (*id).clone() });
                }
                check_group(group, index, parts)?;
            }
        }
    }
    Ok(())
}

/// Where a field of the form itself stands among its parts.
fn place(parts: &[FormPart], id: &Id) -> Option<usize> {
    let is = |part: &FormPart| matches!(part, FormPart::Field(field) if field.id == *id);
    parts.iter().position(is)
}

fn check_group(group: &GroupSpec, index: usize, parts: &[FormPart]) -> Result<(), ModelError> {
    if group.max > ROW_LIMIT || group.min > group.max {
        return Err(ModelError::LimitExceeded { limit: "form_rows" });
    }
    if let Some(other) = group.condition.as_ref().and_then(Condition::other) {
        let at = place(parts, other).ok_or_else(|| ModelError::UnknownId { id: other.clone() })?;
        if at >= index {
            return Err(ModelError::OutOfOrder { index });
        }
    }
    for (at, field) in group.fields.iter().enumerate() {
        if group.fields[..at].iter().any(|f| f.id == field.id) {
            return Err(ModelError::DuplicateId {
                id: field.id.clone(),
            });
        }
        check(field, index, Some((group, at)), parts)?;
    }
    Ok(())
}

/// Checks the fields that a field names. `row` is its group and its place in there.
fn check(
    field: &FieldSpec,
    index: usize,
    row: Option<(&GroupSpec, usize)>,
    parts: &[FormPart],
) -> Result<(), ModelError> {
    // The place in the row, or else the one in the form.
    let find = |id: &Id| {
        let beside = row.and_then(|(group, _)| group.fields.iter().position(|f| f.id == *id));
        match (beside, place(parts, id)) {
            (Some(at), _) => Ok((true, at)),
            (None, Some(at)) => Ok((false, at)),
            (None, None) => Err(ModelError::UnknownId { id: id.clone() }),
        }
    };
    for other in field.rules.iter().filter_map(Rule::other) {
        find(other)?;
    }
    if let Some(other) = field.condition.as_ref().and_then(Condition::other) {
        let (beside, at) = find(other)?;
        let own = if beside {
            row.map_or(index, |(_, at)| at)
        } else {
            index
        };
        if at >= own {
            return Err(ModelError::OutOfOrder { index: own });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "group_tests.rs"]
// A test may stop at a value that is not there.
#[allow(clippy::unwrap_used)]
mod tests;
