//! Values on a grid, and the lines and bands of equal value in it.

use std::sync::Arc;

use super::{extent, limit, widened};
use crate::model::base::ModelError;
use crate::model::chart::Reading;
use crate::model::plot::{Axis, Scale, Window};

/// The most values of a field, and the most levels.
const CELLS: usize = 20_000;
const LEVELS: usize = 30;
/// About how many levels there are unless the host names them.
const USUAL: u32 = 8;

/// The line at one level: pieces between two places each.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    /// The value along the line.
    pub level: f64,
    /// Straight pieces, each from one place to another.
    pub pieces: Vec<[[f64; 2]; 2]>,
}

/// The area between two levels, as triangles.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldBand {
    /// The values at both ends.
    pub ends: [f64; 2],
    /// Three corners each.
    pub triangles: Vec<[[f64; 2]; 3]>,
}

/// Values at each crossing of the places `x` and `y`.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    x: Vec<f64>,
    y: Vec<f64>,
    values: Arc<[Option<f64>]>,
    scale: [f64; 2],
    levels: Vec<f64>,
    contours: Vec<Contour>,
    bands: Vec<FieldBand>,
}

fn places(of: &[f64]) -> Result<(), ModelError> {
    if let Some(index) = of.iter().position(|v| !v.is_finite()) {
        return Err(ModelError::NonFinite { index });
    }
    if let Some(at) = of.windows(2).position(|p| p[0] >= p[1]) {
        return Err(ModelError::OutOfOrder { index: at + 1 });
    }
    match (of.first(), of.last()) {
        (Some(a), Some(b)) if b > a && (b - a).is_finite() => Ok(()),
        _ => Err(ModelError::InvalidDomain),
    }
}

type Corner = ([f64; 2], f64);

/// Where the way from `a` to `b` has the value `level`.
fn between(a: Corner, b: Corner, level: f64) -> [f64; 2] {
    let share = ((level - a.1) / (b.1 - a.1)).clamp(0.0, 1.0);
    let at = |i: usize| a.0[i] + (b.0[i] - a.0[i]) * share;
    [at(0), at(1)]
}

/// The part of a polygon whose values are on one side of `level`.
fn cut(corners: &[Corner], level: f64, above: bool) -> Vec<Corner> {
    let keeps = |c: &Corner| if above { c.1 >= level } else { c.1 <= level };
    let mut out = Vec::with_capacity(corners.len() + 1);
    for (i, &corner) in corners.iter().enumerate() {
        let next = corners[(i + 1) % corners.len()];
        if keeps(&corner) {
            out.push(corner);
        }
        if keeps(&corner) != keeps(&next) {
            out.push((between(corner, next, level), level));
        }
    }
    out
}

impl Field {
    /// The values of the rows `y` from first to last, each along `x`, with levels at round numbers.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`] and [`ModelError::OutOfOrder`] for the places, which rise,
    /// [`ModelError::InvalidDomain`] for fewer than two of them, another number of values or values
    /// too far apart, and [`ModelError::LimitExceeded`].
    pub fn new(
        x: Vec<f64>,
        y: Vec<f64>,
        values: impl Into<Arc<[Option<f64>]>>,
    ) -> Result<Field, ModelError> {
        let values = values.into();
        limit(x.len().saturating_mul(y.len()), CELLS, "special.field")?;
        places(&x)?;
        places(&y)?;
        if values.len() != x.len() * y.len() {
            return Err(ModelError::InvalidDomain);
        }
        let read = || values.iter().filter_map(|&v| super::finite(v));
        let scale = match extent(read()) {
            Some(ends) => widened(ends),
            None if read().next().is_none() => [0.0, 1.0],
            None => return Err(ModelError::InvalidDomain),
        };
        let window = Window::new(scale[0], scale[1])?;
        let ticks = Scale::new(Axis::Linear, window).ticks(USUAL).values;
        let inner = ticks.into_iter().filter(|&l| l > scale[0] && l < scale[1]);
        let mut field = Field {
            x,
            y,
            values,
            scale,
            levels: inner.collect(),
            contours: Vec::new(),
            bands: Vec::new(),
        };
        field.trace();
        Ok(field)
    }

