//! A large landscape with ground, water, woods and meadows under a sky, drawn to look real.
//!
//! A [`Landscape`] grows from a [`LandPlan`]: nothing is loaded. A scene shows it with
//! [`crate::solid::Scene3::set_landscape`] and a [`Weather`], which may change with every frame.
//! What a scene has besides stands in it. The unit is the metre.

pub(crate) mod ground;
pub(crate) mod models;
pub(crate) mod noise;
pub(crate) mod paint;
pub(crate) mod scan;
pub(crate) mod sky;
pub(crate) mod woods;

use std::sync::Arc;

use glam::Vec3;

use crate::error::{SceneError, check};
use ground::{COARSE, COARSE_STEP, FINE, Map, STEP};
use models::{Model, TREES};
use paint::Pictures;
pub use scan::{LandPart, LandScan, LandScans, MAX_SCAN};
use woods::{LAND, Woods};

/// The most trees of a landscape.
pub const MAX_TREES: u32 = 12_000_000;

/// How a [`Landscape`] grows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LandPlan {
    /// Another number makes another landscape.
    pub seed: u32,
    /// About how many trees it has; at most [`MAX_TREES`]. More trees stand closer.
    pub trees: u32,
}

impl Default for LandPlan {
    fn default() -> LandPlan {
        LandPlan {
            seed: 7,
            trees: 1_000_000,
        }
    }
}

impl LandPlan {
    /// A landscape with about a million trees.
    pub fn new() -> LandPlan {
        LandPlan::default()
    }

    /// Another number makes another landscape.
    pub fn seed(mut self, seed: u32) -> LandPlan {
        self.seed = seed % 1_000_000;
        self
    }

    /// About how many trees it has.
    pub fn trees(mut self, trees: u32) -> LandPlan {
        self.trees = trees;
        self
    }
}

/// The ground, which landscapes that differ only in their trees share.
#[derive(Debug)]
pub(crate) struct Country {
    pub(crate) seed: u32,
    pub(crate) fine: Map,
    pub(crate) far: Map,
    pub(crate) trees: Vec<Model>,
    pub(crate) plants: Vec<Model>,
    pub(crate) pictures: Pictures,
}

/// A grown landscape of 4,096 by 4,096 metres around the origin, with hills far beyond it.
#[derive(Clone, Debug)]
pub struct Landscape {
    pub(crate) number: u64,
    pub(crate) country: Arc<Country>,
    pub(crate) woods: Arc<Woods>,
}

impl PartialEq for Landscape {
    fn eq(&self, other: &Landscape) -> bool {
        self.number == other.number
    }
}

fn woods(country: &Country, trees: u32) -> Result<Woods, SceneError> {
    if trees > MAX_TREES {
        let (what, limit) = ("trees", MAX_TREES as usize);
        return Err(SceneError::TooMany { what, limit });
    }
    let mut tops = [0.0; TREES];
    for (top, model) in tops.iter_mut().zip(&country.trees) {
        *top = model.high;
    }
    Ok(Woods::new(&country.fine, trees, tops, country.seed))
}

impl Landscape {
    /// The length of each side in metres.
    pub const SIDE: f32 = LAND;

    /// Grows a landscape. This takes several seconds, so show something meanwhile, and call it on
    /// another thread where the system has threads. The same plan always grows the same landscape.
    pub fn grow(plan: LandPlan) -> Result<Landscape, SceneError> {
        Landscape::grow_with(plan, LandScans::new())
    }

    /// The same with scans of real surfaces for some of its parts. All parts get as many pixels as
    /// the largest scan; with 2,048 along each side they take about 190 MB.
    pub fn grow_with(plan: LandPlan, scans: LandScans) -> Result<Landscape, SceneError> {
        let seed = plan.seed % 1_000_000;
        let country = Country {
            seed,
            fine: Map::new(FINE, STEP, seed),
            far: Map::new(COARSE, COARSE_STEP, seed),
            trees: models::trees(seed),
            plants: models::plants(seed),
            pictures: Pictures::new(seed, scans)?,
        };
        Ok(Landscape {
            number: crate::solid::next_revision(),
            woods: Arc::new(woods(&country, plan.trees)?),
            country: Arc::new(country),
        })
    }

    /// The same ground with another number of trees, which is much faster than growing afresh.
    pub fn replant(&self, trees: u32) -> Result<Landscape, SceneError> {
        Ok(Landscape {
            number: crate::solid::next_revision(),
            country: Arc::clone(&self.country),
            woods: Arc::new(woods(&self.country, trees)?),
        })
    }

