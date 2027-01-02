//! `CellValue`: what a cell holds, and its order.

use std::cmp::Ordering;
use std::fmt;

use super::Decimal;
use crate::model::base::ModelError;
use crate::model::time::{Date, Instant};

/// A 64-bit floating point number that is neither infinite nor NaN.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Finite(f64);

impl Finite {
    /// The number, or `NonFinite`.
    pub fn new(value: f64) -> Result<Finite, ModelError> {
        // Adding zero turns -0.0 into 0.0, so that equal numbers have one order and one text.
        let value = value + 0.0;
        let ok = value.is_finite().then_some(Finite(value));
        ok.ok_or(ModelError::NonFinite { index: 0 })
    }

    /// The number.
    pub fn get(self) -> f64 {
        self.0
    }
}

/// What a cell holds.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CellValue {
    /// Nothing is known.
    Missing,
    /// Text.
    Text(String),
    /// Yes or no.
    Boolean(bool),
    /// A whole number.
    Integer(i64),
    /// An exact decimal number, such as an amount of money.
    Decimal(Decimal),
    /// A measured number.
    Float(Finite),
    /// A calendar date.
    Date(Date),
    /// A point in time.
    Instant(Instant),
}

impl CellValue {
    /// Whether nothing is known.
    pub fn is_missing(&self) -> bool {
        matches!(self, CellValue::Missing)
    }

    /// An Integer or Decimal as an exact number.
    pub fn exact(&self) -> Option<Decimal> {
        match self {
            CellValue::Integer(i) => Some(Decimal::from(*i)),
            CellValue::Decimal(d) => Some(*d),
            _ => None,
        }
    }

    /// An Integer, Decimal or Float as a number for a drawing, close to the exact one.
    pub fn number(&self) -> Option<f64> {
        match self {
            CellValue::Float(value) => Some(value.get()),
            other => other.exact()?.to_string().parse().ok(),
        }
    }

    /// The place of the kind in the order of different kinds.
    fn rank(&self) -> u8 {
        match self {
            CellValue::Boolean(_) => 0,
            CellValue::Integer(_) | CellValue::Decimal(_) => 1,
            CellValue::Float(_) => 2,
            CellValue::Date(_) => 3,
            CellValue::Instant(_) => 4,
            CellValue::Text(_) => 5,
            CellValue::Missing => 6,
        }
    }

    /// The ascending order of all values; missing values are last. Numbers that are equal with
    /// another scale are equal here.
    pub fn compare(&self, other: &CellValue) -> Ordering {
        if let (Some(a), Some(b)) = (self.exact(), other.exact()) {
            return a.compare(b);
        }
        match (self, other) {
            (CellValue::Boolean(a), CellValue::Boolean(b)) => a.cmp(b),
            (CellValue::Float(a), CellValue::Float(b)) => a.0.total_cmp(&b.0),
            (CellValue::Date(a), CellValue::Date(b)) => a.cmp(b),
            (CellValue::Instant(a), CellValue::Instant(b)) => a.cmp(b),
            (CellValue::Text(a), CellValue::Text(b)) => {
                let lower = a.chars().flat_map(char::to_lowercase);
                lower
                    .cmp(b.chars().flat_map(char::to_lowercase))
                    .then_with(|| a.cmp(b))
            }
            _ => self.rank().cmp(&other.rank()),
        }
    }
}

/// A value prepared for many comparisons: the lower case of a text is computed once.
pub(super) struct SortKey {
    pub(super) value: CellValue,
    lower: Option<String>,
}

impl SortKey {
    pub(super) fn new(value: CellValue) -> SortKey {
        let lower = match &value {
            CellValue::Text(text) => Some(text.chars().flat_map(char::to_lowercase).collect()),
            _ => None,
        };
        SortKey { value, lower }
    }

    /// The same order as [`CellValue::compare`].
    pub(super) fn compare(&self, other: &SortKey) -> Ordering {
        match (&self.lower, &other.lower) {
            // The bytes of UTF-8 have the order of the code points.
            (Some(a), Some(b)) if a != b => a.cmp(b),
            _ => self.value.compare(&other.value),
        }
    }

