//! The plot a host keeps (`RKA-014`), and which steps each change runs (`steps`).

use super::hit::{self, Hit};
use super::input::{DragMode, Gesture, Preview};
use super::layer::Layer;
use super::marks::{BodyWidth, body_width, push_marks, push_styled};
use super::overlay;
use super::primitive::{END, MARKER, Primitive};
use super::project::Projection;
use super::reach::{Kinds, Reach};
#[cfg(feature = "charts-base")]
use super::samples::Samples;
use super::scene::{self, Axes, EngineStats, Scene};
use super::select::{Selection, select};
use super::spread;
use super::types::{Axis, Viewport, Window};
use crate::model::base::{Id, ModelError};

/// A layer with what the data and transform steps found out about it.
#[derive(Clone, Debug)]
pub(super) struct Slot {
    pub(super) layer: Layer,
    pub(super) body: BodyWidth,
    pub(super) reach: Reach,
    selection: Selection,
}

/// The committed and transient state of one plot, with its computed scene and overlay. The plot
/// has a size of 0 x 0, and draws nothing, until the first [`PlotInput::Resize`].
///
/// [`PlotInput::Resize`]: super::PlotInput::Resize
#[derive(Clone, Debug)]
pub struct PlotState {
    pub(super) x: Axis,
    pub(super) y: Axis,
    pub(super) viewport: Viewport,
    /// Width, height and device scale.
    size: [f32; 3],
    pub(super) layers: Vec<Slot>,
    axes: Axes,
    upright: scene::Upright,
    scene: Scene,
    pointer: Option<[f32; 2]>,
    hover: Option<Hit>,
    pub(super) current: Option<Hit>,
    pub(super) gesture: Option<Gesture>,
    pub(super) drag_mode: DragMode,
    pub(super) selection: Option<Window>,
    /// Whether the x window moves with the end of the data.
    pub(super) follow: bool,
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
            upright: scene::Upright::default(),
            scene: Scene::default(),
            pointer: None,
            hover: None,
            current: None,
            gesture: None,
            drag_mode: DragMode::default(),
            selection: None,
            follow: false,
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
        let end = self.data_end();
        let slot = self.index(layer);
        self.layers.push(slot);
        self.data_changed(end);
        Ok(())
    }

    /// Replaces the layer with the same identity, in its place. A drag of one of its items ends.
    /// The viewport stays, unless the plot follows the latest data.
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
        let end = self.data_end();
        self.keep_current(&layer);
        self.layers[at] = self.index(layer);
        self.data_changed(end);
        Ok(())
    }

    /// Lets go of the samples of every layer named, so that their owner can append to them
    /// without a copy. [`PlotState::refill`] must follow.
    #[cfg(feature = "charts-base")]
    pub(crate) fn let_go(&mut self, layers: &[Id]) {
        for slot in &mut self.layers {
            if layers.contains(&slot.layer.id) {
                slot.layer.with_samples(Samples::from(Vec::new()), None);
            }
        }
    }

    /// Gives layers their samples again, with a bar width for bars, and shows `viewport` if it
    /// is given and allowed. One pass of every step, however many samples are new. Following
    /// does not move the window here: the owner has decided it.
    #[cfg(feature = "charts-base")]
    pub(crate) fn refill(
        &mut self,
        fills: Vec<(Id, Samples, Option<f64>)>,
        viewport: Option<Viewport>,
    ) {
        let kinds = Kinds {
            x: self.x,
            y: self.y,
        };
        for (id, samples, width) in fills {
            if let Some(slot) = self.layers.iter_mut().find(|s| s.layer.id == id) {
                self.stats.data += 1;
                slot.layer.with_samples(samples, width);
                slot.reach = Reach::of(&slot.layer.data, slot.body, kinds);
            }
        }
        if let Some(viewport) = viewport
            && self.holds(viewport)
        {
            self.viewport = viewport;
        }
        // The item under a resting pointer may be another one now.
        self.hover = None;
        self.relayout();
    }

    /// Checks that the plot can be drawn.
    ///
    /// # Errors
    ///
    /// [`ModelError::InvalidDomain`] if the window of a logarithmic axis does not start above
    /// zero. Such a plot draws nothing.
    pub fn check(&self) -> Result<(), ModelError> {
        self.holds(self.viewport)
            .then_some(())
            .ok_or(ModelError::InvalidDomain)
    }

    /// The windows of both axes.
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// Shows other windows. Returns `false`, and changes nothing, for a window narrower than the
    /// axis allows (`RTR-013`), and on a logarithmic axis for one that does not start above zero.
    pub fn set_viewport(&mut self, viewport: Viewport) -> bool {
        let allowed = self.x.accepts(viewport.x) && self.y.accepts(viewport.y);
        if allowed && viewport != self.viewport {
            self.viewport = viewport;
            self.relayout();
        }
        allowed
    }

    /// Shows a window taken from the data. Unlike a zoom of the user it may be narrower than
    /// one can zoom to, so that values close together are still shown.
    #[cfg(feature = "charts-base")]
    pub(crate) fn fit_viewport(&mut self, viewport: Viewport) {
        if self.holds(viewport) && viewport != self.viewport {
            self.viewport = viewport;
            self.relayout();
        }
    }

    /// Whether both axes have a place for the window.
    pub(super) fn holds(&self, viewport: Viewport) -> bool {
        self.x.shows(viewport.x.start()) && self.y.shows(viewport.y.start())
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

    /// Selection, crosshair, the markers of the current and the hovered item and the drag
    /// preview, to draw above the scene.
    pub fn overlay(&self) -> &[Primitive] {
        &self.overlay
    }

    /// The kinds of the x and the y axis, for a view that writes the tick labels.
    #[cfg(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    ))]
    pub(crate) fn axes(&self) -> (Axis, Axis) {
        (self.x, self.y)
    }

    /// Where the upright axis lines stand.
    #[cfg(feature = "charts-base")]
    pub(crate) fn set_upright(&mut self, upright: scene::Upright) {
        self.upright = upright;
        self.rebuild();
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
        let changed = Preview::of(next.as_ref()) != Preview::of(self.gesture.as_ref());
        let before = std::mem::replace(&mut self.gesture, next);
        if changed {
            self.run_overlay();
        }
        before
    }

    fn position(&self, layer: &Layer) -> Option<usize> {
        self.layers.iter().position(|s| s.layer.id == layer.id)
    }

    pub(super) fn slot(&self, layer: &Id) -> Option<&Slot> {
        self.layers.iter().find(|s| &s.layer.id == layer)
    }

    /// The data and transform steps of one layer.
    fn index(&mut self, layer: Layer) -> Slot {
        self.stats.data += 1;
        let body = layer.period.or_else(|| body_width(&layer.data));
        let kinds = Kinds {
            x: self.x,
            y: self.y,
        };
        let reach = Reach::of(&layer.data, body, kinds);
        self.stats.transform += 1;
        let selection = select(&layer, body, &self.projection());
        Slot {
            layer,
            body,
            reach,
            selection,
        }
    }

    /// The steps after new data: a new layout if the plot follows the end of the data, which was
    /// at `end`, and it moved.
    fn data_changed(&mut self, end: Option<f64>) {
        if self.follow_end(end) {
            self.relayout();
        } else {
            self.rebuild();
        }
    }

    /// The steps of a new size or viewport: scale, then transform for every layer.
    pub(super) fn relayout(&mut self) {
        let p = self.projection();
        self.stats.scale += 1;
        self.axes = Axes::of(&p);
        for slot in &mut self.layers {
            self.stats.transform += 1;
            slot.selection = select(&slot.layer, slot.body, &p);
        }
        self.rebuild();
    }

    /// The scene and overlay steps.
    fn rebuild(&mut self) {
        let p = self.projection();
        self.stats.scene += 1;
        let layers = &self.layers;
        self.scene = scene::build(&p, &self.axes, self.upright, |out| {
            let mut series = 0;
            for slot in layers {
                let data = &slot.layer.data;
                let first = out.len();
                spread::push_under(&slot.layer, &slot.selection, &p, out);
                if let Some((candles, look)) = slot.layer.styled_candles() {
                    push_styled(candles, look, &slot.selection, slot.body, &p, out);
                } else {
                    push_marks(data, &slot.selection, slot.body, series, &p, out);
                }
                spread::push_over(&slot.layer, &slot.selection, series, &p, out);
                spread::recolor(&slot.layer, series, &mut out[first..]);
                spread::enlarge(&slot.layer, &mut out[first..]);
                series += usize::from(data.is_series());
            }
        });
        self.run_overlay();
    }

    pub(super) fn run_overlay(&mut self) {
        self.stats.overlay += 1;
        let preview = Preview::of(self.gesture.as_ref());
        let marks = overlay::Marks {
            pointer: self.pointer,
            hover: self.hover.as_ref(),
            current: self.current.as_ref(),
            selection: self.selection,
            preview,
            size: if self.layers.iter().any(|s| s.layer.extras.ends) {
                END + 1.0
            } else {
                MARKER + 1.0
            },
        };
        self.overlay = overlay::build(&self.projection(), &marks);
    }
}