    /// How high the ground is at a place; the water stands at 0.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if x.is_finite() && z.is_finite() {
            self.country.fine.height(x, z)
        } else {
            0.0
        }
    }

    /// Where the path through the woods is at `x`.
    pub fn path(&self, x: f32) -> [f32; 3] {
        let z = ground::path(x);
        [x, self.height(x, z), z]
    }

    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// How many trees there are.
    pub fn trees(&self) -> usize {
        self.woods.trees.len()
    }
}

/// How many milliseconds the graphics card worked on each step of a landscape, on average. While
/// this is measured, the steps are drawn one after the other, so a frame takes a little longer.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct LandTimes {
    /// How many frames count.
    pub frames: u32,
    /// The pictures of shadows, including those of far places.
    pub shadows: f32,
    /// Trees, near ones and the pictures of far ones.
    pub trees: f32,
    /// Smaller plants, stones and wood on the ground.
    pub plants: f32,
    /// Blades of grass.
    pub grass: f32,
    /// The ground and the water.
    pub ground: f32,
    /// Light, shade in corners and the air.
    pub light: f32,
    /// The calm picture from many.
    pub finish: f32,
}

/// How finely a landscape is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct LandDetail {
    /// Pixels that are drawn for each pixel that shows, along each side, from 0.25 to 1. The
    /// others come from the pictures before.
    pub pixels: f32,
    /// How far fine things reach: 1 draws trees with all their leaves up to about 40 metres.
    pub reach: f32,
    /// How dense grass and smaller plants stand, from 0 to 1.
    pub grass: f32,
    /// Pixels along each side of a picture of shadows.
    pub shadows: u32,
    /// Whether beams of light and soft shade in corners are drawn.
    pub air: bool,
}

impl LandDetail {
    /// For fast graphics cards.
    pub const HIGH: LandDetail = LandDetail {
        pixels: 1.0,
        reach: 1.3,
        grass: 1.0,
        shadows: 2048,
        air: true,
    };
    /// For usual graphics cards.
    pub const MEDIUM: LandDetail = LandDetail {
        pixels: 0.7,
        reach: 1.0,
        grass: 0.75,
        shadows: 2048,
        air: true,
    };
    /// For slow graphics cards.
    pub const LOW: LandDetail = LandDetail {
        pixels: 0.5,
        reach: 0.6,
        grass: 0.4,
        shadows: 1024,
        air: false,
    };

    /// How many pixels are drawn for each that shows, along each side.
    pub fn with_pixels(mut self, pixels: f32) -> LandDetail {
        self.pixels = pixels;
        self
    }
}

/// The light, the wind and the air of a landscape. It replaces the sun and the sky of
/// [`crate::solid::Lighting`] for the landscape; what stands in it keeps its own light.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Weather {
    /// Where the sun stands, as a direction; the length does not count.
    pub sun: [f32; 3],
    /// Seconds for wind, water and clouds.
    pub seconds: f32,
    /// How strong the wind is; 1 moves leaves and bends grass.
    pub wind: f32,
    /// How much haze is in the air; 1 is a clear day.
    pub haze: f32,
    /// How much of the sky clouds cover, from 0 to 1.
    pub clouds: f32,
    /// Makes everything brighter above 1 and darker below.
    pub exposure: f32,
    /// How finely it is drawn.
    pub detail: LandDetail,
}

impl Default for Weather {
    fn default() -> Weather {
        Weather {
            sun: [0.5, 0.55, 0.35],
            seconds: 0.0,
            wind: 0.6,
            haze: 1.0,
            clouds: 0.35,
            exposure: 1.0,
            detail: LandDetail::MEDIUM,
        }
    }
}

impl Weather {
    /// A clear day with a light wind.
    pub fn new() -> Weather {
        Weather::default()
    }

    /// The direction to the sun with the length 1.
    pub(crate) fn toward(&self) -> Vec3 {
        Vec3::from(self.sun).normalize_or(Vec3::Y)
    }

    pub(crate) fn check(&self) -> Result<(), SceneError> {
        let detail = &self.detail;
        check(&self.sun, "the weather")?;
        let parts = [
            self.seconds,
            self.wind,
            self.haze,
            self.clouds,
            self.exposure,
            detail.pixels,
            detail.reach,
            detail.grass,
        ];
        check(&parts, "the weather")?;
        let bad = |reason| Err(SceneError::BadShape { reason });
        if Vec3::from(self.sun).length_squared() < 1e-12 {
            return bad("a direction needs a length above zero");
        }
        if parts.iter().any(|n| *n < 0.0) {
            return bad("weather needs numbers from zero on");
        }
        if !(0.25..=1.0).contains(&detail.pixels)
            || !(0.0..=1.0).contains(&detail.grass)
            || !(0.1..=4.0).contains(&detail.reach)
            || !(256..=4096).contains(&detail.shadows)
        {
            return bad("the detail of a landscape is out of range");
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
