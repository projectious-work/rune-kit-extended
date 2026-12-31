//! Values of the grid as JSON.

use rune_kit_extended::model::grid::{CellValue, Decimal, Finite};
use rune_kit_extended::model::time::{Date, Instant};
use serde_json::Value;

/// How the values of a column are written in JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A string.
    Text,
    /// `true` or `false`.
    Boolean,
    /// A whole number.
    Integer,
    /// An exact number as a string, such as `"10.50"`. A whole number is read too.
    Decimal,
    /// A number.
    Float,
    /// A string such as `"2026-03-01"`.
    Date,
    /// A string such as `"2026-03-01T10:00:00Z"`; another offset than `Z` is read too.
    Instant,
}

/// The value of a cell; `None` if it does not fit the kind.
pub(crate) fn read(kind: Kind, value: Value) -> Option<CellValue> {
    Some(match (kind, value) {
        (_, Value::Null) => CellValue::Missing,
        (Kind::Text, Value::String(v)) => CellValue::Text(v),
        (Kind::Boolean, Value::Bool(v)) => CellValue::Boolean(v),
        (Kind::Integer, Value::Number(v)) => CellValue::Integer(v.as_i64()?),
        (Kind::Decimal, Value::String(v)) => CellValue::Decimal(Decimal::parse(&v)?),
        (Kind::Decimal, Value::Number(v)) => CellValue::Decimal(Decimal::from(v.as_i64()?)),
        (Kind::Float, Value::Number(v)) => CellValue::Float(Finite::new(v.as_f64()?).ok()?),
        (Kind::Date, Value::String(v)) => CellValue::Date(Date::parse(&v)?),
        (Kind::Instant, Value::String(v)) => CellValue::Instant(Instant::parse(&v)?),
        _ => return None,
    })
}

/// The value as the service gets it; `None` if the column has another kind.
pub(crate) fn write(kind: Kind, value: &CellValue) -> Option<Value> {
    Some(match (kind, value) {
        (_, CellValue::Missing) => Value::Null,
        (Kind::Boolean, CellValue::Boolean(v)) => Value::Bool(*v),
        (Kind::Integer, CellValue::Integer(v)) => (*v).into(),
        (Kind::Float, CellValue::Float(v)) => v.get().into(),
        (Kind::Text, CellValue::Text(_))
        | (Kind::Decimal, CellValue::Integer(_) | CellValue::Decimal(_))
        | (Kind::Date, CellValue::Date(_))
        | (Kind::Instant, CellValue::Instant(_)) => Value::String(value.to_string()),
        _ => return None,
    })
}

/// A value that cells are compared with. In a column of whole numbers that can be a decimal one, which
/// is a string there.
pub(crate) fn compared(kind: Kind, value: &CellValue) -> Option<Value> {
    match (kind, value) {
        (Kind::Integer, CellValue::Decimal(v)) => Some(Value::String(v.to_string())),
        _ => write(kind, value),
    }
}
