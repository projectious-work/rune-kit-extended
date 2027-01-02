//! What a form is made of: fields, their values, rules and conditions.

use std::fmt;
use std::sync::Arc;

use super::number::Number;
use super::state::{FieldState, Row};
use crate::model::base::Id;

/// The value of a field. Its debug output leaves typed text out, which may be a secret.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldValue {
    /// Typed text, also of a secret field.
    Text(String),
    /// A check box.
    Flag(bool),
    /// The chosen option, or none yet.
    Choice(Option<Id>),
}

impl fmt::Debug for FieldValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Not even its length: that tells something about a password.
            FieldValue::Text(text) if text.is_empty() => f.write_str("Text(empty)"),
            FieldValue::Text(_) => f.write_str("Text(hidden)"),
            FieldValue::Flag(set) => f.debug_tuple("Flag").field(set).finish(),
            FieldValue::Choice(choice) => f.debug_tuple("Choice").field(choice).finish(),
        }
    }
}

impl FieldValue {
    /// Whether nothing is entered. A check box that is not set counts as empty, so that
    /// `Required` asks for consent.
    pub(super) fn is_empty(&self) -> bool {
        match self {
            FieldValue::Text(text) => text.is_empty(),
            FieldValue::Flag(set) => !set,
            FieldValue::Choice(choice) => choice.is_none(),
        }
    }
}

/// One option of a choice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceOption {
    /// What [`FieldValue::Choice`] holds.
    pub id: Id,
    /// What the user reads.
    pub label: String,
}

/// What a field takes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldKind {
    /// One line of text.
    Text,
    /// One line of text that is not shown.
    Secret,
    /// Yes or no.
    Flag,
    /// One of a few options, all in view.
    Choice(Vec<ChoiceOption>),
    /// One of several options, in a list that opens.
    List(Vec<ChoiceOption>),
    /// Several lines of text.
    Lines,
    /// A day. Its value is a text `YYYY-MM-DD`; any other text is a date that is not complete.
    Date,
    /// A number. Its value is a text that [`Number::parse`] reads, such as `-12.50`, whatever
    /// separators the user types; any other text is no number.
    Number,
}

impl FieldKind {
    /// The value of an empty field of this kind.
    pub(super) fn empty(&self) -> FieldValue {
        match self {
            FieldKind::Text
            | FieldKind::Secret
            | FieldKind::Lines
            | FieldKind::Date
            | FieldKind::Number => FieldValue::Text(String::new()),
            FieldKind::Flag => FieldValue::Flag(false),
            FieldKind::Choice(_) | FieldKind::List(_) => FieldValue::Choice(None),
        }
    }

    /// Whether the value fits the kind.
    pub(crate) fn takes(&self, value: &FieldValue) -> bool {
        match (self, value) {
            (
                FieldKind::Text
                | FieldKind::Secret
                | FieldKind::Lines
                | FieldKind::Date
                | FieldKind::Number,
                FieldValue::Text(_),
            )
            | (FieldKind::Flag, FieldValue::Flag(_))
            | (FieldKind::Choice(_) | FieldKind::List(_), FieldValue::Choice(None)) => true,
            (
                FieldKind::Choice(options) | FieldKind::List(options),
                FieldValue::Choice(Some(id)),
            ) => options.iter().any(|option| option.id == *id),
            _ => false,
        }
    }

    /// Whether the value is typed, so that leaving the field, not each change, ends the input.
    pub(super) fn is_typed(&self) -> bool {
        matches!(
            self,
            FieldKind::Text
                | FieldKind::Secret
                | FieldKind::Lines
                | FieldKind::Date
                | FieldKind::Number
        )
    }

    /// The error that the kind itself finds in a value that is not empty, before any rule.
    pub(super) fn check(&self, value: &FieldValue) -> Option<FieldError> {
        match (self, value) {
            (FieldKind::Date, FieldValue::Text(text)) if !is_day(text) => {
                Some(FieldError::IncompleteDate)
            }
            (FieldKind::Number, FieldValue::Text(text)) if Number::parse(text).is_none() => {
                Some(FieldError::NotNumber)
            }
            _ => None,
        }
    }
}

