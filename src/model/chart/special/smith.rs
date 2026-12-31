//! Impedances in the plane of their reflection.

use super::{PARTS, VALUES, limit, unique};
use crate::model::base::{Id, ModelError};

/// One impedance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmithPoint {
    /// Where it was measured, such as a frequency in megahertz.
    pub at: Option<f64>,
    /// Resistance and reactance in ohms.
    pub impedance: [f64; 2],
}

impl SmithPoint {
    /// An impedance at a frequency.
    pub fn new(at: impl Into<Option<f64>>, resistance: f64, reactance: f64) -> SmithPoint {
        SmithPoint {
            at: at.into(),
            impedance: [resistance, reactance],
        }
    }
}

/// Impedances under one name, connected in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct SmithSeries {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// The impedances.
    pub points: Vec<SmithPoint>,
}

impl SmithSeries {
    /// A series of impedances.
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        points: Vec<SmithPoint>,
    ) -> SmithSeries {
        SmithSeries {
            id: Id::new(id),
            title: title.into(),
            points,
        }
    }
}

/// Impedances against one reference.
#[derive(Clone, Debug, PartialEq)]
pub struct Smith {
    reference: f64,
    series: Vec<SmithSeries>,
}

impl Smith {
    /// These series against a reference in ohms, most often 50.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a reference that is not above zero,
    /// [`ModelError::DuplicateId`] and [`ModelError::LimitExceeded`].
    pub fn new(reference: f64, series: Vec<SmithSeries>) -> Result<Smith, ModelError> {
        if !reference.is_finite() || reference <= 0.0 {
            return Err(ModelError::InvalidDomain);
        }
        limit(series.len(), PARTS, "special.parts")?;
        let count = series
            .iter()
            .fold(0_usize, |sum, s| sum.saturating_add(s.points.len()));
        limit(count, VALUES, "special.values")?;
        unique(series.iter().map(|s| &s.id))?;
        Ok(Smith { reference, series })
    }

    /// The reference in ohms.
    pub fn reference(&self) -> f64 {
        self.reference
    }

    /// The series.
    pub fn series(&self) -> &[SmithSeries] {
        &self.series
    }

    /// The reflection of an impedance: `(z - 1) / (z + 1)` for `z` the impedance by the reference,
    /// as real and imaginary part. `None` where a number is not finite or the resistance is
    /// negative: such an impedance lies outside the chart.
    pub fn reflection(&self, impedance: [f64; 2]) -> Option<[f64; 2]> {
        let [r, x] = impedance.map(|v| v / self.reference);
        if !r.is_finite() || !x.is_finite() || r < 0.0 {
            return None;
        }
        // 1 - 2 / (z + 1), which stays exact enough for huge impedances.
        let (re, im) = (r + 1.0, x);
        let size = re.hypot(im);
        let (re, im) = (re / size, im / size);
        Some([1.0 - 2.0 * re / size, 2.0 * im / size])
    }

    /// The standing wave ratio of a reflection; `None` for a full one, which has none.
    pub fn standing_wave([re, im]: [f64; 2]) -> Option<f64> {
        let size = re.hypot(im);
        (size < 1.0 - 1e-12).then(|| (1.0 + size) / (1.0 - size))
    }
}
