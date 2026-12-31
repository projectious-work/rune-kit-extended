//! Raw values by group with their density.

use std::f64::consts::PI;

use super::{MANY, extent, limit};
use crate::model::base::{Id, ModelError};
use crate::model::chart::{BoxFigures, BoxGroup, Figures, Reading, StatSpec};

/// At how many places a curve is computed.
const PLACES: usize = 128;
/// How many widths of the kernel a value reaches.
const REACH: f64 = 4.0;

/// How often values occur near each place.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    /// Where the curve begins and ends.
    pub ends: [f64; 2],
    /// The density at places that are evenly apart, the first and last at the ends. The area below
    /// the curve is one, except for what lies beyond its ends.
    pub density: Vec<f64>,
}

impl Curve {
    /// The place of the point `at`.
    pub fn place(&self, at: usize) -> f64 {
        let share = at as f64 / (self.density.len().max(2) - 1) as f64;
        self.ends[0] + (self.ends[1] - self.ends[0]) * share
    }

    /// The largest density.
    pub fn peak(&self) -> f64 {
        self.density.iter().copied().fold(0.0, f64::max)
    }

    /// The density at a place, between its neighbours; zero outside.
    pub fn at(&self, place: f64) -> f64 {
        let last = self.density.len().saturating_sub(1);
        let along = (place - self.ends[0]) / (self.ends[1] - self.ends[0]) * last as f64;
        if !(0.0..=last as f64).contains(&along) {
            return 0.0;
        }
        let low = along.floor() as usize;
        let share = along - along.floor();
        let high = self.density[(low + 1).min(last)];
        self.density[low] * (1.0 - share) + high * share
    }
}

/// One group with what is computed from its values.
#[derive(Clone, Debug, PartialEq)]
pub struct DistributionGroup {
    /// Its quartiles and counts.
    pub figures: BoxFigures,
    /// Its finite values, ascending.
    pub values: Vec<f64>,
    /// The width of the kernel; `None` for a group whose values are all alike, which has no curve.
    pub bandwidth: Option<f64>,
    /// Its density.
    pub curve: Option<Curve>,
}

/// Raw values by group. A group's curve is a kernel density: each value counts as a normal
/// distribution whose width is the bandwidth.
#[derive(Clone, Debug, PartialEq)]
pub struct Distribution {
    groups: Vec<DistributionGroup>,
    scale: [f64; 2],
}

/// Silverman's rule: 0.9 times the smaller of the standard deviation and the interquartile range by
/// 1.34, by the fifth root of the count. A range of zero is not used.
fn silverman(values: &[f64], figures: &BoxFigures) -> Option<f64> {
    let count = values.len() as f64;
    if values.len() < 2 {
        return None;
    }
    let mean = values.iter().map(|v| v / count).sum::<f64>();
    let variance = values.iter().map(|v| (v - mean).powi(2) / (count - 1.0));
    let deviation = variance.sum::<f64>().sqrt();
    let quartiles = figures.spread.map(|s| (s.q3 - s.q1) / 1.34);
    let width = quartiles
        .filter(|&q| q > 0.0)
        .map_or(deviation, |q| q.min(deviation));
    Some(0.9 * width * count.powf(-0.2)).filter(|h| h.is_finite() && *h > 0.0)
}

fn curve(values: &[f64], width: f64) -> Option<Curve> {
    let (first, last) = (values.first()?, values.last()?);
    // As far as a value at the end still counts clearly.
    let ends = [first - 3.0 * width, last + 3.0 * width];
    if !(ends[1] - ends[0]).is_finite() || ends[1] <= ends[0] {
        return None;
    }
    let mut curve = Curve {
        ends,
        density: vec![0.0; PLACES],
    };
    let factor = 1.0 / (values.len() as f64 * width * (2.0 * PI).sqrt());
    for at in 0..PLACES {
        let place = curve.place(at);
        let from = values.partition_point(|&v| v < place - REACH * width);
        let near = values[from..]
            .iter()
            .take_while(|&&v| v <= place + REACH * width);
        let sum: f64 = near
            .map(|v| (-0.5 * ((place - v) / width).powi(2)).exp())
            .sum();
        curve.density[at] = sum * factor;
    }
    curve.density.iter().all(|d| d.is_finite()).then_some(curve)
}

impl Distribution {
    /// The groups, with a bandwidth for each by Silverman's rule.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::LimitExceeded`], and
    /// [`ModelError::InvalidDomain`] for values too far apart.
    pub fn new(groups: Vec<BoxGroup>) -> Result<Distribution, ModelError> {
        Distribution::computed(groups, None)
    }

    /// The groups, all with this bandwidth.
    ///
    /// # Errors
    ///
    /// As [`Distribution::new`]; also [`ModelError::InvalidDomain`] for a bandwidth that is not
    /// above zero.
    pub fn with_bandwidth(groups: Vec<BoxGroup>, width: f64) -> Result<Distribution, ModelError> {
        if !width.is_finite() || width <= 0.0 {
            return Err(ModelError::InvalidDomain);
        }
        Distribution::computed(groups, Some(width))
    }

    fn computed(groups: Vec<BoxGroup>, width: Option<f64>) -> Result<Distribution, ModelError> {
        limit(groups.len(), super::PARTS, "special.parts")?;
        let count = groups
            .iter()
            .fold(0_usize, |sum, g| sum.saturating_add(g.values.len()));
        limit(count, MANY, "special.many")?;
        let values: Vec<Vec<f64>> = groups
            .iter()
            .map(|g| {
                let readings = g.values.iter().map(|&v| Reading::of(v));
                let mut values: Vec<f64> = readings.filter_map(Reading::value).collect();
                values.sort_by(f64::total_cmp);
                values
            })
            .collect();
        let Figures::Boxes(figures) = StatSpec::box_plot("", groups).figures()? else {
            return Err(ModelError::InvalidDomain);
        };
        let groups: Vec<DistributionGroup> = figures
            .into_iter()
            .zip(values)
            .map(|(figures, values)| {
                let bandwidth = width.or_else(|| silverman(&values, &figures));
                let curve = bandwidth.and_then(|w| curve(&values, w));
                DistributionGroup {
                    figures,
                    values,
                    bandwidth,
                    curve,
                }
            })
            .collect();
        let ends = groups.iter().flat_map(|g| {
            let curve = g.curve.iter().flat_map(|c| c.ends);
            let values = [g.values.first(), g.values.last()];
            curve.chain(values.into_iter().flatten().copied())
        });
        let ends: Vec<f64> = ends.collect();
        let scale = match extent(ends.iter().copied()) {
            Some(ends) => super::widened(ends),
            None if ends.is_empty() => [0.0, 1.0],
            None => return Err(ModelError::InvalidDomain),
        };
        Ok(Distribution { groups, scale })
    }

    /// The groups in order.
    pub fn groups(&self) -> &[DistributionGroup] {
        &self.groups
    }

    /// The values at both ends of the common axis.
    pub fn scale(&self) -> [f64; 2] {
        self.scale
    }

    /// The largest density of any group, by which all curves are drawn, so that equal areas mean
    /// equal shares.
    pub fn peak(&self) -> f64 {
        let peaks = self.groups.iter().filter_map(|g| g.curve.as_ref());
        peaks.map(Curve::peak).fold(0.0, f64::max)
    }

    /// The identity of a group.
    pub fn id(&self, at: usize) -> Option<&Id> {
        self.groups.get(at).map(|g| &g.figures.id)
    }
}
