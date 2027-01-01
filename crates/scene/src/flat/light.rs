//! Light in a 2D scene.

use crate::error::{SceneError, check};

/// The most lights of a scene.
pub const MAX_LIGHTS: usize = 256;

/// A lamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light2 {
    /// Where it is.
    pub at: [f32; 2],
    /// How far it reaches. It gets weaker on the way and ends without an edge.
    pub radius: f32,
    /// Its color in sRGB from 0 to 1. It does not follow the theme.
    pub color: [f32; 3],
    /// How strong it is in its middle, from 0 to 1.
    pub strength: f32,
    /// The direction in radians, clockwise from the right, and the angle from there to the edge
    /// of its cone; `None` shines all around.
    pub cone: Option<[f32; 2]>,
}

impl Light2 {
    /// A white lamp of full strength that shines all around.
    pub fn new(at: [f32; 2], radius: f32) -> Light2 {
        Light2 {
            at,
            radius,
            color: [1.0; 3],
            strength: 1.0,
            cone: None,
        }
    }

    /// Its color in sRGB from 0 to 1.
    pub fn color(mut self, color: [f32; 3]) -> Light2 {
        self.color = color;
        self
    }

    /// How strong it is in its middle, from 0 to 1.
    pub fn strength(mut self, strength: f32) -> Light2 {
        self.strength = strength;
        self
    }

    /// Shines only in this direction, up to this angle on both sides, both in radians.
    pub fn cone(mut self, direction: f32, half: f32) -> Light2 {
        self.cone = Some([direction, half]);
        self
    }
}

/// The light of a scene. Objects that [cast shadows](super::Object2::casting) stop it, and objects
/// that [glow](super::Object2::glowing) show in their own color.
#[derive(Clone, Debug, PartialEq)]
pub struct Lighting {
    pub(crate) everywhere: [f32; 3],
    pub(crate) lights: Vec<Light2>,
}

impl Lighting {
    /// The lights, and the light that is everywhere, in sRGB from 0 to 1: black is a night without a
    /// moon, and white shows the scene as it is without light.
    pub fn new(everywhere: [f32; 3], lights: Vec<Light2>) -> Result<Lighting, SceneError> {
        if lights.len() > MAX_LIGHTS {
            let (what, limit) = ("lights", MAX_LIGHTS);
            return Err(SceneError::TooMany { what, limit });
        }
        check(&everywhere, "the light")?;
        for light in &lights {
            let [x, y] = light.at;
            check(&[x, y, light.radius, light.strength], "a light")?;
            check(&light.color, "a light")?;
            check(&light.cone.unwrap_or_default(), "a light")?;
            if light.radius <= 0.0 {
                let reason = "a light needs a radius above zero";
                return Err(SceneError::BadShape { reason });
            }
        }
        Ok(Lighting { everywhere, lights })
    }
}
