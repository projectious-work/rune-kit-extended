//! Shares of a whole as the slices of a circle (`SPR-040` to `SPR-044`): one circle, several rings, or
//! a circle whose small slices stand larger beside it.

use super::{PARTS, SpecialSeries, limit, unique};
use crate::model::base::{Id, ModelError};

/// The most rings of one chart; more are too thin to read.
const RINGS: usize = 8;
/// The hole in the middle of rings, as a share of the radius.
const HOLE: f64 = 0.3;
/// The largest hole.
const WIDEST: f64 = 0.9;

/// What a slice stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct PieSlice {
    /// Its identity, unique within its chart.
    pub id: Id,
    /// Its name.
    pub title: String,
    /// Whether it is pulled out of the circle, to point at it.
    pub pulled: bool,
}

impl PieSlice {
    /// A slice in its place.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> PieSlice {
        PieSlice {
            id: Id::new(id),
            title: title.into(),
            pulled: false,
        }
    }

    /// The same slice, pulled out of the circle.
    #[must_use]
    pub fn pulled(mut self) -> PieSlice {
        self.pulled = true;
        self
    }
}

/// How the last slices are shown larger beside the circle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PieRest {
    /// As a second, smaller circle.
    Pie,
    /// As a bar of parts on top of each other, whose heights are easier to compare.
    Bar,
}

/// Shares of a whole as slices of a circle, from the top and clockwise.
///
/// ```
/// use rune_kit_extended::model::chart::{Pie, PieRest, PieSlice, SpecialSpec};
///
/// let slices = [("de", "Germany"), ("fr", "France"), ("es", "Spain"), ("pt", "Portugal")];
/// let slices = slices.map(|(id, title)| PieSlice::new(id, title)).to_vec();
/// let sales = Pie::new(slices, vec![Some(60.0), Some(30.0), Some(7.0), Some(3.0)])?;
/// assert_eq!(sales.share(0, 0), Some(0.6));
/// // The last two would be hard to see, so a bar beside the circle shows them larger.
/// let spec = SpecialSpec::new("Sales", sales.rest(2, PieRest::Bar)?).unit("€");
/// # let _ = spec;
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Pie {
    slices: Vec<PieSlice>,
    rings: Vec<SpecialSeries>,
    totals: Vec<f64>,
    hole: f64,
    rest: Option<(usize, PieRest)>,
}

/// What a value takes of the circle: nothing if it is missing, negative or not finite.
fn drawn(value: Option<f64>) -> f64 {
    value.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0)
}

impl Pie {
    /// One circle with a value for each slice.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`], [`ModelError::InvalidDomain`] where there are not as many values
    /// as slices or their sum exceeds the numbers, and [`ModelError::LimitExceeded`] for more than
    /// 100 slices.
    pub fn new(slices: Vec<PieSlice>, values: Vec<Option<f64>>) -> Result<Pie, ModelError> {
        let ring = SpecialSeries {
            id: Id::new("pie"),
            title: String::new(),
            values: values.into(),
        };
        let mut made = Pie::rings(slices, vec![ring])?;
        made.hole = 0.0;
        Ok(made)
    }

    /// One ring for each series, from the inside to the outside, with a value for each slice.
    ///
    /// # Errors
    ///
    /// As [`Pie::new`], also for no ring or more than 8.
    pub fn rings(slices: Vec<PieSlice>, rings: Vec<SpecialSeries>) -> Result<Pie, ModelError> {
        limit(slices.len(), PARTS, "special.parts")?;
        limit(rings.len(), RINGS, "special.rings")?;
        unique(slices.iter().map(|s| &s.id))?;
        unique(rings.iter().map(|r| &r.id))?;
        let fits = rings.iter().all(|r| r.values.len() == slices.len());
        let sum = |r: &SpecialSeries| r.values.iter().map(|&v| drawn(v)).sum::<f64>();
        let totals: Vec<f64> = rings.iter().map(sum).collect();
        if rings.is_empty() || !fits || totals.iter().any(|t| !t.is_finite()) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(Pie {
            slices,
            rings,
            totals,
            hole: HOLE,
            rest: None,
        })
    }

    /// A hole in the middle, as a share of the radius from 0 to 0.9.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for another share.
    pub fn hole(mut self, share: f64) -> Result<Pie, ModelError> {
        if !(0.0..=WIDEST).contains(&share) {
            return Err(ModelError::InvalidDomain);
        }
        self.hole = share;
        Ok(self)
    }

    /// Shows the slices from the place `from` on larger beside the circle, which has one slice for
    /// all of them.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for several rings and where no slice would be left on one of
    /// the sides.
    pub fn rest(mut self, from: usize, shown: PieRest) -> Result<Pie, ModelError> {
        if self.rings.len() != 1 || from == 0 || from >= self.slices.len() {
            return Err(ModelError::InvalidDomain);
        }
        self.rest = Some((from, shown));
        Ok(self)
    }

    /// The slices.
    pub fn slices(&self) -> &[PieSlice] {
        &self.slices
    }

    /// The rings from the inside to the outside; a circle has one.
    pub fn all_rings(&self) -> &[SpecialSeries] {
        &self.rings
    }

    /// The hole as a share of the radius.
    pub fn hole_share(&self) -> f64 {
        self.hole
    }

    /// From which place on the slices stand beside the circle, and how.
    pub fn rest_from(&self) -> Option<(usize, PieRest)> {
        self.rest
    }

    /// The sum of a ring.
    pub fn total(&self, ring: usize) -> f64 {
        self.totals.get(ring).copied().unwrap_or(0.0)
    }

    /// The share of a slice in its ring, from 0 to 1; `None` where it has no value above or at zero
    /// or the ring is empty.
    pub fn share(&self, ring: usize, slice: usize) -> Option<f64> {
        let value = *self.rings.get(ring)?.values.get(slice)?;
        let total = self.total(ring);
        let given = value.is_some_and(|v| v.is_finite() && v >= 0.0);
        (given && total > 0.0).then(|| drawn(value) / total)
    }

    /// Where these slices begin and end when they fill a circle that begins at `start`, in turns.
    pub(crate) fn turns(
        &self,
        ring: usize,
        slices: std::ops::Range<usize>,
        start: f64,
    ) -> Vec<[f32; 2]> {
        let values = slices.map(|s| drawn(self.rings[ring].values[s]));
        let values: Vec<f64> = values.collect();
        let sum: f64 = values.iter().sum();
        let mut before = 0.0;
        let turn = |of: f64| (start + if sum > 0.0 { of / sum } else { 0.0 }) as f32;
        let ends = values.into_iter().map(|v| {
            let from = before;
            before += v;
            [turn(from), turn(before)]
        });
        ends.collect()
    }
}
