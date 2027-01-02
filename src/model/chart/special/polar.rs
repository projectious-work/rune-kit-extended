//! Values by angle.

use super::{PARTS, VALUES, extent, limit, range, unique, widened};
use crate::model::base::{Id, ModelError};

/// Where the angle zero stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PolarZero {
    /// At the top, and angles rise clockwise, as on a compass.
    #[default]
    Compass,
    /// At the right, and angles rise against the clock, as in mathematics.
    Right,
}

/// How a series is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolarMark {
    /// From point to point.
    Line,
    /// A sign for each point.
    Points,
    /// A piece of the circle for each point, as in a wind rose. The pieces of several series stand
    /// side by side.
    Sectors,
}

/// Points by angle under one name.
#[derive(Clone, Debug, PartialEq)]
pub struct PolarSeries {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// How it is drawn.
    pub mark: PolarMark,
    /// Angles in degrees, each with a value.
    pub points: Vec<(f64, Option<f64>)>,
}

impl PolarSeries {
    /// A series of points.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        mark: PolarMark,
        points: Vec<(f64, Option<f64>)>,
    ) -> PolarSeries {
        PolarSeries {
            id: Id::new(id),
            title: title.into(),
            mark,
            points,
        }
    }
}

/// Series around one middle.
#[derive(Clone, Debug, PartialEq)]
pub struct Polar {
    series: Vec<PolarSeries>,
    zero: PolarZero,
    scale: [f64; 2],
}

impl Polar {
    /// These series, from zero, or the smallest value where that is lower, at the middle to the
    /// largest value at the rim.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] for an angle, by its position in its series,
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], and
    /// [`ModelError::InvalidDomain`] for values too far apart.
    pub fn new(series: Vec<PolarSeries>) -> Result<Polar, ModelError> {
        limit(series.len(), PARTS, "special.parts")?;
        let count = series
            .iter()
            .fold(0_usize, |sum, s| sum.saturating_add(s.points.len()));
        limit(count, VALUES, "special.values")?;
        unique(series.iter().map(|s| &s.id))?;
        for s in &series {
            if let Some(index) = s.points.iter().position(|p| !p.0.is_finite()) {
                return Err(ModelError::NonFinite { index });
            }
        }
        let values = series.iter().flat_map(|s| &s.points).filter_map(|p| p.1);
        let ends = extent(values.chain([0.0])).ok_or(ModelError::InvalidDomain)?;
        Ok(Polar {
            series,
            zero: PolarZero::default(),
            scale: if ends == [0.0, 0.0] {
                [0.0, 1.0]
            } else {
                widened(ends)
            },
        })
    }

    /// The same with these values at the middle and at the rim, such as -40 and 0 decibels.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a scale without width.
    pub fn scale(mut self, from: f64, to: f64) -> Result<Polar, ModelError> {
        range(from, to)?;
        self.scale = [from, to];
        Ok(self)
    }

    /// The same with the angle zero there.
    #[must_use]
    pub fn zero(mut self, zero: PolarZero) -> Polar {
        self.zero = zero;
        self
    }

    /// The series.
    pub fn series(&self) -> &[PolarSeries] {
        &self.series
    }

    /// Where the angle zero stands.
    pub fn zero_at(&self) -> PolarZero {
        self.zero
    }

    /// The values at the middle and at the rim.
    pub fn ends(&self) -> [f64; 2] {
        self.scale
    }

    /// The angle from the top, clockwise, in turns from 0 to 1.
    pub fn turn(&self, degrees: f64) -> f64 {
        let turns = match self.zero {
            PolarZero::Compass => degrees / 360.0,
            PolarZero::Right => 0.25 - degrees / 360.0,
        };
        // The remainder of a tiny negative number rounds up to 1.
        let turn = turns.rem_euclid(1.0);
        if turn >= 1.0 { 0.0 } else { turn }
    }

    /// How far from the middle to the rim a value stands. A value beyond the scale is at its end.
    pub fn along(&self, value: f64) -> f64 {
        let [from, to] = self.scale;
        ((value - from) / (to - from)).clamp(0.0, 1.0)
    }

    /// Whether a value lies beyond the scale.
    pub fn beyond(&self, value: f64) -> bool {
        value < self.scale[0] || value > self.scale[1]
    }
}
