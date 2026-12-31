//! Functions of the connection that compare as the grid does.

use std::cmp::Ordering;

use rune_kit_extended::model::grid::{CellValue, Decimal};
use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;

use crate::{Kind, value};

/// The kinds in the order of the numbers that statements name them by.
const KINDS: [Kind; 9] = [
    Kind::Text,
    Kind::Boolean,
    Kind::Integer,
    Kind::Decimal,
    Kind::Float,
    Kind::Date,
    Kind::Instant,
    Kind::InstantSeconds,
    Kind::InstantMillis,
];

/// The number of a kind in [`KINDS`].
pub(crate) fn number(kind: Kind) -> usize {
    KINDS.iter().position(|k| *k == kind).unwrap_or_default()
}

/// The collation that orders the texts of a kind as the grid orders its values.
pub(crate) fn collation(kind: Kind) -> &'static str {
    match kind {
        Kind::Text => "rke_text",
        Kind::Decimal => "rke_decimal",
        Kind::Instant => "rke_instant",
        _ => "BINARY",
    }
}

fn texts(a: &str, b: &str) -> Ordering {
    let lower = |text: &str| CellValue::Text(text.to_owned());
    // The rule for text belongs to the grid; plain ASCII needs no copy.
    if a.is_ascii() && b.is_ascii() {
        let (x, y) = (a.bytes(), b.bytes());
        let fold = |c: u8| c.to_ascii_lowercase();
        return x.map(fold).cmp(y.map(fold)).then_with(|| a.cmp(b));
    }
    lower(a).compare(&lower(b))
}

/// Texts that `read` knows come first, in the order `by`; the others follow.
fn known<T>(
    a: &str,
    b: &str,
    read: impl Fn(&str) -> Option<T>,
    by: impl Fn(&T, &T) -> Ordering,
) -> Ordering {
    match (read(a), read(b)) {
        (Some(x), Some(y)) => by(&x, &y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.cmp(b),
    }
}

pub(crate) fn add(connection: &Connection) -> rusqlite::Result<()> {
    connection.create_collation("rke_text", texts)?;
    connection.create_collation("rke_decimal", |a, b| {
        known(a, b, Decimal::parse, |x, y| x.compare(*y))
    })?;
    connection.create_collation("rke_instant", |a, b| known(a, b, value::instant, Ord::cmp))?;
    let flags = FunctionFlags::SQLITE_UTF8
        | FunctionFlags::SQLITE_DETERMINISTIC
        | FunctionFlags::SQLITE_DIRECTONLY;
    // rke_contains(number of the kind, cell, text in lower case)
    connection.create_scalar_function("rke_contains", 3, flags, |call| {
        let kind = usize::try_from(call.get::<i64>(0)?).ok();
        let kind = kind.and_then(|at| KINDS.get(at)).copied();
        let cell = kind.and_then(|kind| value::read(kind, call.get_raw(1)));
        let Some(cell) = cell.filter(|cell| !cell.is_missing()) else {
            return Ok(false);
        };
        let needle: String = call.get(2)?;
        Ok(cell.to_string().to_lowercase().contains(&needle))
    })
}
