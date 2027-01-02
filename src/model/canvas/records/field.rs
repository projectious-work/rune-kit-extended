//! The fields of records and what stands in them.

use std::cmp::Ordering;

use super::day::{DAYS, read_day, write_day};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::Hue;
use crate::model::canvas::card::{CardTask, TASKS};
use crate::model::canvas::element::TEXT;

/// The most choices of one field.
const CHOICES: usize = 100;
/// The most records that a column can ask for, and the most bytes of its rule.
const LIMIT: u32 = 5_000;
const RULE: usize = 2_000;
/// How a step that is done begins as a text, and one that is not.
const TICKED: [&str; 2] = ["[x] ", "[ ] "];
/// The least and the greatest width of a field in a table, in points of the drawing.
pub(super) const WIDTHS: [f32; 2] = [64.0, 800.0];

/// One of the values that a field offers, such as a state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordChoice {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// Its color.
    pub color: Hue,
    /// How many records should stand in its column at most. More of them are allowed, and the column says
    /// so.
    pub limit: Option<u32>,
    /// What has to be true before a record stands there, such as "done means tested". It can be empty.
    pub rule: String,
}

impl RecordChoice {
    /// A choice with this name and color.
    pub fn new(id: impl Into<String>, name: impl Into<String>, color: Hue) -> RecordChoice {
        RecordChoice {
            id: Id::new(id),
            name: name.into(),
            color,
            limit: None,
            rule: String::new(),
        }
    }

    /// The same with the most records that its column should hold.
    #[must_use]
    pub fn limited(mut self, limit: u32) -> RecordChoice {
        self.limit = Some(limit);
        self
    }

    /// The same with a rule for its column.
    #[must_use]
    pub fn ruled(mut self, rule: impl Into<String>) -> RecordChoice {
        self.rule = rule.into();
        self
    }

    fn check(&self) -> Result<(), ModelError> {
        if self
            .limit
            .is_some_and(|limit| !(1..=LIMIT).contains(&limit))
        {
            return Err(ModelError::InvalidDomain);
        }
        if self.rule.len() > RULE {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_rule",
            });
        }
        Ok(())
    }
}

/// What a field holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldKind {
    /// A text.
    #[default]
    Text,
    /// A number.
    Number,
    /// A day.
    Date,
    /// One of these.
    Choice(Vec<RecordChoice>),
    /// The name of a person.
    Person,
    /// Yes or no.
    Check,
    /// Steps that are done or not.
    Tasks,
}

/// A field that each record has.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordField {
    /// Its identity.
    pub id: Id,
    /// Its name.
    pub name: String,
    /// What it holds.
    pub kind: FieldKind,
    /// The width of its column in a table, in points of the drawing.
    pub width: f32,
}

impl RecordField {
    /// A field of the usual width.
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: FieldKind) -> RecordField {
        let width = match kind {
            FieldKind::Text => 220.0,
            FieldKind::Check => 96.0,
            _ => 132.0,
        };
        RecordField {
            id: Id::new(id),
            name: name.into(),
            kind,
            width,
        }
    }

    /// The choices, if it has some.
    pub fn choices(&self) -> &[RecordChoice] {
        match &self.kind {
            FieldKind::Choice(choices) => choices,
            _ => &[],
        }
    }

    /// The choice with this identity.
    pub fn choice(&self, id: &Id) -> Option<&RecordChoice> {
        self.choices().iter().find(|choice| choice.id == *id)
    }

    /// Whether records can stand in groups by this field.
    pub fn groups(&self) -> bool {
        matches!(
            self.kind,
            FieldKind::Choice(_) | FieldKind::Person | FieldKind::Check
        )
    }

    /// Reads what somebody wrote into this field. `Ok(None)` empties it. A choice is found by its
    /// name, and `decimal` is the sign before the places of a number.
    ///
    /// # Errors
    ///
    /// A text that this field cannot hold.
    pub fn read(&self, text: &str, decimal: char) -> Result<Option<RecordValue>, ModelError> {
        let short = text.trim();
        if short.is_empty() {
            return Ok(None);
        }
        let read = match &self.kind {
            FieldKind::Text => Some(RecordValue::Text(text.to_owned())),
            FieldKind::Person => Some(RecordValue::Person(short.to_owned())),
            FieldKind::Number => read_number(short, decimal).map(RecordValue::Number),
            FieldKind::Date => read_day(short).map(RecordValue::Date),
            FieldKind::Choice(choices) => {
                let lower = short.to_lowercase();
                let found = choices.iter().find(|c| c.name.to_lowercase() == lower);
                found.map(|choice| RecordValue::Choice(choice.id.clone()))
            }
            FieldKind::Check => match short.to_lowercase().as_str() {
                "x" | "1" | "true" | "✓" => Some(RecordValue::Check(true)),
                "0" | "false" => return Ok(None),
                _ => None,
            },
            FieldKind::Tasks => Some(RecordValue::Tasks(read_tasks(short))),
        };
        read.map(Some).ok_or(ModelError::InvalidDomain)
    }

    /// A value as plain text, which [`RecordField::read`] understands.
    pub fn write(&self, value: &RecordValue, decimal: char) -> String {
        match value {
            RecordValue::Text(text) | RecordValue::Person(text) => text.clone(),
            RecordValue::Number(number) => {
                number.to_string().replacen('.', &decimal.to_string(), 1)
            }
            RecordValue::Date(day) => write_day(*day),
            RecordValue::Choice(id) => self.choice(id).map_or_else(String::new, |c| c.name.clone()),
            RecordValue::Check(yes) => if *yes { "x" } else { "" }.to_owned(),
            RecordValue::Tasks(tasks) => write_tasks(tasks),
        }
    }

    /// Whether the field can hold this value.
    pub(super) fn takes(&self, value: &RecordValue) -> Result<(), ModelError> {
        let fits = match (&self.kind, value) {
            (FieldKind::Text, RecordValue::Text(text))
            | (FieldKind::Person, RecordValue::Person(text)) => {
                if text.len() > TEXT {
                    return Err(ModelError::LimitExceeded {
                        limit: "canvas_text",
                    });
                }
                true
            }
            (FieldKind::Number, RecordValue::Number(number)) => {
                if !number.is_finite() {
                    return Err(ModelError::NonFinite { index: 0 });
                }
                true
            }
            (FieldKind::Date, RecordValue::Date(day)) => (DAYS[0]..=DAYS[1]).contains(day),
            (FieldKind::Choice(_), RecordValue::Choice(id)) => {
                if self.choice(id).is_none() {
                    return Err(ModelError::UnknownId { id: id.clone() });
                }
                true
            }
            (FieldKind::Check, RecordValue::Check(_)) => true,
            (FieldKind::Tasks, RecordValue::Tasks(tasks)) => {
                let bytes: usize = tasks.iter().map(|task| task.text.len()).sum();
                if tasks.len() > TASKS || bytes > TEXT {
                    return Err(ModelError::LimitExceeded {
                        limit: "canvas_card",
                    });
                }
                true
            }
            _ => false,
        };
        fits.then_some(()).ok_or(ModelError::InvalidDomain)
    }

    pub(super) fn check(&self) -> Result<(), ModelError> {
        if !self.width.is_finite() {
            return Err(ModelError::NonFinite { index: 0 });
        }
        if !(WIDTHS[0]..=WIDTHS[1]).contains(&self.width) {
            return Err(ModelError::InvalidDomain);
        }
        let choices = self.choices();
        if choices.len() > CHOICES {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_choices",
            });
        }
        choices.iter().try_for_each(RecordChoice::check)?;
        super::unique(choices.iter().map(|choice| &choice.id))
    }
}

