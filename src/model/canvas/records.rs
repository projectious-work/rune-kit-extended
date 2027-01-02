//! Records: one list of entries that shows as a table, as columns of cards or as a time line.

use std::collections::{BTreeMap, HashSet};

use super::drawing::Mark;
use crate::model::base::{Id, ModelError};

mod change;
mod day;
mod exchanged;
mod field;
mod joint;
mod shown;
mod span;
#[cfg(test)]
mod tests;

pub(crate) use day::month_from;
pub use day::{date_of, day_of, weekday_of};
pub use field::{FieldKind, RecordChoice, RecordField, RecordValue};
pub use shown::{FilterTest, RecordFilter, RecordGroup, RecordLoad, RecordSort};
pub use span::TimeScale;

/// The most fields of a list.
const FIELDS: usize = 60;
/// The most records of a list.
const RECORDS: usize = 5_000;
/// The most orders and the most filters at once.
const RULES: usize = 20;
/// The most bytes of all texts of a list together.
const BYTES: usize = 4_000_000;

/// How the records show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Layout {
    /// A line for each record.
    #[default]
    Table,
    /// A column of cards for each state.
    Columns,
    /// A bar from the start to the end of each record.
    Timeline,
}

/// One entry of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// Its identity.
    pub id: Id,
    /// What stands in its fields; a field without a value is not listed.
    pub values: BTreeMap<Id, RecordValue>,
}

/// A list of entries with fields. The three layouts show the same records; the filters, the orders and
/// the groups apply to each of them.
///
/// ```
/// use rune_kit_extended::model::base::Id;
/// use rune_kit_extended::model::canvas::{
///     FieldKind, Hue, Layout, RecordChoice, RecordField, RecordValue, Records, day_of,
/// };
///
/// let states = vec![
///     RecordChoice::new("open", "Open", Hue::Gray),
///     RecordChoice::new("done", "Done", Hue::Green),
/// ];
/// let mut list = Records::new(
///     "Move to the new office",
///     vec![
///         RecordField::new("name", "Name", FieldKind::Text),
///         RecordField::new("state", "State", FieldKind::Choice(states)),
///         RecordField::new("start", "Start", FieldKind::Date),
///     ],
/// )?;
/// let boxes = list.add("Pack the boxes", None)?;
/// list.set(&boxes, &Id::new("state"), Some(RecordValue::Choice(Id::new("open"))))?;
/// let day = day_of(2026, 3, 2).map(RecordValue::Date);
/// list.set(&boxes, &Id::new("start"), day)?;
/// list.layout = Layout::Timeline;
/// assert_eq!(list.shown().count(), 1);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Records {
    /// Its title.
    pub title: String,
    /// How it shows.
    pub layout: Layout,
    /// The field whose values are the columns of cards. A choice, a person or a check.
    pub columns: Option<Id>,
    /// The field whose values are headings over the records: sections of a table and of a time line,
    /// lanes across the columns of cards.
    pub sections: Option<Id>,
    /// The fields in whose order the records stand, the first one first. Without one they stand as the
    /// user put them.
    pub sorts: Vec<RecordSort>,
    /// What a record has to meet to be seen, all of it.
    pub filters: Vec<RecordFilter>,
    /// The fields with the first and the last day of a bar in the time line.
    pub span: [Option<Id>; 2],
    /// The field with a number that says how much work a record is. Cards show it, and columns add it up.
    pub estimate: Option<Id>,
    /// How much time the time line shows.
    pub scale: TimeScale,
    fields: Vec<RecordField>,
    records: Vec<Record>,
    /// What names of new entries hold where several people change the list.
    mark: Mark,
}

