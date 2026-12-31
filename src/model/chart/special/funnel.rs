//! Stages that something passes, and how much is left after each.

use super::{PARTS, limit, unique};
use crate::model::base::{Id, ModelError};
use crate::model::chart::Reading;

/// One stage.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// How much reaches it.
    pub value: Option<f64>,
}

impl Stage {
    /// A stage that `value` reaches.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        value: impl Into<Option<f64>>,
    ) -> Stage {
        Stage {
            id: Id::new(id),
            title: title.into(),
            value: value.into(),
        }
    }
}

/// What is computed about a stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageFigures {
    /// What it holds.
    pub reading: Reading,
    /// Its share of the first stage with a value above zero.
    pub of_first: Option<f64>,
    /// Its share of the stage with a value before it.
    pub of_previous: Option<f64>,
    /// Its share of the largest stage: the width of its bar. Zero where there is nothing to draw.
    pub width: f64,
}

/// Stages from first to last. A later stage may hold more than an earlier one; its bar is wider then.
#[derive(Clone, Debug, PartialEq)]
pub struct Funnel {
    stages: Vec<Stage>,
    figures: Vec<StageFigures>,
}

impl Funnel {
    /// These stages.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] and [`ModelError::LimitExceeded`].
    pub fn new(stages: Vec<Stage>) -> Result<Funnel, ModelError> {
        limit(stages.len(), PARTS, "special.parts")?;
        unique(stages.iter().map(|s| &s.id))?;
        let drawn = |s: &Stage| s.value.filter(|v| v.is_finite() && *v >= 0.0);
        let first = stages.iter().filter_map(drawn).find(|&v| v > 0.0);
        let largest = stages.iter().filter_map(drawn).fold(0.0, f64::max);
        let share = |value: f64, of: Option<f64>| {
            let of = of.filter(|&o| o > 0.0)?;
            Some(value / of).filter(|s| s.is_finite())
        };
        let mut previous = None;
        let figures = stages
            .iter()
            .map(|stage| {
                let value = drawn(stage);
                let figures = StageFigures {
                    reading: Reading::of(stage.value),
                    of_first: value.and_then(|v| share(v, first)),
                    of_previous: value.and_then(|v| share(v, previous)),
                    width: value.and_then(|v| share(v, Some(largest))).unwrap_or(0.0),
                };
                previous = value.or(previous);
                figures
            })
            .collect();
        Ok(Funnel { stages, figures })
    }

    /// The stages in order.
    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }

    /// What is computed about each stage, in the same order.
    pub fn figures(&self) -> &[StageFigures] {
        &self.figures
    }
}
