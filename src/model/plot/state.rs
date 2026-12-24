//! The plot a host keeps (`RKA-014`), and which steps each change runs (`steps`).

use super::hit::{self, Hit};
use super::input::Gesture;
use super::layer::Layer;
use super::marks::{BodyWidth, body_width, push_marks};
use super::overlay;
use super::primitive::Primitive;
use super::project::Projection;
use super::scene::{self, Axes, EngineStats, Scene};
use super::select::{Selection, select};
use super::types::{Axis, IntervalItem, Span, Viewport};
use crate::model::base::ModelError;

/// A layer with what the data and transform steps found out about it.
#[derive(Clone, Debug)]
struct Slot {
    layer: Layer,
    body: BodyWidth,
    selection: Selection,
}

/// The item a gesture shows at another place, and that place.
fn preview(gesture: Option<&Gesture>) -> Option<(&IntervalItem, Span)> {
    match gesture {
        Some(Gesture::Interval(drag)) => Some((&drag.item, drag.shifted())),
        _ => None,
    }
}

/// The committed and transient state of one plot, with its computed scene and overlay. The plot
/// has a size of 0 x 0, and draws nothing, until the first [`PlotInput::Resize`].
///
/// [`PlotInput::Resize`]: super::PlotInput::Resize
#[derive(Clone, Debug)]
pub struct PlotState {
    x: Axis,
    y: Axis,
    viewport: Viewport,
    /// Width, height and device scale.
    size: [f32; 3],
    layers: Vec<Slot>,
    axes: Axes,
    scene: Scene,
    pointer: Option<[f32; 2]>,
    hover: Option<Hit>,
    gesture: Option<Gesture>,
    overlay: Vec<Primitive>,
    stats: EngineStats,
}

impl PlotState {
    /// A plot without layers. Every viewport is accepted here.
    pub fn new(x: Axis, y: Axis, viewport: Viewport) -> PlotState {
        PlotState {
            x,
            y,
            viewport,
            size: [0.0, 0.0, 1.0],
            layers: Vec::new(),
            axes: Axes::default(),
            scene: Scene::default(),
            pointer: None,
            hover: None,
            gesture: None,
            overlay: Vec::new(),
            stats: EngineStats::default(),
        }
    }

    /// Adds a layer above the others.
    ///
    /// # Errors
    ///
    /// [`ModelError::DuplicateId`] if the plot has a layer with this identity.
    pub fn add_layer(&mut self, layer: Layer) -> Result<(), ModelError> {
        if self.position(&layer).is_some() {
            return Err(ModelError::DuplicateId { id: layer.id });
        }
        let slot = self.index(layer);
        self.layers.push(slot);
        self.rebuild();
        Ok(())
    }

    /// Replaces the layer with the same identity, in its place. A drag of one of its items ends.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] if the plot has no layer with this identity.
    pub fn replace_layer(&mut self, layer: Layer) -> Result<(), ModelError> {
        let Some(at) = self.position(&layer) else {
            return Err(ModelError::UnknownId { id: layer.id });
        };
        if matches!(&self.gesture, Some(Gesture::Interval(drag)) if drag.layer == layer.id) {
            self.gesture = None;
        }
        self.layers[at] = self.index(layer);
        self.rebuild();
        Ok(())
    }

    /// The windows of both axes.
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// Shows other windows. Returns `false`, and changes nothing, for a window narrower than the
    /// axis allows (`RTR-013`).
    pub fn set_viewport(&mut self, viewport: Viewport) -> bool {
        let wide_enough =
            viewport.x.width() >= self.x.min_width() && viewport.y.width() >= self.y.min_width();
        if wide_enough && viewport != self.viewport {
            self.viewport = viewport;
            self.relayout();
        }
        wide_enough
    }

    /// The hit of the last hover input.
    pub fn hover(&self) -> Option<&Hit> {
        self.hover.as_ref()
    }

    /// The item at a point.
    pub fn hit(&self, at: [f32; 2]) -> Option<Hit> {
        let layers = self.layers.iter().map(|s| (&s.layer, s.body));
        hit::find(layers, at, &self.projection())
    }

    /// Everything to draw except the overlay.
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Crosshair, hover marker and drag preview, to draw above the scene.
    pub fn overlay(&self) -> &[Primitive] {
        &self.overlay
    }

    /// The kinds of the x and the y axis, for a view that writes the tick labels.
    pub(crate) fn axes(&self) -> (Axis, Axis) {
        (self.x, self.y)
    }

    /// How often each step has run.
    pub fn stats(&self) -> EngineStats {
        self.stats
    }

    pub(super) fn y_axis(&self) -> Axis {
        self.y
    }

    pub(super) fn projection(&self) -> Projection {
        Projection::new(self.x, self.y, self.viewport, self.size)
    }

    pub(super) fn resize(&mut self, size: [f32; 3]) {
        if size != self.size {
            self.size = size;
            self.relayout();
        }
    }

    pub(super) fn set_hover(&mut self, at: Option<[f32; 2]>) {
        let hit = at.and_then(|at| self.hit(at));
        if at != self.pointer || hit != self.hover {
            self.pointer = at;
            self.hover = hit;
            self.run_overlay();
        }
    }

    pub(super) fn gesture_mut(&mut self) -> Option<&mut Gesture> {
        self.gesture.as_mut()
    }

    /// Puts `next` in place of the running gesture and returns that one. The overlay is built
    /// again only if the preview differs, so that one input never builds it twice.
    pub(super) fn set_gesture(&mut self, next: Option<Gesture>) -> Option<Gesture> {
        let changed = preview(next.as_ref()) != preview(self.gesture.as_ref());
        let before = std::mem::replace(&mut self.gesture, next);
        if changed {
            self.run_overlay();
        }
        before
    }

    fn position(&self, layer: &Layer) -> Option<usize> {
        self.layers.iter().position(|s| s.layer.id == layer.id)
    }

    /// The data and transform steps of one layer.
    fn index(&mut self, layer: Layer) -> Slot {
        self.stats.data += 1;
        let body = body_width(&layer.data);
        self.stats.transform += 1;
        let selection = select(&layer.data, body, &self.projection());
        Slot {
            layer,
            body,
            selection,
        }
    }

    /// The steps of a new size or viewport: scale, then transform for every layer.
    fn relayout(&mut self) {
        let p = self.projection();
        self.stats.scale += 1;
        self.axes = Axes::of(&p);
        for slot in &mut self.layers {
            self.stats.transform += 1;
            slot.selection = select(&slot.layer.data, slot.body, &p);
        }
        self.rebuild();
    }

    /// The scene and overlay steps.
    fn rebuild(&mut self) {
        let p = self.projection();
        self.stats.scene += 1;
        let layers = &self.layers;
        self.scene = scene::build(&p, &self.axes, |out| {
            let mut series = 0;
            for slot in layers {
                let data = &slot.layer.data;
                push_marks(data, &slot.selection, slot.body, series, &p, out);
                series += usize::from(data.is_series());
            }
        });
        self.run_overlay();
    }

    pub(super) fn run_overlay(&mut self) {
        self.stats.overlay += 1;
        self.overlay = overlay::build(
            &self.projection(),
            self.pointer,
            self.hover.as_ref(),
            preview(self.gesture.as_ref()),
        );
    }
}
