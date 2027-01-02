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
#[cfg(feature = "canvas")]
mod canvas;
#[cfg(feature = "canvas")]
mod canvas_stage;
#[cfg(feature = "charts-core")]
mod chart;
#[cfg(feature = "chemistry")]
mod chemistry;
#[cfg(feature = "chess")]
mod chess;
#[cfg(feature = "chords")]
mod chords;
#[cfg(any(feature = "canvas", feature = "drawings"))]
mod dashes;
#[cfg(feature = "scheduling")]
mod drag_scroll;
#[cfg(feature = "drawings")]
mod drawing;
#[cfg(feature = "node-editor")]
mod graph;
#[cfg(feature = "special-inputs")]
mod ink;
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
#[cfg(feature = "maps")]
mod map;
#[cfg(feature = "math")]
mod math;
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
#[cfg(any(feature = "biology", feature = "charts-special"))]
mod special;
#[cfg(feature = "export")]
mod still;
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
mod surface;
#[cfg(any(feature = "node-editor", feature = "planning"))]
mod tip;
#[cfg(feature = "latex-engine")]
mod typeset;
#[cfg(feature = "charts-core")]
mod whole;
#[cfg(any(feature = "charts-core", feature = "planning", feature = "print"))]
mod words;
#[cfg(feature = "diagrams")]
mod zoom;

#[cfg(test)]
#[cfg(feature = "charts-core")]
mod tests;

#[cfg(feature = "planning")]
pub(crate) use arrows::{Arrow, arrows};
#[cfg(feature = "canvas")]
pub(crate) use canvas::{
    CanvasRoll, Inks, Over, Placing, canvas_rolled, dotted, over, stroked, writable, written_size,
};
#[cfg(feature = "canvas")]
pub(crate) use canvas_stage::{Small, miniature, pointed_at, trail};
#[cfg(feature = "charts-statistical")]
pub(crate) use chart::measure_in;
#[cfg(any(feature = "charts-network", feature = "maps"))]
pub(crate) use chart::measure_name;
#[cfg(feature = "charts-core")]
pub(crate) use chart::{measure, shortened, sparkline_canvas, swatch};
#[cfg(feature = "chemistry")]
pub(crate) use chemistry::{letters, sketched};
#[cfg(feature = "chess")]
pub(crate) use chess::{ChessInk, ChessTouch, chess_drawing, chess_input};
#[cfg(feature = "chords")]
pub(crate) use chords::{letters_of, sheet};
#[cfg(feature = "scheduling")]
pub(crate) use drag_scroll::scroll_at_edges;
#[cfg(feature = "drawings")]
pub(crate) use drawing::{Drawn, Pen, drawing, text_size};
#[cfg(feature = "node-editor")]
pub(crate) use graph::{Mark, hovered, marks};
#[cfg(feature = "special-inputs")]
pub(crate) use ink::{digit_width, modules, pen_lines};
#[cfg(feature = "planning")]
pub(crate) use input::PinchSteps;
#[cfg(any(feature = "charts-core", feature = "planning"))]
pub(crate) use input::Pull;
#[cfg(feature = "charts-core")]
pub(crate) use input::gripped;
#[cfg(any(feature = "charts-network", feature = "charts-special"))]
pub(crate) use input::pointed;
#[cfg(feature = "planning")]
pub(crate) use input::pulled;
#[cfg(feature = "charts-special")]
pub(crate) use input::{plane, pointed_by};
#[cfg(feature = "charts-core")]
pub(crate) use labels::Numbers;
#[cfg(feature = "maps")]
pub(crate) use map::{MapArea, MapMark, map_drawing, map_input};
#[cfg(feature = "math")]
pub(crate) use math::{Lately, formula_drawing, letter_size, text_with_boxes};
#[cfg(feature = "charts-network")]
pub(crate) use network::{Patch, patches};
#[cfg(feature = "planning")]
pub(crate) use plan::{clip, pending_outline, plan_input, plan_picture, scroll_beside};
#[cfg(feature = "charts-special")]
pub(crate) use special::kept_figures;
#[cfg(any(feature = "biology", feature = "charts-special"))]
pub(crate) use special::{Figure, figures, width_of};
#[cfg(feature = "export")]
pub(crate) use still::{Copied, Places, Still, copied, into_toolbar, plain};
#[cfg(any(
    feature = "charts-core",
    feature = "node-editor",
    feature = "planning",
    feature = "special-inputs",
    feature = "viewers"
))]
pub use surface::{LabelPlace, PlotSurface};
#[cfg(feature = "charts-core")]
pub(crate) use surface::{right_room, top_room};
#[cfg(feature = "node-editor")]
pub(crate) use tip::before_tip;
#[cfg(feature = "latex-engine")]
pub(crate) use typeset::{sheet_drawing, sheet_words};
#[cfg(feature = "charts-statistical")]
pub(crate) use whole::fills;
#[cfg(feature = "charts-core")]
pub(crate) use whole::{fits, listening};
#[cfg(any(feature = "charts-core", feature = "planning", feature = "print"))]
pub(crate) use words::text_width;
#[cfg(feature = "diagrams")]
pub(crate) use zoom::{Roll, rolled, zoomed};

/// The element, which draws nothing of its children outside itself, with corners of `radius`.
#[cfg(any(
    feature = "canvas",
    feature = "charts-core",
    feature = "planning",
    feature = "print"
))]
pub(crate) fn clipped(element: rune::El, radius: f32) -> rune::El {
    element.clip_rounded(radius)
}