/// Whether the text is a day of the calendar, written `YYYY-MM-DD`. It stands here because
/// `model.time` is not compiled with `patterns` alone.
pub(super) fn is_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    let digits = |range: std::ops::Range<usize>| {
        let part = bytes.get(range)?;
        let whole = part.iter().all(u8::is_ascii_digit);
        whole.then(|| part.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
    };
    let marks = bytes.len() == 10 && bytes[4] == b'-' && bytes[7] == b'-';
    let (Some(year), Some(month), Some(day), true) =
        (digits(0..4), digits(5..7), digits(8..10), marks)
    else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=last).contains(&day)
}

/// The values that a custom rule or condition may read: those of the visible fields. In a row of a
/// group, the fields of that row are found by their short identity.
#[derive(Clone, Copy)]
pub struct Values<'a> {
    fields: &'a [FieldState],
    row: Option<&'a Row>,
}

impl<'a> Values<'a> {
    pub(super) fn of(fields: &'a [FieldState]) -> Values<'a> {
        Values { fields, row: None }
    }

    /// The values as the field `field` reads them.
    pub(super) fn seen_by(fields: &'a [FieldState], field: &'a FieldState) -> Values<'a> {
        Values {
            fields,
            row: field.row(),
        }
    }

    /// The value of a visible field.
    pub fn get(&self, id: &str) -> Option<&'a FieldValue> {
        let beside = |f: &&FieldState| {
            let own = f.row();
            own.is_some() && own == self.row && f.short_id().as_str() == id
        };
        let mut fields = self.fields.iter();
        let field = self
            .row
            .and_then(|_| self.fields.iter().find(beside))
            .or_else(|| fields.find(|f| f.spec().id.as_str() == id));
        field.filter(|f| f.visible()).map(FieldState::value)
    }

    /// The rows of a visible group in order, each with the values of its fields. A rule can add
    /// them up.
    pub fn rows(&self, group: &str) -> Vec<Values<'a>> {
        let mut out: Vec<Values<'a>> = Vec::new();
        for field in self.fields {
            let row = field.row().filter(|r| r.group.as_str() == group);
            if row.is_some() && out.last().is_none_or(|last| last.row != row) {
                out.push(Values {
                    fields: self.fields,
                    row,
                });
            }
        }
        out
    }

    /// The text of a visible field, or the empty text.
    pub fn text(&self, id: &str) -> &str {
        match self.get(id) {
            Some(FieldValue::Text(text)) => text,
            _ => "",
        }
    }
}

/// Why a field is not accepted. The view turns it into a text of its `Messages`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldError {
    /// Nothing is entered.
    Required,
    /// Fewer characters than `min`.
    TooShort {
        /// The smallest number of characters.
        min: usize,
    },
    /// More characters than `max`.
    TooLong {
        /// The largest number of characters.
        max: usize,
    },
    /// No email address.
    Email,
    /// Not the same as the other field.
    Differs {
        /// The field to repeat.
        other: Id,
    },
    /// No date of the form `YYYY-MM-DD`.
    Date,
    /// A date before the date of the other field.
    DateBefore {
        /// The field with the earliest allowed date.
        other: Id,
    },
    /// Some parts of a date are missing, or no calendar has the day.
    IncompleteDate,
    /// The text of a number says none.
    NotNumber,
    /// A number below the least one.
    TooSmall {
        /// The least number.
        min: Number,
    },
    /// A number above the greatest one.
    TooLarge {
        /// The greatest number.
        max: Number,
    },
    /// A day before the first one.
    TooEarly {
        /// The first day, `YYYY-MM-DD`.
        first: String,
    },
    /// A day after the last one.
    TooLate {
        /// The last day, `YYYY-MM-DD`.
        last: String,
    },
    /// The text of a custom rule.
    Custom(String),
    /// The text of a check or of the host.
    Rejected(String),
    /// A check could not be made; the text says why.
    CheckFailed(String),
}

