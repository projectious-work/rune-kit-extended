//! Many courses in little room: each row is cut into bands that lie on top of each other.

use std::sync::Arc;

use super::{PARTS, SpecialSeries, extent, full, limit, unique, widened};
use crate::model::base::ModelError;
use crate::model::chart::AxisKind;

/// The most places of time, and the most values of all rows.
const PLACES: usize = 5_000;
const VALUES: usize = 50_000;
/// The most bands of a row.
const BANDS: usize = 4;

/// Rows over one common axis. A row shows how far its values are from the base, in as many
/// bands as `bands`; values below the base have another color and hang from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Horizon {
    x: Arc<[f64]>,
    kind: AxisKind,
    series: Vec<SpecialSeries>,
    bands: usize,
    base: f64,
    reach: f64,
    ends: [f64; 2],
}

impl Horizon {
    /// Rows of values at the places `x`, which rise, in three bands from zero.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] and [`ModelError::OutOfOrder`] for `x`, [`ModelError::DuplicateId`],
    /// [`ModelError::LimitExceeded`], also for a row with more values than places, and [`ModelError::InvalidDomain`] for values too far apart
    /// or an axis that is neither numbers nor time.
    pub fn new(
        x: impl Into<Arc<[f64]>>,
        kind: AxisKind,
        series: Vec<SpecialSeries>,
    ) -> Result<Horizon, ModelError> {
        let x = x.into();
        limit(series.len(), PARTS, "special.parts")?;
        limit(x.len(), PLACES, "special.places")?;
        limit(x.len() * series.len(), VALUES, "special.values")?;
        if let Some(index) = x.iter().position(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if let Some(at) = x.windows(2).position(|p| p[0] >= p[1]) {
            return Err(ModelError::OutOfOrder { index: at + 1 });
        }
        if !matches!(kind, AxisKind::Linear | AxisKind::Time) {
            return Err(ModelError::InvalidDomain);
        }
        unique(series.iter().map(|s| &s.id))?;
        let series = full(series, x.len())?;
        let ends = match (x.first(), x.last()) {
            (Some(&a), Some(&b)) if (b - a).is_finite() => widened([a, b]),
            (None, _) => [0.0, 1.0],
            _ => return Err(ModelError::InvalidDomain),
        };
        let mut horizon = Horizon {
            x,
            kind,
            series,
            bands: 3,
            base: 0.0,
            reach: 1.0,
            ends,
        };
        horizon.measure()?;
        Ok(horizon)
    }

    fn measure(&mut self) -> Result<(), ModelError> {
        let values = self.series.iter().flat_map(|s| s.values.iter().flatten());
        let away = values
            .filter(|v| v.is_finite())
            .map(|v| (v - self.base).abs());
        let reach = away.fold(0.0, f64::max);
        if !reach.is_finite() || extent([-reach, reach].into_iter()).is_none() {
            return Err(ModelError::InvalidDomain);
        }
        self.reach = if reach > 0.0 { reach } else { 1.0 };
        Ok(())
    }

    /// The same with one to four bands.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for another number.
    pub fn bands(mut self, bands: usize) -> Result<Horizon, ModelError> {
        if !(1..=BANDS).contains(&bands) {
            return Err(ModelError::InvalidDomain);
        }
        self.bands = bands;
        Ok(self)
    }

    /// The same measured from `base`, such as a target or an average.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a base that is not finite or too far away.
    pub fn base(mut self, base: f64) -> Result<Horizon, ModelError> {
        if !base.is_finite() {
            return Err(ModelError::InvalidDomain);
        }
        self.base = base;
        self.measure()?;
        Ok(self)
    }

    /// The places.
    pub fn x(&self) -> &[f64] {
        &self.x
    }

    /// What the places are.
    pub fn kind(&self) -> &AxisKind {
        &self.kind
    }

    /// The first and the last place, apart from each other.
    pub fn ends(&self) -> [f64; 2] {
        self.ends
    }

    /// The rows.
    pub fn series(&self) -> &[SpecialSeries] {
        &self.series
    }

    /// The number of bands.
    pub fn band_count(&self) -> usize {
        self.bands
    }

    /// Where the bands begin.
    pub fn base_value(&self) -> f64 {
        self.base
    }

    /// How far one band reaches.
    pub fn band_height(&self) -> f64 {
        self.reach / self.bands as f64
    }

    /// How much of the band `band` a value fills, from 0 to 1, on its side of the base: `[above, below]`.
    pub fn filled(&self, value: f64, band: usize) -> [f64; 2] {
        let high = self.band_height();
        let of = |away: f64| ((away - high * band as f64) / high).clamp(0.0, 1.0);
        [of(value - self.base), of(self.base - value)]
    }
}
