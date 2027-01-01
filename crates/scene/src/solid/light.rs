//! The light of a 3D scene.

use glam::Vec3;

use crate::error::{SceneError, check};

/// The most lamps of one scene.
pub const MAX_LAMPS: usize = 256;
/// How many pictures of shadows lamps have together: a spot needs one, another lamp six.
pub const MAX_SHADOW_FACES: usize = 12;

/// A light that comes from far away, the same everywhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    /// Where it stands, as a direction from the scene; the length does not count.
    pub toward: [f32; 3],
    /// Its color in sRGB.
    pub color: [f32; 3],
    /// How bright it is; 1 lights a white surface that faces it fully.
    pub strength: f32,
    /// Whether objects cast shadows.
    pub shadows: bool,
    /// How far from the camera shadows show, or nothing for as far as the scene goes. Shadows get
    /// coarser with it: in a scene that is thousands of units deep set it, such as to 40 or 100.
    pub reach: Option<f32>,
}

impl Sun {
    /// A white sun with shadows.
    pub fn new(toward: [f32; 3]) -> Sun {
        Sun {
            toward,
            color: [1.0; 3],
            strength: 1.0,
            shadows: true,
            reach: None,
        }
    }
}

/// The direction of a spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// Where it shines to; the length does not count.
    pub along: [f32; 3],
    /// Half of its opening in radians, below a quarter turn.
    pub angle: f32,
    /// Which part of the opening is its soft edge, from 0 to 1.
    pub soft: f32,
}

/// A light at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// The place.
    pub at: [f32; 3],
    /// Its color in sRGB.
    pub color: [f32; 3],
    /// How bright it is; 1 lights a white surface at a distance of 1 as the sun does.
    pub strength: f32,
    /// Beyond this distance it lights nothing.
    pub reach: f32,
    /// Where a spot shines to, or nothing for a lamp that shines everywhere.
    pub spot: Option<Spot>,
    /// Whether objects cast shadows, within [`MAX_SHADOW_FACES`].
    pub shadows: bool,
}

impl Lamp {
    /// A white lamp that shines everywhere, without shadows.
    pub fn new(at: [f32; 3], strength: f32, reach: f32) -> Lamp {
        Lamp {
            at,
            color: [1.0; 3],
            strength,
            reach,
            spot: None,
            shadows: false,
        }
    }

    /// Its color in sRGB.
    pub fn color(mut self, color: [f32; 3]) -> Lamp {
        self.color = color;
        self
    }

    /// Makes it a spot that shines along a direction; `angle` is half of its opening in radians.
    pub fn spot(mut self, along: [f32; 3], angle: f32) -> Lamp {
        self.spot = Some(Spot {
            along,
            angle,
            soft: 0.2,
        });
        self
    }

    /// Lets objects cast shadows.
    pub fn shadows(mut self) -> Lamp {
        self.shadows = true;
        self
    }

    /// How many pictures its shadows need.
    pub(crate) fn faces(&self) -> usize {
        match (self.shadows, self.spot) {
            (false, _) => 0,
            (true, Some(_)) => 1,
            (true, None) => 6,
        }
    }
}

/// How a scene is lit. Without it a [`super::Scene3`] has the even light of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Lighting {
    /// The sun, if there is one.
    pub sun: Option<Sun>,
    /// The light from above in sRGB.
    pub sky: [f32; 3],
    /// The light from below in sRGB.
    pub ground: [f32; 3],
    /// How bright the light from all sides is.
    pub around: f32,
    /// Lamps and spots.
    pub lamps: Vec<Lamp>,
    /// Makes everything brighter above 1 and darker below.
    pub exposure: f32,
    /// Whether the sky shows behind the scene instead of the background of the theme.
    pub shows_sky: bool,
    /// At this distance most of an object is lost in haze; nothing for clear air.
    pub haze: Option<f32>,
}

impl Default for Lighting {
    fn default() -> Lighting {
        Lighting {
            sun: Some(Sun::new([0.45, 0.8, 0.4])),
            sky: [0.72, 0.82, 0.95],
            ground: [0.5, 0.46, 0.42],
            around: 0.5,
            lamps: Vec::new(),
            exposure: 1.0,
            shows_sky: false,
            haze: None,
        }
    }
}

impl Lighting {
    /// Daylight with one sun from the side.
    pub fn new() -> Lighting {
        Lighting::default()
    }

    /// Without a sun and with little light from all sides, for scenes with lamps.
    pub fn night() -> Lighting {
        Lighting {
            sun: None,
            sky: [0.2, 0.26, 0.4],
            ground: [0.1, 0.1, 0.13],
            around: 0.35,
            ..Lighting::default()
        }
    }

    /// Replaces or removes the sun.
    pub fn sun(mut self, sun: Option<Sun>) -> Lighting {
        self.sun = sun;
        self
    }

    /// Adds a lamp.
    pub fn lamp(mut self, lamp: Lamp) -> Lighting {
        self.lamps.push(lamp);
        self
    }

    /// Shows the sky behind the scene.
    pub fn with_sky(mut self) -> Lighting {
        self.shows_sky = true;
        self
    }

    /// Lets objects fade with the distance.
    pub fn with_haze(mut self, distance: f32) -> Lighting {
        self.haze = Some(distance);
        self
    }

    pub(super) fn check(&self) -> Result<(), SceneError> {
        if self.lamps.len() > MAX_LAMPS {
            let (what, limit) = ("lamps", MAX_LAMPS);
            return Err(SceneError::TooMany { what, limit });
        }
        let bad = |reason| Err(SceneError::BadShape { reason });
        let direction = |way: [f32; 3]| Vec3::from(way).length_squared() > 1e-12;
        let mut lights = vec![self.around, self.exposure];
        lights.extend(self.sky.iter().chain(&self.ground));
        if let Some(sun) = self.sun {
            check(&sun.toward, "the sun")?;
            lights.extend(sun.color.iter().chain([&sun.strength]));
            if !direction(sun.toward) {
                return bad("a direction needs a length above zero");
            }
        }
        for lamp in &self.lamps {
            check(&lamp.at, "a lamp")?;
            lights.extend(lamp.color.iter().chain([&lamp.strength]));
            check(&[lamp.reach], "a lamp")?;
            if lamp.reach <= 0.0 {
                return bad("a lamp needs a reach above zero");
            }
            if let Some(spot) = lamp.spot {
                check(&spot.along, "a lamp")?;
                check(&[spot.angle, spot.soft], "a lamp")?;
                if !direction(spot.along) || !(0.01..1.55).contains(&spot.angle) {
                    return bad("a spot needs a direction and an opening below a quarter turn");
                }
            }
        }
        let reaches = [self.haze, self.sun.and_then(|sun| sun.reach)];
        for reach in reaches.into_iter().flatten() {
            check(&[reach], "the light")?;
            if reach <= 0.0 {
                return bad("haze and shadows need a distance above zero");
            }
        }
        check(&lights, "the light")?;
        if lights.iter().any(|n| *n < 0.0) {
            return bad("light needs numbers from zero on");
        }
        Ok(())
    }
}