/// A custom rule: the value and the other values; `Some` is the error text.
type Test = Arc<dyn Fn(&FieldValue, &Values<'_>) -> Option<String> + Send + Sync>;

/// A custom condition over the earlier fields.
type Holds = Arc<dyn Fn(&Values<'_>) -> bool + Send + Sync>;

/// What a value has to fulfil. An empty value fails only `Required`.
#[derive(Clone)]
#[non_exhaustive]
pub enum Rule {
    /// Something is entered, chosen or checked.
    Required,
    /// At least so many characters.
    MinLength(usize),
    /// At most so many characters.
    MaxLength(usize),
    /// Text, `@`, and a domain with a dot.
    Email,
    /// The same value as another field.
    SameAs(Id),
    /// A date `YYYY-MM-DD`.
    #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
    Date,
    /// A date that is not before the date of another field.
    #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
    NotBefore(Id),
    /// A number from the first to the second one, each of them included; `None` is no limit.
    Range(Option<Number>, Option<Number>),
    /// A day from the first to the second one, each of them included, as `YYYY-MM-DD`; `None` is
    /// no limit. A limit that is no day has no effect.
    Days(Option<String>, Option<String>),
    /// A rule of the host, with a name.
    Custom(String, Test),
}

impl Rule {
    /// A rule of the host.
    pub fn custom(
        name: impl Into<String>,
        test: impl Fn(&FieldValue, &Values<'_>) -> Option<String> + Send + Sync + 'static,
    ) -> Rule {
        Rule::Custom(name.into(), Arc::new(test))
    }

    /// The other field that the rule reads.
    pub(super) fn other(&self) -> Option<&Id> {
        match self {
            Rule::SameAs(other) => Some(other),
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::NotBefore(other) => Some(other),
            _ => None,
        }
    }

    pub(super) fn other_mut(&mut self) -> Option<&mut Id> {
        match self {
            Rule::SameAs(other) => Some(other),
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::NotBefore(other) => Some(other),
            _ => None,
        }
    }

    /// The error of `value`, which is not empty.
    pub(super) fn check(&self, value: &FieldValue, values: &Values<'_>) -> Option<FieldError> {
        let text = match value {
            FieldValue::Text(text) => text.as_str(),
            _ => "",
        };
        let length = text.chars().count();
        match self {
            Rule::Required => None,
            Rule::MinLength(min) => (length < *min).then_some(FieldError::TooShort { min: *min }),
            Rule::MaxLength(max) => (length > *max).then_some(FieldError::TooLong { max: *max }),
            Rule::Email => (!is_email(text)).then_some(FieldError::Email),
            Rule::SameAs(other) => {
                let differs = values.get(other.as_str()).is_some_and(|v| v != value);
                differs.then(|| FieldError::Differs {
                    other: other.clone(),
                })
            }
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::Date => crate::model::time::Date::parse(text)
                .is_none()
                .then_some(FieldError::Date),
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::NotBefore(other) => not_before(text, other, values),
            Rule::Range(min, max) => {
                let number = Number::parse(text)?;
                let small = min.filter(|min| number < *min);
                let large = || max.filter(|max| number > *max);
                let small = small.map(|min| FieldError::TooSmall { min });
                small.or_else(|| large().map(|max| FieldError::TooLarge { max }))
            }
            Rule::Days(first, last) => within_days(text, first.as_deref(), last.as_deref()),
            Rule::Custom(_, test) => test(value, values).map(FieldError::Custom),
        }
    }
}

/// Days of one form compare like their texts.
fn within_days(text: &str, first: Option<&str>, last: Option<&str>) -> Option<FieldError> {
    if !is_day(text) {
        return None;
    }
    let first = first.filter(|first| is_day(first) && text < *first);
    let last = last.filter(|last| is_day(last) && text > *last);
    let early = first.map(|first| FieldError::TooEarly {
        first: first.to_owned(),
    });
    early.or_else(|| {
        last.map(|last| FieldError::TooLate {
            last: last.to_owned(),
        })
    })
}

#[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
fn not_before(text: &str, other: &Id, values: &Values<'_>) -> Option<FieldError> {
    use crate::model::time::Date;
    let Some(date) = Date::parse(text) else {
        return Some(FieldError::Date);
    };
    let first = Date::parse(values.text(other.as_str()))?;
    (date < first).then(|| FieldError::DateBefore {
        other: other.clone(),
    })
}

/// A rough shape only: whether an address exists is for the host's check.
fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let dotted = domain.split('.').count() > 1 && domain.split('.').all(|part| !part.is_empty());
    !local.is_empty() && dotted && !domain.contains('@') && !text.contains(char::is_whitespace)
}

impl fmt::Debug for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rule::Required => f.write_str("Required"),
            Rule::MinLength(n) => write!(f, "MinLength({n})"),
            Rule::MaxLength(n) => write!(f, "MaxLength({n})"),
            Rule::Email => f.write_str("Email"),
            Rule::SameAs(other) => write!(f, "SameAs({other})"),
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::Date => f.write_str("Date"),
            #[cfg(any(feature = "charts-core", feature = "data-grid", feature = "planning"))]
            Rule::NotBefore(other) => write!(f, "NotBefore({other})"),
            Rule::Range(min, max) => write!(f, "Range({min:?}, {max:?})"),
            Rule::Days(first, last) => write!(f, "Days({first:?}, {last:?})"),
            Rule::Custom(name, _) => write!(f, "Custom({name})"),
        }
    }
}