    /// The order in a sorted column: missing values stay last when it descends.
    pub(super) fn compare_in(&self, other: &SortKey, descending: bool) -> Ordering {
        let order = self.compare(other);
        if descending && !self.value.is_missing() && !other.value.is_missing() {
            order.reverse()
        } else {
            order
        }
    }
}

impl fmt::Display for CellValue {
    /// The text of `delimited_text`: independent of language, and exact. A missing value is empty.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CellValue::Missing => Ok(()),
            CellValue::Text(v) => f.write_str(v),
            CellValue::Boolean(v) => v.fmt(f),
            CellValue::Integer(v) => v.fmt(f),
            CellValue::Decimal(v) => v.fmt(f),
            // `Debug` gives the shortest text, with an exponent where that is shorter.
            CellValue::Float(v) => {
                let text = format!("{:?}", v.0);
                f.write_str(text.strip_suffix(".0").unwrap_or(&text))
            }
            CellValue::Date(v) => v.fmt(f),
            CellValue::Instant(v) => v.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CellValue, Finite, SortKey};
    use crate::model::base::ModelError;
    use crate::model::grid::Decimal;
    use crate::model::time::{Date, Instant};
    use std::cmp::Ordering;

    fn float(value: f64) -> CellValue {
        CellValue::Float(Finite::new(value).unwrap())
    }

    fn decimal(text: &str) -> CellValue {
        CellValue::Decimal(Decimal::parse(text).unwrap())
    }

    fn text(value: &str) -> CellValue {
        CellValue::Text(value.into())
    }

    #[test]
    fn dgr002_every_pair_is_ordered() {
        let all = [
            CellValue::Boolean(false),
            CellValue::Boolean(true),
            CellValue::Integer(i64::MIN),
            decimal("9.99"),
            CellValue::Integer(10),
            decimal("9223372036854775807.5"),
            float(-1.5),
            float(1e300),
            CellValue::Date(Date::new(2026, 1, 1).unwrap()),
            CellValue::Date(Date::new(2026, 1, 2).unwrap()),
            CellValue::Instant(Instant::from_millis(0).unwrap()),
            text(""),
            text("Berlin"),
            text("berlin"),
            text("Bonn"),
            text("Zürich"),
            text("Ähre"),
            CellValue::Missing,
        ];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate() {
                assert_eq!(a.compare(b), i.cmp(&j), "{a:?} {b:?}");
                let keys = [a, b].map(|v| SortKey::new(v.clone()));
                assert_eq!(keys[0].compare(&keys[1]), i.cmp(&j), "{a:?} {b:?}");
            }
        }
        assert_eq!(
            decimal("10.0").compare(&CellValue::Integer(10)),
            Ordering::Equal
        );
    }

    #[test]
    fn dgr002_missing_stays_last_when_descending() {
        let all = [
            CellValue::Missing,
            CellValue::Integer(1),
            CellValue::Integer(2),
        ];
        let mut all = all.map(SortKey::new);
        all.sort_by(|a, b| a.compare_in(b, true));
        let all = all.map(|key| key.value);
        let wanted = [
            CellValue::Integer(2),
            CellValue::Integer(1),
            CellValue::Missing,
        ];
        assert_eq!(all, wanted);
    }

    #[test]
    fn dgr001_floats_are_finite_and_their_text_reads_back() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(Finite::new(bad), Err(ModelError::NonFinite { index: 0 }));
        }
        for (value, wanted) in [
            (-1.5, "-1.5"),
            (1e-7, "1e-7"),
            (3.0, "3"),
            (-0.0, "0"),
            (0.1, "0.1"),
        ] {
            assert_eq!(float(value).to_string(), wanted);
        }
        for value in [
            f64::MAX,
            f64::MIN_POSITIVE,
            5e-324,
            1.0 / 3.0,
            123_456_789.125,
        ] {
            assert_eq!(float(value).to_string().parse(), Ok(value));
        }
    }
}
