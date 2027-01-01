//! Figures of plane geometry (`geometry-figures`): named points, some of them constructed from
//! others, and what joins and measures them. The y axis points up, as on paper.

mod axes;
mod draw;
mod formula;
mod mark;
mod place;
mod room;
#[cfg(test)]
mod tests;
mod text;

use std::collections::BTreeMap;

use crate::model::base::{Id, ModelError};

pub use axes::SchoolAxes;
pub use mark::{FigureMark, FigureTone};
pub use place::FigurePoint;

pub(super) use formula::FUNCTIONS;
pub(crate) use mark::Kind;
pub(crate) use room::{free_direction, wedge_distance};

/// The most points of a figure.
pub const MOST_FIGURE_POINTS: usize = 500;
/// The most marks of a figure.
pub const MOST_FIGURE_MARKS: usize = 500;
/// The most values of all curves of a figure together.
pub const MOST_CURVE_VALUES: usize = 50_000;

/// The largest number that a coordinate has, so that no square of one is too large.
const FARTHEST: f64 = 1e9;
/// How far a figure may reach on the screen, in points.
const WIDEST: f64 = 20_000.0;
/// Two places nearer to each other than this share of the figure are the same.
const SAME: f64 = 1e-9;

/// Points and marks that were checked and computed.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    points: Vec<FigurePoint>,
    places: Vec<[f64; 2]>,
    marks: Vec<FigureMark>,
    by_id: BTreeMap<Id, usize>,
    axes: Option<SchoolAxes>,
    units: [f32; 2],
    unit_name: String,
}

