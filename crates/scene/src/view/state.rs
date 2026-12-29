//! What a view remembers between frames. The host keeps it.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;

use super::Tool;
use crate::flat::Camera2;
use crate::solid::Camera3;
use crate::tools::{Axis, Measurement, Measuring, Section};

/// What both views remember.
#[derive(Clone, Debug)]
pub(super) struct Shared {
    pub(super) key: String,
    pub(super) selection: BTreeSet<Id>,
    /// The object from which the arrow keys go on in the list.
    pub(super) current: Option<Id>,
    pub(super) hover: Option<Id>,
    pub(super) list: bool,
    /// The size of the canvas in points, once it is known.
    pub(super) size: [f32; 2],
}

impl Shared {
    fn new(key: String) -> Shared {
        Shared {
            key,
            selection: BTreeSet::new(),
            current: None,
            hover: None,
            list: false,
            size: [0.0; 2],
        }
    }

    /// Replaces the selection; says whether it changed.
    pub(super) fn select(&mut self, ids: BTreeSet<Id>) -> bool {
        if self.selection == ids {
            return false;
        }
        if !self.current.as_ref().is_some_and(|id| ids.contains(id)) {
            self.current = ids.first().cloned();
        }
        self.selection = ids;
        true
    }

    /// The size of the canvas, or what it is likely to be before the first layout.
    pub(super) fn size(&self) -> [f32; 2] {
        if self.size.iter().all(|n| *n > 0.0) {
            self.size
        } else {
            [800.0, 500.0]
        }
    }
}

/// The methods that both states have.
macro_rules! shared {
    ($State:ident) => {
        impl $State {
            /// The key of the view, which starts the keys of its elements.
            pub fn key(&self) -> &str {
                &self.shared.key
            }

            /// The selected objects.
            pub fn selection(&self) -> &BTreeSet<Id> {
                &self.shared.selection
            }

            /// Selects objects, such as those that a linked view chose. This reports no event.
            pub fn select(&mut self, ids: impl IntoIterator<Item = Id>) {
                self.shared.select(ids.into_iter().collect());
            }

            /// The object under the pointer.
            pub fn hovered(&self) -> Option<&Id> {
                self.shared.hover.as_ref()
            }

            /// The size of the canvas in points, once it is known.
            pub fn size(&self) -> Option<[f32; 2]> {
                Some(self.shared.size).filter(|size| size.iter().all(|n| *n > 0.0))
            }

            /// Whether the list of the objects shows.
            pub fn is_list_open(&self) -> bool {
                self.shared.list
            }

            /// Shows or hides the list of the objects.
            pub fn open_list(&mut self, open: bool) {
                self.shared.list = open;
            }
        }
    };
}

/// An object that people drag.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Moving<const N: usize> {
    pub(super) id: Id,
    pub(super) from: [f32; N],
    pub(super) to: [f32; N],
}

/// What a press on the canvas of a 2D scene became.
#[derive(Clone, Debug, Default)]
pub(super) enum Hold2 {
    #[default]
    Free,
    /// Not moved yet.
    Pressed(Option<Id>),
    /// Moves the look; the last place of the pointer.
    Pan([f32; 2]),
    Move(Moving<2>),
}

/// The state of a [`crate::SceneView2`].
#[derive(Clone, Debug)]
pub struct SceneState2 {
    pub(super) shared: Shared,
    pub(super) camera: Option<Camera2>,
    pub(super) hold: Hold2,
}

shared!(SceneState2);

impl SceneState2 {
    /// A view that shows the whole scene. `key` must be unique in the window.
    pub fn new(key: impl Into<String>) -> SceneState2 {
        SceneState2 {
            shared: Shared::new(key.into()),
            camera: None,
            hold: Hold2::Free,
        }
    }

    /// The camera, or nothing while the view shows the whole scene.
    pub fn camera(&self) -> Option<Camera2> {
        self.camera
    }

    /// Sets the camera; nothing shows the whole scene, also when it grows.
    pub fn set_camera(&mut self, camera: Option<Camera2>) {
        self.camera = camera;
    }
}

/// What a press on the canvas of a 3D scene became.
#[derive(Clone, Debug, Default)]
pub(super) enum Hold3 {
    #[default]
    Free,
    /// Not moved yet.
    Pressed,
    /// Turns the camera or moves the look; the last place of the pointer.
    Look([f32; 2], Tool),
    /// Moves an object along an axis; where on the axis the pointer took hold.
    Move(Moving<3>, Axis, f32),
}

/// The state of a [`crate::SceneView3`].
#[derive(Clone, Debug)]
pub struct SceneState3 {
    pub(super) shared: Shared,
    pub(super) camera: Camera3,
    /// Whether the camera shows the whole scene as soon as its size is known.
    pub(super) fitting: bool,
    pub(super) tool: Tool,
    pub(super) section: Option<Section>,
    pub(super) measuring: Measuring,
    pub(super) hold: Hold3,
}

shared!(SceneState3);

impl SceneState3 {
    /// A view that shows the whole scene from a corner above. `key` must be unique in the window.
    pub fn new(key: impl Into<String>) -> SceneState3 {
        SceneState3 {
            shared: Shared::new(key.into()),
            camera: Camera3::default(),
            fitting: true,
            tool: Tool::Turn,
            section: None,
            measuring: Measuring::Empty,
            hold: Hold3::Free,
        }
    }

    /// The camera.
    pub fn camera(&self) -> Camera3 {
        self.camera
    }

    /// Sets the camera.
    pub fn set_camera(&mut self, camera: Camera3) {
        self.camera = camera;
        self.fitting = false;
    }

    /// Keeps the direction and goes to the distance that shows the whole scene.
    pub fn fit(&mut self) {
        self.fitting = true;
    }

    /// What a press on the canvas does.
    pub fn tool(&self) -> Tool {
        self.tool
    }

    /// Chooses what a press on the canvas does.
    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.hold = Hold3::Free;
    }

    /// The section plane.
    pub fn section(&self) -> Option<Section> {
        self.section
    }

    /// Sets or removes the section plane.
    pub fn set_section(&mut self, section: Option<Section>) {
        self.section = section.filter(|section| section.at.is_finite());
    }

    /// The value of a chart that people chose last, by its index.
    pub fn reading(&self) -> Option<usize> {
        let current = self.shared.current.as_ref();
        let chosen = current.filter(|id| self.shared.selection.contains(id))?;
        chosen.as_str().parse().ok()
    }

    /// The last measurement.
    pub fn measurement(&self) -> Option<Measurement> {
        self.measuring.done()
    }
}
