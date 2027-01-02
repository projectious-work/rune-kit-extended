//! Small pictures that always face the camera, such as smoke, sparks and snow.

use std::sync::Arc;

use crate::error::{SceneError, check};
use crate::flat::Picture;

/// The most sprites of one scene.
pub const MAX_SPRITES: usize = 200_000;

/// One small picture in a 3D scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite3 {
    /// Its middle.
    pub at: [f32; 3],
    /// How high and wide it is, in units of the scene.
    pub size: f32,
    /// Its turn in the plane of the view, in radians.
    pub turn: f32,
    /// Its color in sRGB with its opacity. The picture is multiplied by it.
    pub color: [f32; 4],
}

/// Sprites that share a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprites {
    pub(crate) all: Vec<Sprite3>,
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) glow: bool,
}

impl Sprites {
    /// Sprites with a picture, or soft round dots without one. Those that glow, such as fire, add
    /// their light to what is behind them; the others cover it.
    pub fn new(
        all: Vec<Sprite3>,
        picture: Option<Arc<Picture>>,
        glow: bool,
    ) -> Result<Sprites, SceneError> {
        if all.len() > MAX_SPRITES {
            let (what, limit) = ("sprites", MAX_SPRITES);
            return Err(SceneError::TooMany { what, limit });
        }
        for sprite in &all {
            check(&sprite.at, "a sprite")?;
            check(&[sprite.size, sprite.turn], "a sprite")?;
            check(&sprite.color, "a sprite")?;
        }
        Ok(Sprites { all, picture, glow })
    }

    /// The sprites in the order in which they were given.
    pub fn all(&self) -> &[Sprite3] {
        &self.all
    }
}