/// Refuses a list in which an identity stands twice.
fn unique<'a>(ids: impl Iterator<Item = &'a Id>) -> Result<(), ModelError> {
    let mut known = HashSet::new();
    for id in ids {
        if !known.insert(id) {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
    }
    Ok(())
}

impl Records {
    pub(super) fn mark(&self) -> &Mark {
        &self.mark
    }

    /// Lets the names of new entries, fields and choices hold what the canvas says.
    pub(super) fn set_mark(&mut self, mark: &Mark) {
        self.mark = mark.clone();
    }

    /// The size that a new one has, in points of the drawing.
    pub const USUAL: [f32; 2] = [720.0, 420.0];

    /// A list with these fields and no record. The first field names the records and holds a text. The
    /// columns are those of the first choice, and the time line goes from the first date to the second.
    ///
    /// # Errors
    ///
    /// No field, a first one that holds no text, an identity that stands twice, and more than the
    /// limits allow.
    pub fn new(title: impl Into<String>, fields: Vec<RecordField>) -> Result<Records, ModelError> {
        if fields.is_empty() {
            return Err(ModelError::InvalidDomain);
        }
        let choice = |field: &&RecordField| matches!(field.kind, FieldKind::Choice(_));
        let mut dates = fields.iter().filter(|f| f.kind == FieldKind::Date);
        let mut date = || dates.next().map(|field| field.id.clone());
        let out = Records {
            title: title.into(),
            columns: fields.iter().find(choice).map(|field| field.id.clone()),
            span: [date(), date()],
            fields,
            ..Records::default()
        };
        out.check()?;
        Ok(out)
    }

    /// This list with other fields and records, as a file has them.
    pub(super) fn with_parts(
        mut self,
        fields: Vec<RecordField>,
        records: Vec<Record>,
    ) -> Result<Records, ModelError> {
        // All at once, as each single change looks at the whole list.
        self.fields = fields;
        self.records = records;
        self.check()?;
        Ok(self)
    }

    /// The fields, first the one that names the records.
    pub fn fields(&self) -> &[RecordField] {
        &self.fields
    }

    /// The records as the user put them, also those that a filter hides.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// The field with this identity.
    pub fn field(&self, id: &Id) -> Option<&RecordField> {
        self.fields.iter().find(|field| field.id == *id)
    }

    /// The record with this identity.
    pub fn record(&self, id: &Id) -> Option<&Record> {
        self.records.iter().find(|record| record.id == *id)
    }

    /// The name of a record, which its first field holds.
    pub fn name_of<'a>(&self, record: &'a Record) -> &'a str {
        let first = self.fields.first().and_then(|f| record.values.get(&f.id));
        match first {
            Some(RecordValue::Text(text)) => text,
            _ => "",
        }
    }

    /// The field that gives the columns of cards, if it is there and can.
    pub fn column_field(&self) -> Option<&RecordField> {
        self.grouping(self.columns.as_ref())
    }

    /// The field that gives the sections, if it is there and can.
    pub fn section_field(&self) -> Option<&RecordField> {
        self.grouping(self.sections.as_ref())
    }

    /// The field that says how much work a record is, if it is there and holds a number.
    pub fn estimate_field(&self) -> Option<&RecordField> {
        let field = self.field(self.estimate.as_ref()?);
        field.filter(|field| field.kind == FieldKind::Number)
    }

    fn grouping(&self, id: Option<&Id>) -> Option<&RecordField> {
        self.field(id?).filter(|field| field.groups())
    }

    /// Refuses more than the limits allow.
    pub(super) fn check(&self) -> Result<(), ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if self.fields.len() > FIELDS {
            return limit("canvas_fields");
        }
        if self.records.len() > RECORDS {
            return limit("canvas_records");
        }
        if self.sorts.len() > RULES || self.filters.len() > RULES {
            return limit("canvas_rules");
        }
        if self
            .fields
            .first()
            .is_some_and(|f| f.kind != FieldKind::Text)
        {
            return Err(ModelError::InvalidDomain);
        }
        unique(self.fields.iter().map(|field| &field.id))?;
        unique(self.records.iter().map(|record| &record.id))?;
        let mut bytes = self.title.len();
        for field in &self.fields {
            field.check()?;
            bytes += field.name.len();
            bytes += field
                .choices()
                .iter()
                .map(|c| c.name.len() + c.rule.len())
                .sum::<usize>();
        }
        let by_id: BTreeMap<&Id, &RecordField> = self.fields.iter().map(|f| (&f.id, f)).collect();
        for record in &self.records {
            for (id, value) in &record.values {
                let Some(field) = by_id.get(id) else {
                    return Err(ModelError::UnknownId { id: id.clone() });
                };
                field.takes(value)?;
                bytes += match value {
                    RecordValue::Text(text) | RecordValue::Person(text) => text.len(),
                    RecordValue::Tasks(tasks) => tasks.iter().map(|task| task.text.len()).sum(),
                    _ => 0,
                };
            }
        }
        if bytes > BYTES {
            return limit("canvas_text");
        }
        Ok(())
    }
}
