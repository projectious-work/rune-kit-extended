//! Which records show, in which order and in which groups.

use std::cmp::Ordering;

use super::{FieldKind, Record, RecordField, RecordValue, Records};
use crate::model::base::Id;
use crate::model::canvas::Hue;

/// A field in whose order the records stand. Records without a value stand last in both directions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordSort {
    /// The field.
    pub field: Id,
    /// Whether the greatest value stands first.
    pub falling: bool,
}

/// What a record has to meet to be seen.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FilterTest {
    /// The text of the field holds this one, whatever its letters are, large or small.
    Contains(String),
    /// The value is one of these; `None` stands for a field without a value.
    OneOf(Vec<Option<RecordValue>>),
    /// The value is not below the first and not above the second.
    Between([Option<RecordValue>; 2]),
}

/// A test of one field.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordFilter {
    /// The field.
    pub field: Id,
    /// The test.
    pub test: FilterTest,
}

/// Records that belong together, because they have the same value in a field.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordGroup {
    /// The value; `None` for the records without one.
    pub value: Option<RecordValue>,
    /// The color of a choice.
    pub color: Option<Hue>,
    /// The name of the choice or the person; empty where there is no value, and for a check.
    pub name: String,
}

/// How full a column is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecordLoad {
    /// How many records stand there, also those that a filter hides.
    pub count: usize,
    /// How many should stand there at most.
    pub limit: Option<u32>,
    /// All of their estimates together, if the list has a field for them.
    pub estimate: Option<f64>,
}

impl RecordLoad {
    /// Whether more records stand there than should.
    pub fn is_over(&self) -> bool {
        self.limit.is_some_and(|limit| self.count > limit as usize)
    }
}

/// The value in a field; a check that is not set says no.
fn value_in(record: &Record, field: &RecordField) -> Option<RecordValue> {
    let own = record.values.get(&field.id).cloned();
    match field.kind {
        FieldKind::Check => own.or(Some(RecordValue::Check(false))),
        _ => own,
    }
}

impl Records {
    fn passes(&self, record: &Record) -> bool {
        self.filters.iter().all(|filter| {
            // What asks for a field that is gone asks for nothing.
            let Some(field) = self.field(&filter.field) else {
                return true;
            };
            let value = value_in(record, field);
            match &filter.test {
                FilterTest::Contains(part) => {
                    let part = part.trim().to_lowercase();
                    let text = value.map(|value| field.write(&value, '.'));
                    part.is_empty() || text.is_some_and(|t| t.to_lowercase().contains(&part))
                }
                FilterTest::OneOf(all) => all.is_empty() || all.contains(&value),
                FilterTest::Between([None, None]) => true,
                FilterTest::Between([low, high]) => value.is_some_and(|value| {
                    let to = |edge: &RecordValue| value.compared(edge, field);
                    low.as_ref().is_none_or(|low| to(low) != Ordering::Less)
                        && high
                            .as_ref()
                            .is_none_or(|high| to(high) != Ordering::Greater)
                }),
            }
        })
    }

    /// The records that pass the filters, in the order of the sorts. Equal ones stand as the user put
    /// them.
    pub fn shown(&self) -> impl ExactSizeIterator<Item = &Record> {
        let mut out: Vec<&Record> = self.records.iter().filter(|r| self.passes(r)).collect();
        let sorts: Vec<(&RecordField, bool)> = self
            .sorts
            .iter()
            .filter_map(|sort| Some((self.field(&sort.field)?, sort.falling)))
            .collect();
        if !sorts.is_empty() {
            out.sort_by(|a, b| {
                let orders = sorts.iter().map(|(field, falling)| {
                    let of = |record: &Record| value_in(record, field);
                    match (of(a), of(b)) {
                        (Some(a), Some(b)) => {
                            let order = a.compared(&b, field);
                            if *falling { order.reverse() } else { order }
                        }
                        (None, None) => Ordering::Equal,
                        (None, _) => Ordering::Greater,
                        (_, None) => Ordering::Less,
                    }
                });
                orders.fold(Ordering::Equal, Ordering::then)
            });
        }
        out.into_iter()
    }

    /// The groups by a field: each choice of the field in its order, or each person by name, and the
    /// records without a value where there are some.
    pub fn groups_by(&self, field: &RecordField) -> Vec<RecordGroup> {
        let plain = |value: Option<RecordValue>, name: String| RecordGroup {
            value,
            color: None,
            name,
        };
        let mut out: Vec<RecordGroup> = match &field.kind {
            FieldKind::Choice(choices) => {
                let of = |choice: &super::RecordChoice| RecordGroup {
                    value: Some(RecordValue::Choice(choice.id.clone())),
                    color: Some(choice.color),
                    name: choice.name.clone(),
                };
                choices.iter().map(of).collect()
            }
            FieldKind::Check => {
                let of = |yes| plain(Some(RecordValue::Check(yes)), String::new());
                return vec![of(false), of(true)];
            }
            _ => {
                let mut names: Vec<&str> = Vec::new();
                for record in &self.records {
                    if let Some(RecordValue::Person(name)) = record.values.get(&field.id) {
                        names.push(name);
                    }
                }
                names.sort_by_key(|name| (name.to_lowercase(), *name));
                names.dedup();
                let of =
                    |name: &str| plain(Some(RecordValue::Person(name.to_owned())), name.to_owned());
                names.into_iter().map(of).collect()
            }
        };
        let missing = |record: &Record| !record.values.contains_key(&field.id);
        if out.is_empty() || self.records.iter().any(missing) {
            out.push(plain(None, String::new()));
        }
        out
    }

    /// How full the group of a field is. A filter does not make a full column look empty.
    pub fn load(&self, field: &RecordField, group: &RecordGroup) -> RecordLoad {
        let members = || {
            let all = self.records.iter();
            all.filter(|record| self.belongs(record, field, group))
        };
        let limit = match &group.value {
            Some(RecordValue::Choice(id)) => field.choice(id).and_then(|choice| choice.limit),
            _ => None,
        };
        let sum = |estimate: &RecordField| {
            let own = |record: &Record| match record.values.get(&estimate.id) {
                Some(RecordValue::Number(number)) => Some(*number),
                _ => None,
            };
            members().filter_map(own).fold(0.0, |sum, own| sum + own)
        };
        RecordLoad {
            count: members().count(),
            limit,
            estimate: self.estimate_field().map(sum),
        }
    }

    /// Whether a record belongs to a group by this field.
    pub fn belongs(&self, record: &Record, field: &RecordField, group: &RecordGroup) -> bool {
        value_in(record, field) == group.value
    }
}
