//! Many small things as one figure, such as particles.

use std::sync::Arc;

use super::Picture;
use crate::error::{SceneError, check};

/// The most sparks of one figure.
pub const MAX_SPARKS: usize = 100_000;

/// One small thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    /// Where its middle is, from the place of the object.
    pub at: [f32; 2],
    /// Its size from edge to edge.
    pub size: f32,
    /// Its turn in radians, clockwise. Only one with a picture shows it.
    pub turn: f32,
    /// Its color in sRGB with its opacity, all from 0 to 1. It does not follow the theme.
    pub color: [f32; 4],
}

/// Many small things that are drawn in their order, such as sparks, smoke, rain or dust.
#[derive(Clone, Debug, PartialEq)]
pub struct Sparks {
    pub(crate) all: Vec<Spark>,
    pub(crate) softness: f32,
    pub(crate) adds: bool,
    pub(crate) picture: Option<(Arc<Picture>, [u32; 4])>,
    /// The box around all: left, top, right and bottom.
    pub(crate) bounds: [f32; 4],
}

impl Sparks {
    /// Round things with a sharp edge.
    pub fn new(all: Vec<Spark>) -> Result<Sparks, SceneError> {
        if all.len() > MAX_SPARKS {
            let (what, limit) = ("sparks", MAX_SPARKS);
            return Err(SceneError::TooMany { what, limit });
        }
        let mut bounds = [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ];
        for spark in &all {
            let Spark {
                at: [x, y],
                size,
                turn,
                color,
            } = *spark;
            check(&[x, y, size, turn], "a spark")?;
            check(&color, "a spark")?;
            // A square that turns reaches further than its half size.
            let far = size.abs() * std::f32::consts::FRAC_1_SQRT_2;
            bounds = [
                bounds[0].min(x - far),
                bounds[1].min(y - far),
                bounds[2].max(x + far),
                bounds[3].max(y + far),
            ];
        }
        if all.is_empty() {
            bounds = [0.0; 4];
        }
        Ok(Sparks {
            all,
            softness: 0.0,
            adds: false,
            picture: None,
            bounds,
        })
    }

    /// How much of each one fades towards its edge: 0 is sharp, and 1 fades from the middle, such
    /// as for smoke.
    pub fn soft(mut self, softness: f32) -> Sparks {
        self.softness = if softness.is_nan() {
            0.0
        } else {
            softness.clamp(0.0, 1.0)
        };
        self
    }

    /// Adds its light to what is below instead of covering it, such as for fire.
    pub fn adding(mut self) -> Sparks {
        self.adds = true;
        self
    }

    /// Shows a part of a picture, as left, top, width and height in pixels, in the color of each
    /// spark instead of a round spot.
    pub fn picture(mut self, picture: Arc<Picture>, part: [u32; 4]) -> Result<Sparks, SceneError> {
        picture.holds(part)?;
        self.picture = Some((picture, part));
        Ok(self)
    }
}
