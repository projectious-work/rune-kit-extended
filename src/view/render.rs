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
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod input;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod labels;
#[cfg(feature = "charts-network")]
mod network;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod paint;
#[cfg(feature = "planning")]
mod plan;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod surface;
#[cfg(feature = "print")]
mod words;

#[cfg(test)]
mod tests;

#[cfg(feature = "planning")]
pub(crate) use arrows::{Arrow, arrows};
#[cfg(feature = "charts-network")]
pub(crate) use chart::measure_name;
#[cfg(feature = "charts-core")]
pub(crate) use chart::{measure, sparkline_canvas, swatch};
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
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use surface::{LabelPlace, PlotSurface};
#[cfg(feature = "print")]
pub(crate) use words::text_width;

/// The element, which draws nothing of its children outside itself, with corners of `radius`.
#[cfg(any(feature = "charts-core", feature = "planning", feature = "print"))]
pub(crate) fn clipped(element: rune::El, radius: f32) -> rune::El {
    element.clip_rounded(radius)
}
