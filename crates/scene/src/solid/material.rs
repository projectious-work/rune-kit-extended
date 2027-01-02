//! What the surface of a mesh is like: pictures, roughness, metal and glow.

use std::sync::Arc;

use super::next_revision;
use crate::error::{SceneError, check};
use crate::flat::Picture;

/// A surface. Share it with an `Arc` between objects that look alike: they are drawn together.
///
/// Without [`super::Lighting`] only its color, its picture and its cut-out count.
///
/// ```
/// use std::sync::Arc;
/// use rune_kit_extended_scene::flat::Picture;
/// use rune_kit_extended_scene::solid::Material;
///
/// let squares = Picture::new(2, 1, vec![40, 40, 40, 255, 220, 220, 220, 255])?;
/// let floor = Arc::new(Material::new().picture(Arc::new(squares)).tiles([8.0, 8.0]).rough(0.3));
/// # let _ = floor;
/// # Ok::<(), rune_kit_extended_scene::SceneError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    pub(crate) color: [f32; 4],
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) directions: Option<Arc<Picture>>,
    pub(crate) relief: f32,
    pub(crate) rough: f32,
    pub(crate) metal: f32,
    pub(crate) surface: Option<Arc<Picture>>,
    pub(crate) glow: [f32; 3],
    pub(crate) glow_picture: Option<Arc<Picture>>,
    pub(crate) cut: f32,
    pub(crate) tiles: [f32; 2],
    number: u64,
}

impl Default for Material {
    fn default() -> Material {
        Material {
            color: [1.0; 4],
            picture: None,
            directions: None,
            relief: 1.0,
            rough: 0.6,
            metal: 0.0,
            surface: None,
            glow: [0.0; 3],
            glow_picture: None,
            cut: 0.0,
            tiles: [1.0; 2],
            number: next_revision(),
        }
    }
}

impl Material {
    /// A white, somewhat rough surface.
    pub fn new() -> Material {
        Material::default()
    }

    fn with(mut self, change: impl FnOnce(&mut Material)) -> Material {
        change(&mut self);
        self.number = next_revision();
        self
    }

    /// A color in sRGB with its opacity. The color of the object is multiplied by it. The opacity
    /// counts for the cut-out and for objects that are see-through themselves
    /// ([`super::Object3::opacity`]).
    pub fn color(self, color: [f32; 4]) -> Material {
        self.with(|own| own.color = color)
    }

    /// The picture of its color.
    pub fn picture(self, picture: Arc<Picture>) -> Material {
        self.with(|own| own.picture = Some(picture))
    }

    /// A picture of directions ("normal map") as in glTF: x to the right, y up, z outward.
    pub fn directions(self, picture: Arc<Picture>) -> Material {
        self.with(|own| own.directions = Some(picture))
    }

    /// How strong the picture of directions is; 1 is as it was made.
    pub fn relief(self, relief: f32) -> Material {
        self.with(|own| own.relief = relief)
    }

    /// From 0 (a mirror) to 1 (chalk).
    pub fn rough(self, rough: f32) -> Material {
        self.with(|own| own.rough = rough)
    }

    /// From 0 (no metal) to 1 (metal).
    pub fn metal(self, metal: f32) -> Material {
        self.with(|own| own.metal = metal)
    }

    /// A picture as in glTF: red is how much light from all sides arrives, green is multiplied by
    /// the roughness and blue by the metal.
    pub fn surface(self, picture: Arc<Picture>) -> Material {
        self.with(|own| own.surface = Some(picture))
    }

    /// Light of its own, in sRGB and above 1 for more; it lights nothing else.
    pub fn glow(self, glow: [f32; 3]) -> Material {
        self.with(|own| own.glow = glow)
    }

    /// A picture that is multiplied by the glow.
    pub fn glow_picture(self, picture: Arc<Picture>) -> Material {
        self.with(|own| own.glow_picture = Some(picture))
    }

    /// Leaves out every place whose opacity is below this, such as the gaps between leaves.
    pub fn cut_out(self, below: f32) -> Material {
        self.with(|own| own.cut = below)
    }

    /// How often its pictures repeat to the right and down.
    pub fn tiles(self, tiles: [f32; 2]) -> Material {
        self.with(|own| own.tiles = tiles)
    }

    /// A number that no other look has.
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    pub(super) fn check(&self) -> Result<(), SceneError> {
        let numbers = [self.relief, self.rough, self.metal, self.cut];
        check(&numbers, "a material")?;
        check(&self.color, "a material")?;
        check(&self.tiles, "a material")?;
        check(&self.glow, "a material")?;
        if self.glow.iter().chain(&self.color).any(|n| *n < 0.0) {
            let reason = "a color needs numbers from zero on";
            return Err(SceneError::BadShape { reason });
        }
        Ok(())
    }
}
