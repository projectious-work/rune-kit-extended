//! Module `model.plot`: the engine behind charts and planning views.
//!
//! A host keeps a [`PlotState`], adds [`Layer`]s to it, passes it [`PlotInput`]s and draws its
//! [`Scene`] and overlay. Domain values are 64-bit and become 32-bit only as positions relative
//! to the plot's origin (`RKA-029`); colors appear only as [`PaintRole`]s (`RKA-030`).
//!
//! `Transform` and `HitRegion` of the architecture are internal in this version.

mod current;
mod cut;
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
mod state;
mod types;

#[cfg(test)]
mod tests;

pub use current::Step;
pub use hit::{Hit, HitValue};
pub use input::{DragMode, IntervalProposal, PlotEvent, PlotInput};
pub use layer::Layer;
#[cfg(feature = "charts-core")]
pub(crate) use marks::series_look;
pub use primitive::{MarkerShape, PaintRole, Primitive, StrokePattern};
pub use reduce::reduce_line;
#[cfg(feature = "charts-core")]
pub(crate) use samples::Put;
pub use samples::Samples;
pub use scale::{Scale, Ticks};
pub use scene::{EngineStats, Scene};
pub use state::PlotState;
pub use types::{Along, Axis, Candle, IntervalItem, Sample, Span, Viewport, Window};