impl Figure {
    /// Computes the constructed points in their order and checks the marks. One unit is 48 points
    /// on the screen; see [`Figure::units`].
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] beyond the limits, [`ModelError::DuplicateId`] for two points
    /// of one identity, [`ModelError::UnknownId`] for a point that is not there or, in a
    /// construction, does not stand before it, [`ModelError::NonFinite`] for a place that is no
    /// finite number or too far away, and [`ModelError::InvalidDomain`] for a construction without
    /// a result, such as the crossing of parallel lines.
    pub fn new(points: Vec<FigurePoint>, marks: Vec<FigureMark>) -> Result<Figure, ModelError> {
        Figure::unfitted(points, marks)?.fits()
    }

    /// The same without a check of how wide it is, which depends on the units.
    fn unfitted(points: Vec<FigurePoint>, marks: Vec<FigureMark>) -> Result<Figure, ModelError> {
        let limit = |limit| Err(ModelError::LimitExceeded { limit });
        if points.len() > MOST_FIGURE_POINTS {
            return limit("figure_points");
        }
        if marks.len() > MOST_FIGURE_MARKS {
            return limit("figure_marks");
        }
        if marks.iter().map(FigureMark::values).sum::<usize>() > MOST_CURVE_VALUES {
            return limit("curve_values");
        }
        let (mut by_id, mut places) = (BTreeMap::new(), Vec::with_capacity(points.len()));
        for (index, point) in points.iter().enumerate() {
            let found = |id: &Id| {
                let at = by_id.get(id).copied();
                let place = at.and_then(|at: usize| places.get(at).copied());
                place.ok_or_else(|| ModelError::UnknownId { id: id.clone() })
            };
            let place: [f64; 2] = point.place(&found)?;
            // Also refuses what is no number.
            if !place.iter().all(|v| v.abs() <= FARTHEST) {
                return Err(ModelError::NonFinite { index });
            }
            if by_id.insert(point.id().clone(), index).is_some() {
                let id = point.id().clone();
                return Err(ModelError::DuplicateId { id });
            }
            places.push(place);
        }
        for (index, mark) in marks.iter().enumerate() {
            for id in mark.ends() {
                if !by_id.contains_key(id) {
                    return Err(ModelError::UnknownId { id: id.clone() });
                }
            }
            if !mark.is_finite() {
                return Err(ModelError::NonFinite { index });
            }
        }
        let figure = Figure {
            points,
            places,
            marks,
            by_id,
            axes: None,
            units: [48.0; 2],
            unit_name: String::new(),
        };
        figure.check_marks()?;
        Ok(figure)
    }

    /// Adds axes as in a school book, which cross at zero. Curves end at their ranges.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a range that is empty, or too wide for the units.
    pub fn axes(mut self, axes: SchoolAxes) -> Result<Figure, ModelError> {
        axes.check()?;
        self.axes = Some(axes);
        self.fits()
    }

    /// How many points on the screen one unit takes to the right and upwards.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] for a unit that is no positive number, that makes the figure
    /// wider than 20,000 points, or for two different units where the figure has a circle, an arc,
    /// an angle or a length, which they would distort.
    pub fn units(mut self, units: [f32; 2]) -> Result<Figure, ModelError> {
        let good = |v: &f32| v.is_finite() && *v > 0.0;
        let distorted = units[0] != units[1] && self.marks.iter().any(FigureMark::needs_equal);
        if !units.iter().all(good) || distorted {
            return Err(ModelError::InvalidDomain);
        }
        self.units = units;
        self.fits()
    }

    /// What a length is counted in, such as "cm", written after each length.
    #[must_use]
    pub fn unit_name(mut self, name: impl Into<String>) -> Figure {
        self.unit_name = name.into();
        self
    }

    /// The points, in the order of the host.
    pub fn points(&self) -> &[FigurePoint] {
        &self.points
    }

    /// The marks, in the order of the host.
    pub fn marks(&self) -> &[FigureMark] {
        &self.marks
    }

    /// Where a point stands, also a constructed one.
    pub fn place(&self, id: &Id) -> Option<[f64; 2]> {
        self.places.get(*self.by_id.get(id)?).copied()
    }

    /// The distance of two points.
    pub fn length(&self, from: &Id, to: &Id) -> Option<f64> {
        Some(distance(self.place(from)?, self.place(to)?))
    }

    /// The smaller angle at `at` between the directions to two other points, in degrees.
    pub fn angle(&self, from: &Id, at: &Id, to: &Id) -> Option<f64> {
        let (a, b) = self.sides(from, at, to)?;
        Some(cross(a, b).abs().atan2(dot(a, b)).to_degrees())
    }

    pub(crate) fn school_axes(&self) -> Option<&SchoolAxes> {
        self.axes.as_ref()
    }

    pub(crate) fn length_unit(&self) -> &str {
        &self.unit_name
    }

    /// Where a place is drawn, in points; the y axis of the screen points down.
    pub(crate) fn screen(&self, at: [f64; 2]) -> [f32; 2] {
        let [x, y] = self.units.map(f64::from);
        [(at[0] * x) as f32, (-at[1] * y) as f32]
    }

    pub(crate) fn point(&self, id: &Id) -> Option<&FigurePoint> {
        self.points.get(*self.by_id.get(id)?)
    }

    /// Where a point is drawn. Every point of a mark is there.
    pub(crate) fn drawn(&self, id: &Id) -> [f32; 2] {
        self.screen(self.place(id).unwrap_or_default())
    }

    pub(crate) fn unit(&self) -> [f32; 2] {
        self.units
    }

    /// The middle of all points as they are drawn; names and lengths stand away from it.
    pub(crate) fn middle(&self) -> [f32; 2] {
        let count = self.places.len().max(1) as f64;
        let sum = |side: usize| self.places.iter().map(|p| p[side]).sum::<f64>() / count;
        self.screen([sum(0), sum(1)])
    }

    fn sides(&self, from: &Id, at: &Id, to: &Id) -> Option<([f64; 2], [f64; 2])> {
        let at = self.place(at)?;
        Some((minus(self.place(from)?, at), minus(self.place(to)?, at)))
    }

    /// Refuses marks whose points stand in one place, which gives them no direction.
    fn check_marks(&self) -> Result<(), ModelError> {
        for mark in &self.marks {
            for [a, b] in mark.pairs() {
                let (Some(a), Some(b)) = (self.place(a), self.place(b)) else {
                    continue;
                };
                if is_same(a, b) {
                    return Err(ModelError::InvalidDomain);
                }
            }
        }
        Ok(())
    }

    /// Refuses a figure that is too wide on the screen.
    fn fits(self) -> Result<Figure, ModelError> {
        let far = |at: &[f64; 2]| self.screen(*at).iter().any(|v| f64::from(v.abs()) > WIDEST);
        let axes = self.axes.iter().flat_map(SchoolAxes::corners);
        let circles = self.marks.iter().filter_map(|m| m.radius(&self));
        let round = circles.map(|r| [r, r]);
        // Curves end at the axes; without axes they are drawn whole.
        let curves = self.marks.iter().filter(|_| self.axes.is_none());
        let curves = curves
            .flat_map(FigureMark::curve_values)
            .filter(|p| p.iter().all(|v| v.is_finite()));
        let places = self.places.iter().copied();
        let mut all = places.chain(axes).chain(round).chain(curves.copied());
        if all.any(|at| far(&at)) {
            return Err(ModelError::InvalidDomain);
        }
        Ok(self)
    }
}

pub(super) fn minus(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = minus(a, b);
    d[0].hypot(d[1])
}

/// Whether two places are the same but for rounding.
pub(super) fn is_same(a: [f64; 2], b: [f64; 2]) -> bool {
    let size = a.iter().chain(&b).fold(0.0, |m: f64, v| m.max(v.abs()));
    distance(a, b) <= size * SAME
}

/// How many digits a number needs after its point, at most two.
pub(super) fn decimals(value: f64) -> usize {
    let exact = |power: f64| {
        let near = (value * power).round() / power;
        (near - value).abs() < 1e-9 * value.abs().max(1.0)
    };
    match (exact(1.0), exact(10.0)) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    }
}
