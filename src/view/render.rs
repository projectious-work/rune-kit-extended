//! Module `view.render`: the only module that uses Rune's drawing, input and text measurement
//! interfaces (`RKA-006`).
//!
//! [`PlotSurface`] draws the scene and overlay of a [`PlotState`] and passes pointer and wheel
//! input on as [`PlotInput`]s. It keeps no state of its own. The tick labels stand beside the plot
//! area, and the positions of the inputs are relative to that area.
//!
//! [`PlotState`]: crate::model::plot::PlotState
//! [`PlotInput`]: crate::model::plot::PlotInput

#[cfg(feature = "planning")]
mod arrows;
#[cfg(feature = "charts-core")]
mod chart;
#[cfg(feature = "node-editor")]
mod graph;
mod input;
mod labels;
#[cfg(feature = "charts-network")]
mod network;
mod paint;
#[cfg(feature = "planning")]
mod plan;
mod surface;

#[cfg(test)]
mod tests;

#[cfg(feature = "planning")]
pub(crate) use arrows::{Arrow, arrows};
#[cfg(feature = "charts-network")]
pub(crate) use chart::measure_name;
#[cfg(feature = "charts-core")]
pub(crate) use chart::{measure, sparkline_canvas, swatch};
#[cfg(feature = "node-editor")]
pub(crate) use graph::{Mark, Roll, hovered, marks, rolled};
#[cfg(any(
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-statistical"
))]
pub(crate) use labels::computed_text;
#[cfg(feature = "charts-statistical")]
pub(crate) use labels::tick_text;
#[cfg(feature = "charts-core")]
pub(crate) use labels::{instant_text, number_text};
#[cfg(feature = "charts-network")]
pub(crate) use network::{Patch, patches, pointed};
#[cfg(feature = "planning")]
pub(crate) use plan::{clip, pending_outline, plan_input, plan_picture, scroll_beside};
pub use surface::{LabelPlace, PlotSurface};

/// The element, which draws nothing of its children outside itself, with corners of `radius`.
#[cfg(any(feature = "charts-core", feature = "planning"))]
pub(crate) fn clipped(element: rune::El, radius: f32) -> rune::El {
    element.clip_rounded(radius)
}
