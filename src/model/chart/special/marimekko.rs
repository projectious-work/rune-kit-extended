//! Shares in two directions: the width of a column is its share of all, the height of a part its
//! share of the column.

use super::{PARTS, SpecialSeries, VALUES, full, limit, unique};
use crate::model::base::ModelError;
use crate::model::chart::Reading;

/// One part of a column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarimekkoCell {
    /// What it holds.
    pub reading: Reading,
    /// Its share of its column.
    pub of_column: f64,
    /// Its share of everything.
    pub of_all: f64,
}

/// Columns, each divided among the same series.
#[derive(Clone, Debug, PartialEq)]
pub struct Marimekko {
    columns: Vec<String>,
    series: Vec<SpecialSeries>,
    totals: Vec<f64>,
    total: f64,
    cells: Vec<MarimekkoCell>,
}

impl Marimekko {
    /// Columns with these names; each series has one value for each. Only values above zero take room.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], also for a series with more values
    /// than columns, and [`ModelError::Overflow`] where the sum is no number.
    pub fn new(columns: Vec<String>, series: Vec<SpecialSeries>) -> Result<Marimekko, ModelError> {
        limit(columns.len(), PARTS, "special.parts")?;
        limit(series.len(), PARTS, "special.parts")?;
        limit(columns.len() * series.len(), VALUES, "special.values")?;
        unique(series.iter().map(|s| &s.id))?;
        let series = full(series, columns.len())?;
        let size = |s: &SpecialSeries, at: usize| {
            let value = Reading::of(s.values[at]).value();
            value.filter(|&v| v > 0.0).unwrap_or(0.0)
        };
        let totals: Vec<f64> = (0..columns.len())
            .map(|at| series.iter().map(|s| size(s, at)).sum())
            .collect();
        let total: f64 = totals.iter().sum();
        if !total.is_finite() {
            return Err(ModelError::Overflow);
        }
        let share = |part: f64, of: f64| if of > 0.0 { part / of } else { 0.0 };
        let cells = (0..columns.len()).flat_map(|at| {
            let (totals, series) = (&totals, &series);
            series.iter().map(move |s| MarimekkoCell {
                reading: Reading::of(s.values[at]),
                of_column: share(size(s, at), totals[at]),
                of_all: share(size(s, at), total),
            })
        });
        let cells = cells.collect();
        Ok(Marimekko {
            columns,
            series,
            totals,
            total,
            cells,
        })
    }

    /// The names of the columns.
    pub fn columns(&self) -> &[String] {
        &self.columns
    }

    /// The series, from the bottom of each column up.
    pub fn series(&self) -> &[SpecialSeries] {
        &self.series
    }

    /// The sum of each column.
    pub fn totals(&self) -> &[f64] {
        &self.totals
    }

    /// The sum of everything.
    pub fn total(&self) -> f64 {
        self.total
    }

    /// The parts, column by column, each from the bottom up.
    pub fn cells(&self) -> &[MarimekkoCell] {
        &self.cells
    }
}
