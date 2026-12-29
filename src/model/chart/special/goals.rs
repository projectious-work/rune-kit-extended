//! Values against a goal: the dial of a gauge and the bars of a bullet chart.

use super::{PARTS, finite, limit, range, unique};
use crate::model::base::{Id, ModelError};

/// How good it is for a value to be in a band.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quality {
    /// Something has to be done.
    Poor,
    /// It will do.
    Fair,
    /// As wished.
    Good,
}

/// A part of the scale, from the end of the band before to `to`.
#[derive(Clone, Debug, PartialEq)]
pub struct GoalBand {
    /// Its name, such as "On track".
    pub title: String,
    /// Where it ends.
    pub to: f64,
    /// How good it is.
    pub quality: Quality,
}

impl GoalBand {
    /// A band that ends at `to`.
    pub fn new(title: impl Into<String>, to: f64, quality: Quality) -> GoalBand {
        GoalBand {
            title: title.into(),
            to,
            quality,
        }
    }
}

/// A value on a scale, with its target and the bands of the scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The value, if there is one.
    pub value: Option<f64>,
    /// The value to reach, or not to go beyond.
    pub target: Option<f64>,
    /// Whether less is better, as for faults or waiting times: the target is a limit then.
    pub limit: bool,
    /// Where the scale begins and ends.
    pub scale: [f64; 2],
    /// The bands, in rising order; the last one ends at the end of the scale.
    pub bands: Vec<GoalBand>,
}

impl Goal {
    /// A value on a scale.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        value: impl Into<Option<f64>>,
        scale: [f64; 2],
    ) -> Goal {
        Goal {
            id: Id::new(id),
            title: title.into(),
            value: value.into(),
            target: None,
            limit: false,
            scale,
            bands: Vec::new(),
        }
    }

    /// The same with a target.
    #[must_use]
    pub fn target(mut self, target: f64) -> Goal {
        self.target = Some(target);
        self
    }

    /// The same with a limit: the goal is met up to this value and missed above it.
    #[must_use]
    pub fn limit(mut self, limit: f64) -> Goal {
        self.target = Some(limit);
        self.limit = true;
        self
    }

    /// The same with the bands of the scale.
    #[must_use]
    pub fn bands(mut self, bands: Vec<GoalBand>) -> Goal {
        self.bands = bands;
        self
    }

    /// The band that the value is in. A value at the border of two is in the upper one; one beyond
    /// the scale is in none.
    pub fn band(&self) -> Option<&GoalBand> {
        let value = finite(self.value).filter(|v| (self.scale[0]..=self.scale[1]).contains(v))?;
        let at = self.bands.partition_point(|b| b.to <= value);
        self.bands.get(at.min(self.bands.len().checked_sub(1)?))
    }

    /// Whether the value is at the target or on its better side. `None` without a value or target.
    pub fn met(&self) -> Option<bool> {
        let (value, target) = (finite(self.value)?, self.target?);
        Some(if self.limit {
            value <= target
        } else {
            value >= target
        })
    }

    /// The value as a share of the target, where the target is above zero. It says nothing about
    /// whether the goal is [met](Goal::met).
    pub fn reached(&self) -> Option<f64> {
        let target = self.target.filter(|&t| t > 0.0)?;
        finite(self.value)
            .map(|v| v / target)
            .filter(|s| s.is_finite())
    }

    /// Whether the value lies beyond an end of the scale, so that it is drawn at that end.
    pub fn beyond(&self) -> bool {
        finite(self.value).is_some_and(|v| v < self.scale[0] || v > self.scale[1])
    }

    /// How far along the scale a number is: 0 at its start, 1 at its end, and never outside.
    pub fn along(&self, value: f64) -> f64 {
        let [from, to] = self.scale;
        ((value - from) / (to - from)).clamp(0.0, 1.0)
    }

    fn check(&self) -> Result<(), ModelError> {
        let [from, to] = self.scale;
        range(from, to)?;
        limit(self.bands.len(), PARTS, "special.bands")?;
        if self
            .target
            .is_some_and(|t| !t.is_finite() || t < from || t > to)
        {
            return Err(ModelError::InvalidDomain);
        }
        let mut last = from;
        for (index, band) in self.bands.iter().enumerate() {
            if !band.to.is_finite() || band.to <= last {
                return Err(ModelError::OutOfOrder { index });
            }
            last = band.to;
        }
        if !self.bands.is_empty() && last != to {
            return Err(ModelError::InvalidDomain);
        }
        Ok(())
    }
}

/// One goal, for a dial.
#[derive(Clone, Debug, PartialEq)]
pub struct Gauge {
    goal: Goal,
}

impl Gauge {
    /// The dial of `goal`.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a scale without width, a target outside it or bands that
    /// do not end with it, and [`ModelError::OutOfOrder`] for bands that do not rise.
    pub fn new(goal: Goal) -> Result<Gauge, ModelError> {
        goal.check()?;
        Ok(Gauge { goal })
    }

    /// The goal.
    pub fn goal(&self) -> &Goal {
        &self.goal
    }
}

/// Several goals, each on a scale of its own, for a bullet chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Goals {
    goals: Vec<Goal>,
}

impl Goals {
    /// These goals, from top to bottom.
    ///
    /// # Errors
    ///
    /// As [`Gauge::new`]; also [`ModelError::DuplicateId`] and [`ModelError::LimitExceeded`].
    pub fn new(goals: Vec<Goal>) -> Result<Goals, ModelError> {
        limit(goals.len(), PARTS, "special.parts")?;
        unique(goals.iter().map(|g| &g.id))?;
        goals.iter().try_for_each(Goal::check)?;
        Ok(Goals { goals })
    }

    /// The goals in order.
    pub fn goals(&self) -> &[Goal] {
        &self.goals
    }
}