/// What stands in a field of a record.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum RecordValue {
    /// A text.
    Text(String),
    /// A number.
    Number(f64),
    /// A day, as the count of days since 1970-01-01.
    Date(i64),
    /// The choice with this identity.
    Choice(Id),
    /// The name of a person.
    Person(String),
    /// Yes or no. A record without the value counts as no.
    Check(bool),
    /// Steps that are done or not.
    Tasks(Vec<CardTask>),
}

impl RecordValue {
    /// Whether it says as little as no value.
    pub(super) fn is_empty(&self) -> bool {
        match self {
            RecordValue::Text(text) | RecordValue::Person(text) => text.trim().is_empty(),
            RecordValue::Check(yes) => !yes,
            RecordValue::Tasks(tasks) => tasks.is_empty(),
            _ => false,
        }
    }

    /// The order of two values of a field: choices as the field lists them, texts by their letters
    /// without a difference between large and small ones, steps by the share that is done.
    pub(super) fn compared(&self, other: &RecordValue, field: &RecordField) -> Ordering {
        let place = |id: &Id| field.choices().iter().position(|c| c.id == *id);
        match (self, other) {
            (RecordValue::Number(a), RecordValue::Number(b)) => a.total_cmp(b),
            (RecordValue::Date(a), RecordValue::Date(b)) => a.cmp(b),
            (RecordValue::Choice(a), RecordValue::Choice(b)) => place(a).cmp(&place(b)),
            (RecordValue::Check(a), RecordValue::Check(b)) => a.cmp(b),
            (RecordValue::Tasks(a), RecordValue::Tasks(b)) => {
                let done = |all: &[CardTask]| all.iter().filter(|task| task.done).count();
                // The shares as whole numbers: both by the product of the two counts.
                (done(a) * b.len()).cmp(&(done(b) * a.len()))
            }
            (RecordValue::Text(a), RecordValue::Text(b))
            | (RecordValue::Person(a), RecordValue::Person(b)) => {
                a.to_lowercase().cmp(&b.to_lowercase())
            }
            _ => Ordering::Equal,
        }
    }
}

/// Reads a number with this sign before its places. The other sign and spaces between its digits are
/// those that stand between groups of three.
fn read_number(text: &str, decimal: char) -> Option<f64> {
    let group = if decimal == ',' { '.' } else { ',' };
    let plain: String = text
        .chars()
        .filter(|c| *c != group && !c.is_whitespace())
        .map(|c| if c == decimal { '.' } else { c })
        .collect();
    // Words such as `inf` and `nan` are numbers for Rust, but not for people.
    let digits = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E');
    let number = plain.chars().all(digits).then(|| plain.parse::<f64>().ok());
    number.flatten().filter(|number| number.is_finite())
}

/// Steps, one in each line. A line without the sign of a step is one that is not done.
pub(super) fn read_tasks(text: &str) -> Vec<CardTask> {
    let [done, open] = TICKED;
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let read = |line: &str| {
        let ticked = line
            .get(..done.len())
            .filter(|start| start.eq_ignore_ascii_case(done));
        let rest = line.strip_prefix(open).unwrap_or(line);
        CardTask {
            text: ticked
                .map_or(rest, |_| &line[done.len()..])
                .trim()
                .to_owned(),
            done: ticked.is_some(),
        }
    };
    lines.map(read).collect()
}

pub(super) fn write_tasks(tasks: &[CardTask]) -> String {
    let line = |task: &CardTask| {
        // A step is one line, so that it can be read again.
        let sign = TICKED[usize::from(!task.done)];
        format!("{sign}{}", task.text.replace('\n', " "))
    };
    tasks.iter().map(line).collect::<Vec<_>>().join("\n")
}