/// When a field is shown. It refers to earlier fields only, so that conditions form no cycle.
#[derive(Clone)]
#[non_exhaustive]
pub enum Condition {
    /// The field is visible and has this value.
    Is(Id, FieldValue),
    /// The field is visible and has another value.
    IsNot(Id, FieldValue),
    /// A condition of the host, with a name; it reads the earlier fields.
    Custom(String, Holds),
}

impl Condition {
    /// A condition of the host.
    pub fn custom(
        name: impl Into<String>,
        holds: impl Fn(&Values<'_>) -> bool + Send + Sync + 'static,
    ) -> Condition {
        Condition::Custom(name.into(), Arc::new(holds))
    }

    pub(super) fn other(&self) -> Option<&Id> {
        match self {
            Condition::Is(id, _) | Condition::IsNot(id, _) => Some(id),
            Condition::Custom(..) => None,
        }
    }

    pub(super) fn other_mut(&mut self) -> Option<&mut Id> {
        match self {
            Condition::Is(id, _) | Condition::IsNot(id, _) => Some(id),
            Condition::Custom(..) => None,
        }
    }

    pub(super) fn holds(&self, earlier: &Values<'_>) -> bool {
        match self {
            Condition::Is(id, value) => earlier.get(id.as_str()) == Some(value),
            Condition::IsNot(id, value) => earlier.get(id.as_str()).is_some_and(|v| v != value),
            Condition::Custom(_, holds) => holds(earlier),
        }
    }
}

impl fmt::Debug for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Condition::Is(id, value) => write!(f, "Is({id}, {value:?})"),
            Condition::IsNot(id, value) => write!(f, "IsNot({id}, {value:?})"),
            Condition::Custom(name, _) => write!(f, "Custom({name})"),
        }
    }
}

/// The description of one field. Build it with [`FieldSpec::new`]; it can get more fields later.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct FieldSpec {
    /// Its identity.
    pub id: Id,
    /// Its visible and accessible name.
    pub label: String,
    /// What it takes.
    pub kind: FieldKind,
    /// Its rules; the first that fails gives the error.
    pub rules: Vec<Rule>,
    /// When it is shown; `None` is always.
    pub condition: Option<Condition>,
    /// Whether the host checks the value (asynchronous validation).
    pub checked: bool,
    /// A help line under the control.
    pub help: Option<String>,
    /// The value that the field starts with, also in each new row of a group; `None` is empty. A
    /// value that the kind does not take has no effect.
    pub start: Option<FieldValue>,
}

impl FieldSpec {
    /// A field without rules.
    pub fn new(id: impl Into<String>, label: impl Into<String>, kind: FieldKind) -> FieldSpec {
        FieldSpec {
            id: Id::new(id),
            label: label.into(),
            kind,
            rules: Vec::new(),
            condition: None,
            checked: false,
            help: None,
            start: None,
        }
    }

    /// Adds a rule.
    pub fn rule(mut self, rule: Rule) -> FieldSpec {
        self.rules.push(rule);
        self
    }

    /// Shows the field only while the condition holds.
    pub fn visible_if(mut self, condition: Condition) -> FieldSpec {
        self.condition = Some(condition);
        self
    }

    /// Has the host check each value.
    pub fn checked(mut self) -> FieldSpec {
        self.checked = true;
        self
    }

    /// Sets the help line.
    pub fn help(mut self, help: impl Into<String>) -> FieldSpec {
        self.help = Some(help.into());
        self
    }

    /// Sets the value that the field starts with.
    pub fn starts_with(mut self, value: FieldValue) -> FieldSpec {
        self.start = Some(value);
        self
    }

    /// The value of the field before anyone changed it.
    pub(super) fn first_value(&self) -> FieldValue {
        let start = self.start.as_ref().filter(|value| self.kind.takes(value));
        start.cloned().unwrap_or_else(|| self.kind.empty())
    }

    /// Whether one of the rules is `Required`.
    pub fn is_required(&self) -> bool {
        self.rules.iter().any(|rule| matches!(rule, Rule::Required))
    }
}
