//! Module `model.plot`: the engine behind charts and planning views.
//!
//! A host keeps a [`PlotState`], adds [`Layer`]s to it, passes it [`PlotInput`]s and draws its
//! [`Scene`] and overlay. Domain values are 64-bit and become 32-bit only as positions relative
//! to the plot's origin (`RKA-029`); colors appear only as [`PaintRole`]s (`RKA-030`).
//!
//! `Transform` and `HitRegion` of the architecture are internal in this version.

mod current;
mod cut;
#[cfg_attr(
    not(any(
        feature = "charts-base",
        feature = "node-editor-base",
        feature = "planning-base",
        feature = "special-inputs-base",
        feature = "viewers-base"
    )),
    allow(dead_code)
)]
mod dash;
mod hit;
mod input;
mod layer;
mod marks;
mod overlay;
mod primitive;
mod project;
mod reach;
mod reduce;
mod samples;
mod scale;
mod scene;
mod select;
#[cfg_attr(not(feature = "charts-base"), allow(dead_code))]
mod spread;
mod state;
mod types;

#[cfg(test)]
mod tests;

pub use current::Step;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub(crate) use dash::{Anchors, broken, dot};
pub use hit::{Hit, HitValue};
pub use input::{DragMode, IntervalProposal, PlotEvent, PlotInput};
pub use layer::Layer;
#[cfg(feature = "charts-base")]
pub(crate) use marks::series_look;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub(crate) use primitive::AXIS;
#[cfg(feature = "charts-base")]
pub(crate) use primitive::LINE;
#[cfg(all(test, feature = "charts-base"))]
pub(crate) use primitive::MARKER;
pub use primitive::{MarkerShape, PaintRole, Primitive, StrokePattern};
pub use reduce::reduce_line;
#[cfg(feature = "charts-base")]
pub(crate) use samples::Put;
pub use samples::Samples;
#[cfg(feature = "charts-special-base")]
pub(crate) use scale::SHORT_LABEL;
pub use scale::{Scale, Ticks};
#[cfg(feature = "charts-base")]
pub(crate) use scene::Upright;
pub use scene::{EngineStats, Scene};
#[cfg(feature = "charts-base")]
pub(crate) use spread::{Bubbles, Range, Ribbon, Spans};
pub use state::PlotState;
pub use types::{Along, Axis, Candle, IntervalItem, Sample, Span, Viewport, Window};
