//! Both scales of a plot with its size: where values are (`scene.axes`, `RTR-014`).

use super::dash::Anchors;
use super::scale::Scale;
use super::types::{Axis, Candle, Sample, Viewport};

/// Positions stay within this, so that values far outside a window remain drawable.
const FARTHEST: f32 = 1_000_000.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Projection {
    pub(super) x: Scale,
    pub(super) y: Scale,
    pub(super) view: Viewport,
    /// A band axis counts downwards, so that row 0 is at the top.
    band_y: bool,
    pub(super) width: f32,
    pub(super) height: f32,
    /// Device pixels per point.
    pub(super) scale: f32,
}

fn bounded(position: f32) -> f32 {
    if position.is_nan() {
        0.0
    } else {
        position.clamp(-FARTHEST, FARTHEST)
    }
}

impl Projection {
    pub(super) fn new(x: Axis, y: Axis, view: Viewport, size: [f32; 3]) -> Projection {
        Projection {
            x: Scale::new(x, view.x),
            y: Scale::new(y, view.y),
            view,
            band_y: y == Axis::Band,
            width: size[0],
            height: size[1],
            scale: size[2],
        }
    }

    /// Whether the plot draws nothing and has no hits: it has no size yet, or a logarithmic axis
    /// whose window does not start above zero.
    pub(super) fn is_empty(&self) -> bool {
        self.width <= 0.0
            || self.height <= 0.0
            || !self.x.shows(self.view.x.start())
            || !self.y.shows(self.view.y.start())
    }

    /// The value of a sample, if it is present and both axes have a place for it.
    pub(super) fn shown(&self, sample: &Sample) -> Option<f64> {
        sample
            .y
            .filter(|&y| self.x.shows(sample.x) && self.y.shows(y))
    }

    /// Whether both axes have a place for every value of a candle.
    pub(super) fn shows_candle(&self, candle: &Candle) -> bool {
        self.x.shows(candle.t_ms as f64) && self.y.shows(candle.low)
    }

    pub(super) fn px(&self, value: f64) -> f32 {
        bounded(self.x.position(value, self.width))
    }

    pub(super) fn py(&self, value: f64) -> f32 {
        let along = self.y.position(value, self.height);
        bounded(if self.band_y {
            along
        } else {
            self.height - along
        })
    }

    /// Where a value is, in 64 bits and without the bound of the positions, for geometry that
    /// still has to be cut. The bound here only keeps differences of positions finite.
    pub(super) fn exact(&self, x: f64, y: f64) -> [f64; 2] {
        let along = |scale: Scale, value: f64, length: f32| {
            (scale.fraction(value) * f64::from(length)).clamp(-1e150, 1e150)
        };
        let down = along(self.y, y, self.height);
        [
            along(self.x, x, self.width),
            if self.band_y {
                down
            } else {
                f64::from(self.height) - down
            },
        ]
    }

    /// Top and bottom of the bar of a row, if the row is visible on a band axis.
    pub(super) fn row(&self, row: u32) -> Option<(f32, f32)> {
        let (top, bottom) = self.y.band_range(row, self.height)?;
        Some((bounded(top), bounded(bottom)))
    }

    /// Where the patterns of broken lines are tied to the data.
    pub(super) fn anchors(&self) -> Option<Anchors> {
        let ends = [self.view.x.start(), self.view.x.end()].map(|v| self.x.transform(v));
        Anchors::of(ends, self.width)
    }

    /// How wide a distance in points is, in the units of [`Scale::transform`] of the x axis:
    /// x units, or decades on a logarithmic axis.
    pub(super) fn x_units(&self, points: f32) -> f64 {
        f64::from(points) * self.x.span() / f64::from(self.width)
    }

    /// How many x units a distance in points is, to the right of `value`.
    pub(super) fn x_units_at(&self, points: f32, value: f64) -> f64 {
        if self.x.is_log() {
            self.x
                .inverse(self.x.transform(value) + self.x_units(points))
                - value
        } else {
            self.x_units(points)
        }
    }

    /// The same as [`Projection::x_units`] for the y axis.
    pub(super) fn y_units(&self, points: f32) -> f64 {
        f64::from(points) * self.y.span() / f64::from(self.height)
    }
}
