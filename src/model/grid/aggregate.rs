//! `Aggregate`: one value for the many of a column.

use std::cmp::Ordering;

use super::{CellValue, Decimal, Finite};
use crate::model::base::ModelError;

/// What a group or a whole column shows for its values. Missing values are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Aggregate {
    /// How many values there are.
    Count,
    /// The sum: exact for Integer and Decimal.
    Sum,
    /// The smallest value.
    Min,
    /// The largest value.
    Max,
    /// The mean as a Float, from the exact sum where there is one.
    Mean,
}

/// The sum of numbers of one sort, `None` when there are none or other values are among them.
fn sum(values: &[&CellValue]) -> Result<Option<CellValue>, ModelError> {
    if values.is_empty() {
        return Ok(None);
    }
    let exact: Option<Vec<Decimal>> = values.iter().map(|v| v.exact()).collect();
    if let Some(exact) = exact {
        let total = Decimal::sum(&exact)?;
        let whole = values.iter().all(|v| matches!(v, CellValue::Integer(_)));
        // A sum of integers stays an Integer while it fits.
        let integer = i64::try_from(total.mantissa()).ok().filter(|_| whole);
        return Ok(Some(
            integer.map_or(CellValue::Decimal(total), CellValue::Integer),
        ));
    }
    let mut total = 0.0;
    for value in values {
        let CellValue::Float(value) = value else {
            return Ok(None);
        };
        total += value.get();
    }
    // Finite numbers can still add up to infinity.
    let total = Finite::new(total).map_err(|_| ModelError::Overflow)?;
    Ok(Some(CellValue::Float(total)))
}

fn mean(values: &[&CellValue]) -> Result<Option<CellValue>, ModelError> {
    let total = match sum(values)? {
        Some(CellValue::Float(total)) => total.get(),
        // The text of an exact number always reads as a finite one.
        Some(total) => total.to_string().parse().unwrap_or(f64::NAN),
        None => return Ok(None),
    };
    #[expect(clippy::cast_precision_loss, reason = "a mean is not exact")]
    let mean = total / values.len() as f64;
    Finite::new(mean).map(|m| Some(CellValue::Float(m)))
}

impl Aggregate {
    /// The aggregate of the values, `Missing` where it has no meaning.
    pub fn of(self, values: &[CellValue]) -> Result<CellValue, ModelError> {
        let present: Vec<&CellValue> = values.iter().filter(|v| !v.is_missing()).collect();
        self.of_present(&present)
    }

    /// The same for values of which none is missing, without copies of them.
    pub(super) fn of_present(self, present: &[&CellValue]) -> Result<CellValue, ModelError> {
        let order = |a: &&&CellValue, b: &&&CellValue| -> Ordering { a.compare(b) };
        let found = match self {
            Aggregate::Count => i64::try_from(present.len()).ok().map(CellValue::Integer),
            Aggregate::Sum => sum(present)?,
            Aggregate::Min => present.iter().min_by(order).map(|v| (*v).clone()),
            Aggregate::Max => present.iter().max_by(order).map(|v| (*v).clone()),
            Aggregate::Mean => mean(present)?,
        };
        Ok(found.unwrap_or(CellValue::Missing))
    }
}
