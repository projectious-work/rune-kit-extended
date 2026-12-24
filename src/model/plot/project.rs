//! Both scales of a plot with its size: where values are (`scene.axes`, `RTR-014`).

use super::scale::Scale;
use super::types::{Axis, Viewport, Window};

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

    /// Whether the plot has no size yet, and so draws nothing and has no hits.
    pub(super) fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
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
        let along = |value: f64, window: Window, length: f32| {
            ((value - window.start()) / window.width() * f64::from(length)).clamp(-1e150, 1e150)
        };
        let down = along(y, self.view.y, self.height);
        [
            along(x, self.view.x, self.width),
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

    /// How many x units a distance in points is.
    pub(super) fn x_units(&self, points: f32) -> f64 {
        f64::from(points) * self.view.x.width() / f64::from(self.width)
    }

    /// How many y units a distance in points is.
    pub(super) fn y_units(&self, points: f32) -> f64 {
        f64::from(points) * self.view.y.width() / f64::from(self.height)
    }
}
