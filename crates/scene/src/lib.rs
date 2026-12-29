//! 2D and 3D scene views for Rune, drawn inside Rune's own frame.

#![forbid(unsafe_code)]

pub mod chart;
mod draw;
mod error;
pub mod flat;
pub mod solid;
mod stage;
mod tone;
pub mod tools;
mod view;

pub use error::SceneError;
pub use stage::{SCENE_MARK, Stage};
pub use tone::{SceneTokens, Tone};
pub use view::{SceneEvent, SceneMessages, SceneState2, SceneState3, SceneView2, SceneView3, Tool};

/// The largest number of a place, a size or a distance. Beyond it a scene loses its precision.
pub const MAX_NUMBER: f32 = 1e6;