    /// The same with lines at these levels, which rise.
    ///
    /// # Errors
    ///
    /// [`ModelError::NonFinite`], [`ModelError::OutOfOrder`] and [`ModelError::LimitExceeded`].
    pub fn levels(mut self, levels: Vec<f64>) -> Result<Field, ModelError> {
        limit(levels.len(), LEVELS, "special.levels")?;
        if let Some(index) = levels.iter().position(|v| !v.is_finite()) {
            return Err(ModelError::NonFinite { index });
        }
        if let Some(at) = levels.windows(2).position(|p| p[0] >= p[1]) {
            return Err(ModelError::OutOfOrder { index: at + 1 });
        }
        self.levels = levels;
        self.trace();
        Ok(self)
    }

    /// The lines and bands. Each cell of the grid is cut into two triangles, in which the value
    /// changes evenly, so that a line never ends inside the field. A cell with a corner without a
    /// value stays empty.
    fn trace(&mut self) {
        let [low, high] = self.scale;
        let inner = self.levels.iter().copied().filter(|&l| l > low && l < high);
        let edges: Vec<f64> = [low].into_iter().chain(inner).chain([high]).collect();
        let mut bands: Vec<FieldBand> = edges
            .windows(2)
            .map(|p| FieldBand {
                ends: [p[0], p[1]],
                triangles: Vec::new(),
            })
            .collect();
        let line = |&level: &f64| Contour {
            level,
            pieces: Vec::new(),
        };
        let mut contours: Vec<Contour> = self.levels.iter().map(line).collect();
        for triangle in self.triangles() {
            for contour in &mut contours {
                contour.pieces.extend(piece(&triangle, contour.level));
            }
            let values = triangle.map(|c| c.1);
            let least = values.into_iter().fold(f64::INFINITY, f64::min);
            let most = values.into_iter().fold(f64::NEG_INFINITY, f64::max);
            for band in &mut bands {
                if band.ends[1] < least || band.ends[0] > most {
                    continue;
                }
                let part = cut(&cut(&triangle, band.ends[0], true), band.ends[1], false);
                let fan = part.windows(2).skip(1);
                let whole = fan.map(|p| [part[0].0, p[0].0, p[1].0]);
                band.triangles
                    .extend(whole.filter(|t| t[0] != t[1] && t[1] != t[2]));
            }
        }
        self.contours = contours;
        self.bands = bands;
    }

    fn triangles(&self) -> Vec<[Corner; 3]> {
        let corner = |column: usize, row: usize| {
            let value = self.reading(column, row).value()?;
            Some(([self.x[column], self.y[row]], value))
        };
        let mut out = Vec::new();
        for row in 1..self.y.len() {
            for column in 1..self.x.len() {
                let corners = [
                    corner(column - 1, row - 1),
                    corner(column, row - 1),
                    corner(column, row),
                    corner(column - 1, row),
                ];
                if let [Some(a), Some(b), Some(c), Some(d)] = corners {
                    out.extend([[a, b, c], [a, c, d]]);
                }
            }
        }
        out
    }

    /// The places along the horizontal axis.
    pub fn x(&self) -> &[f64] {
        &self.x
    }

    /// The places along the vertical axis.
    pub fn y(&self) -> &[f64] {
        &self.y
    }

    /// The value at a crossing.
    pub fn reading(&self, column: usize, row: usize) -> Reading {
        let value = self.values.get(row * self.x.len() + column).copied();
        Reading::of(value.flatten())
    }

    /// The smallest and the largest value.
    pub fn scale(&self) -> [f64; 2] {
        self.scale
    }

    /// The lines, in rising order of their levels.
    pub fn contours(&self) -> &[Contour] {
        &self.contours
    }

    /// The areas between the levels, in rising order.
    pub fn bands(&self) -> &[FieldBand] {
        &self.bands
    }
}

/// The line at `level` through a triangle. A corner exactly at the level counts as above it, so
/// that two triangles agree about their common edge.
fn piece(corners: &[Corner; 3], level: f64) -> Option<[[f64; 2]; 2]> {
    let above = corners.map(|c| c.1 >= level);
    let mut ends = Vec::with_capacity(2);
    for i in 0..3 {
        let next = (i + 1) % 3;
        if above[i] != above[next] {
            ends.push(between(corners[i], corners[next], level));
        }
    }
    match ends[..] {
        [a, b] if a != b => Some([a, b]),
        _ => None,
    }
}
