//! Module `view.render`: the only module that uses Rune's drawing, input and text measurement
//! interfaces (`RKA-006`).
//!
//! [`PlotSurface`] draws the scene and overlay of a [`PlotState`] and passes pointer and wheel
//! input on as [`PlotInput`]s. It keeps no state of its own.
//!
//! [`PlotState`]: crate::model::plot::PlotState
//! [`PlotInput`]: crate::model::plot::PlotInput

mod input;
mod labels;
mod paint;
mod surface;

#[cfg(test)]
mod tests;

pub use surface::PlotSurface;
