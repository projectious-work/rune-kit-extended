//! Profiles over several axes that start at one middle.

use super::{PARTS, SpecialSeries, VALUES, extent, full, limit, range, unique, widened};
use crate::model::base::ModelError;

/// The fewest axes that make a shape.
const LEAST: usize = 3;

/// One axis of a radar chart.
#[derive(Clone, Debug, PartialEq)]
pub struct RadarAxis {
    /// Its name.
    pub title: String,
    /// The values at the middle and at the rim; `None` for zero to the largest value of the axis.
    pub scale: Option<[f64; 2]>,
}

impl RadarAxis {
    /// An axis from zero, or the smallest value where that is lower, to the largest value.
    pub fn new(title: impl Into<String>) -> RadarAxis {
        RadarAxis {
            title: title.into(),
            scale: None,
        }
    }

    /// The same with these values at the middle and at the rim.
    #[must_use]
    pub fn scale(mut self, from: f64, to: f64) -> RadarAxis {
        self.scale = Some([from, to]);
        self
    }
}

/// Profiles over the same axes.
#[derive(Clone, Debug, PartialEq)]
pub struct Radar {
    axes: Vec<RadarAxis>,
    scales: Vec<[f64; 2]>,
    series: Vec<SpecialSeries>,
}

impl Radar {
    /// These series over these axes; each series has one value for each axis;
    /// what it does not have is missing.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for fewer than three axes or a scale without width,
    /// [`ModelError::DuplicateId`], and [`ModelError::LimitExceeded`], also for a series with more
    /// values than axes.
    pub fn new(axes: Vec<RadarAxis>, series: Vec<SpecialSeries>) -> Result<Radar, ModelError> {
        limit(axes.len(), PARTS, "special.parts")?;
        limit(series.len(), PARTS, "special.parts")?;
        limit(axes.len() * series.len(), VALUES, "special.values")?;
        if axes.len() < LEAST {
            return Err(ModelError::InvalidDomain);
        }
        unique(series.iter().map(|s| &s.id))?;
        let series = full(series, axes.len())?;
        let scales = axes.iter().enumerate().map(|(at, axis)| {
            if let Some([from, to]) = axis.scale {
                range(from, to)?;
                return Ok([from, to]);
            }
            let values = series.iter().filter_map(|s| s.values[at]);
            let ends = extent(values.chain([0.0])).ok_or(ModelError::InvalidDomain)?;
            // An axis whose values are all zero still has a length.
            Ok(if ends == [0.0, 0.0] {
                [0.0, 1.0]
            } else {
                widened(ends)
            })
        });
        let scales = scales.collect::<Result<_, ModelError>>()?;
        Ok(Radar {
            axes,
            scales,
            series,
        })
    }

    /// The axes, clockwise from the top.
    pub fn axes(&self) -> &[RadarAxis] {
        &self.axes
    }

    /// The values at the middle and at the rim of each axis.
    pub fn scales(&self) -> &[[f64; 2]] {
        &self.scales
    }

    /// The profiles.
    pub fn series(&self) -> &[SpecialSeries] {
        &self.series
    }

    /// How far from the middle to the rim a value stands on the axis `axis`; `None` where there is no
    /// finite value. A value beyond the scale is at its end.
    pub fn along(&self, series: usize, axis: usize) -> Option<f64> {
        let value = self.value(series, axis)?;
        let [from, to] = *self.scales.get(axis)?;
        Some(((value - from) / (to - from)).clamp(0.0, 1.0))
    }

    /// Whether a value lies beyond the scale of its axis.
    pub fn beyond(&self, series: usize, axis: usize) -> bool {
        let scale = self.scales.get(axis);
        self.value(series, axis)
            .zip(scale)
            .is_some_and(|(v, s)| v < s[0] || v > s[1])
    }

    fn value(&self, series: usize, axis: usize) -> Option<f64> {
        let value = *self.series.get(series)?.values.get(axis)?;
        super::finite(value)
    }
}
