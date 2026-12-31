//! Values of the grid and of SQLite.

use rune_kit_extended::model::grid::{CellValue, Decimal, Finite};
use rune_kit_extended::model::time::{Date, Instant};
use rusqlite::types::{Value, ValueRef};

use crate::Kind;

/// Reads `2026-03-01T10:00:00Z` and the form that SQLite writes, without `T` and zone.
pub(crate) fn instant(text: &str) -> Option<Instant> {
    Instant::parse(text).or_else(|| {
        let (date, time) = text.split_once([' ', 'T'])?;
        Instant::parse(&format!("{date}T{time}Z"))
    })
}

/// The value of a cell; `None` for raw bytes and numbers that are not finite. What does not fit the
/// kind keeps the form that it is stored in.
pub(crate) fn read(kind: Kind, value: ValueRef<'_>) -> Option<CellValue> {
    Some(match value {
        ValueRef::Null => CellValue::Missing,
        ValueRef::Blob(_) => return None,
        ValueRef::Real(v) => CellValue::Float(Finite::new(v).ok()?),
        ValueRef::Integer(v) => match kind {
            Kind::Boolean if v == 0 || v == 1 => CellValue::Boolean(v == 1),
            #[expect(
                clippy::cast_precision_loss,
                reason = "SQLite stores 2.0 as 2 where it can"
            )]
            Kind::Float => CellValue::Float(Finite::new(v as f64).ok()?),
            Kind::InstantSeconds | Kind::InstantMillis => {
                Instant::from_millis(v).map_or(CellValue::Integer(v), CellValue::Instant)
            }
            _ => CellValue::Integer(v),
        },
        ValueRef::Text(bytes) => {
            let text = std::str::from_utf8(bytes).ok()?;
            let read = match kind {
                Kind::Decimal => Decimal::parse(text).map(CellValue::Decimal),
                Kind::Date => Date::parse(text).map(CellValue::Date),
                Kind::Instant => instant(text).map(CellValue::Instant),
                _ => None,
            };
            read.unwrap_or_else(|| CellValue::Text(text.to_owned()))
        }
    })
}

/// The value as the column stores it; `None` if the column has another kind.
pub(crate) fn stored(kind: Kind, value: &CellValue) -> Option<Value> {
    Some(match (kind, value) {
        (_, CellValue::Missing) => Value::Null,
        (Kind::Text, CellValue::Text(v)) => Value::Text(v.clone()),
        (Kind::Boolean, CellValue::Boolean(v)) => Value::Integer(i64::from(*v)),
        (Kind::Integer, CellValue::Integer(v)) => Value::Integer(*v),
        (Kind::Decimal, CellValue::Integer(_) | CellValue::Decimal(_))
        | (Kind::Date, CellValue::Date(_))
        | (Kind::Instant, CellValue::Instant(_)) => Value::Text(value.to_string()),
        (Kind::Float, CellValue::Float(v)) => Value::Real(v.get()),
        (Kind::InstantMillis, CellValue::Instant(v)) => Value::Integer(v.millis()),
        (Kind::InstantSeconds, CellValue::Instant(v)) if v.millis() % 1000 == 0 => {
            Value::Integer(v.millis() / 1000)
        }
        _ => return None,
    })
}

/// A value in the form of a compared expression, see `Column::shown`; `None` if no cell of the kind
/// equals it.
pub(crate) fn compared(kind: Kind, value: &CellValue) -> Option<Value> {
    match (kind, value) {
        (Kind::InstantSeconds, CellValue::Instant(v)) => Some(Value::Integer(v.millis())),
        _ => stored(kind, value),
    }
}
