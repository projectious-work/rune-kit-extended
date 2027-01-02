//! 2D and 3D scene views for Rune, drawn inside Rune's own frame (ADR-0008).
//!
//! This package is not stable yet: until its version 1.0, any new version can change the interface.
//!
//! A host describes its objects as a [`flat::Scene2`] or a [`solid::Scene3`] and shows them with
//! [`SceneView2`] or [`SceneView3`]. People look around, choose objects, and find all of them in a
//! list, by pointer, touch and keyboard. [`chart::Chart3`] makes surfaces and clouds of points with
//! axes, and [`tools`] cuts, measures and reads glTF files that the host has opened.
//!
//! A 3D scene keeps an even look, as a drawing has it, until it gets a [`solid::Lighting`] with sun,
//! lamps and shadows. Then objects show their [`solid::Material`]. Figures bend with a
//! [`solid::Rig`], move with a [`solid::Player`], and come from files with [`tools::load_model`].
//!
//! One [`Stage`] for the window draws all scenes. The host installs it once in Rune's registry of
//! painters. Without a GPU 2D scenes still show; a 3D scene says so and lists its objects.
//!
//! ```
//! use rune_kit_extended::model::base::Id;
//! use rune_kit_extended::rune::{Cx, El};
//! use rune_kit_extended::rune_kit::Kit;
//! use rune_kit_extended_scene::solid::{Mesh, Object3, Scene3};
//! use rune_kit_extended_scene::{SceneError, SceneEvent, SceneState3, SceneView3, Stage, Tone};
//!
//! struct App { stage: Stage, hall: Scene3, view: SceneState3, chosen: Option<Id> }
//!
//! fn app() -> Result<App, SceneError> {
//!     let press = Object3::new(Id::new("press-1"), "Press 1", Mesh::cuboid([1.0, 2.0, 1.0])?)
//!         .at([0.0, 1.0, 0.0])
//!         .tone(Tone::Good)
//!         .state("running")
//!         .labelled();
//!     Ok(App {
//!         stage: Stage::new(),
//!         hall: Scene3::new(vec![press])?.grid(1.0)?,
//!         view: SceneState3::new("hall"),
//!         chosen: None,
//!     })
//! }
//!
//! fn view(app: &App, cx: &mut Cx<App>, kit: &Kit) -> El {
//!     SceneView3::new("Hall", &app.stage, |a: &App| &a.hall, |a| &a.view, |a| &mut a.view)
//!         .on_event(|a, event, _| {
//!             if let SceneEvent::Selected(ids) = event {
//!                 a.chosen = ids.first().cloned();
//!             }
//!         })
//!         .build(app, cx, kit)
//! }
//! # app().map(|app| assert_eq!(app.hall.objects().len(), 1)).unwrap();
//! ```

#![forbid(unsafe_code)]

pub mod blocks;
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
