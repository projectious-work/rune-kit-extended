//! Module `view.render`: the only module that uses Rune's drawing, input and text measurement
//! interfaces (`RKA-006`).
//!
//! [`PlotSurface`] draws the scene and overlay of a [`PlotState`] and passes pointer and wheel
//! input on as [`PlotInput`]s. It keeps no state of its own. The tick labels stand beside the plot
//! area, and the positions of the inputs are relative to that area.
//!
//! [`PlotState`]: crate::model::plot::PlotState
//! [`PlotInput`]: crate::model::plot::PlotInput

#[cfg(feature = "planning-base")]
mod arrows;
#[cfg(feature = "free-canvas")]
mod canvas;
#[cfg(feature = "free-canvas")]
mod canvas_stage;
#[cfg(feature = "charts-base")]
mod chart;
#[cfg(feature = "chemical-formulas")]
mod chemistry;
#[cfg(feature = "chess-board")]
mod chess;
#[cfg(feature = "chord-sheets")]
mod chords;
#[cfg(any(feature = "free-canvas", feature = "drawings-base"))]
mod dashes;
#[cfg(feature = "scheduling-base")]
mod drag_scroll;
#[cfg(feature = "drawings-base")]
mod drawing;
#[cfg(feature = "node-editor-base")]
mod graph;
#[cfg(feature = "special-inputs-base")]
mod ink;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod input;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod labels;
#[cfg(feature = "map-view")]
mod map;
#[cfg(feature = "formulas")]
mod math;
#[cfg(feature = "charts-network-base")]
mod network;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod paint;
#[cfg(feature = "planning-base")]
mod plan;
#[cfg(any(feature = "biology-base", feature = "charts-special-base"))]
mod special;
#[cfg(feature = "file-export")]
mod still;
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
mod surface;
#[cfg(any(feature = "node-editor-base", feature = "planning-base"))]
mod tip;
#[cfg(feature = "charts-base")]
mod whole;
#[cfg(any(
    feature = "charts-base",
    feature = "planning-base",
    feature = "print-view"
))]
mod words;
#[cfg(feature = "diagrams-base")]
mod zoom;

#[cfg(test)]
#[cfg(feature = "charts-base")]
mod tests;

#[cfg(feature = "planning-base")]
pub(crate) use arrows::{Arrow, arrows};
#[cfg(feature = "free-canvas")]
pub(crate) use canvas::{
    CanvasRoll, Inks, Over, Placing, canvas_rolled, dotted, over, stroked, writable, written_size,
};
#[cfg(feature = "free-canvas")]
pub(crate) use canvas_stage::{Small, miniature, pointed_at, trail};
#[cfg(feature = "charts-statistical-base")]
pub(crate) use chart::measure_in;
#[cfg(any(feature = "charts-network-base", feature = "map-view"))]
pub(crate) use chart::measure_name;
#[cfg(feature = "charts-base")]
pub(crate) use chart::{measure, shortened, sparkline_canvas, swatch};
#[cfg(feature = "chemical-formulas")]
pub(crate) use chemistry::{letters, sketched};
#[cfg(feature = "chess-board")]
pub(crate) use chess::{ChessInk, ChessTouch, chess_drawing, chess_input};
#[cfg(feature = "chord-sheets")]
pub(crate) use chords::{letters_of, sheet};
#[cfg(feature = "scheduling-base")]
pub(crate) use drag_scroll::scroll_at_edges;
#[cfg(feature = "drawings-base")]
pub(crate) use drawing::{Drawn, Pen, drawing, text_size};
#[cfg(feature = "node-editor-base")]
pub(crate) use graph::{Mark, hovered, marks};
#[cfg(feature = "special-inputs-base")]
pub(crate) use ink::{digit_width, modules, pen_lines};
#[cfg(feature = "planning-base")]
pub(crate) use input::PinchSteps;
#[cfg(any(feature = "charts-base", feature = "planning-base"))]
pub(crate) use input::Pull;
#[cfg(feature = "charts-base")]
pub(crate) use input::gripped;
#[cfg(any(feature = "charts-network-base", feature = "charts-special-base"))]
pub(crate) use input::pointed;
#[cfg(feature = "planning-base")]
pub(crate) use input::pulled;
#[cfg(feature = "charts-special-base")]
pub(crate) use input::{plane, pointed_by};
#[cfg(feature = "charts-base")]
pub(crate) use labels::Numbers;
#[cfg(feature = "map-view")]
pub(crate) use map::{MapArea, MapMark, map_drawing, map_input};
#[cfg(feature = "formulas")]
pub(crate) use math::{Lately, formula_drawing, letter_size, text_with_boxes};
#[cfg(feature = "charts-network-base")]
pub(crate) use network::{Patch, patches};
#[cfg(feature = "planning-base")]
pub(crate) use plan::{clip, pending_outline, plan_input, plan_picture, scroll_beside};
#[cfg(feature = "charts-special-base")]
pub(crate) use special::kept_figures;
#[cfg(any(feature = "biology-base", feature = "charts-special-base"))]
pub(crate) use special::{Figure, figures, width_of};
#[cfg(feature = "file-export")]
pub(crate) use still::{Copied, Places, Still, copied, into_toolbar, plain};
#[cfg(any(
    feature = "charts-base",
    feature = "node-editor-base",
    feature = "planning-base",
    feature = "special-inputs-base",
    feature = "viewers-base"
))]
pub use surface::{LabelPlace, PlotSurface};
#[cfg(feature = "charts-base")]
pub(crate) use surface::{right_room, top_room};
#[cfg(feature = "node-editor-base")]
pub(crate) use tip::before_tip;
#[cfg(feature = "charts-statistical-base")]
pub(crate) use whole::fills;
#[cfg(feature = "charts-base")]
pub(crate) use whole::{fits, listening};
#[cfg(any(
    feature = "charts-base",
    feature = "planning-base",
    feature = "print-view"
))]
pub(crate) use words::text_width;
#[cfg(feature = "diagrams-base")]
pub(crate) use zoom::{Roll, rolled, zoomed};

/// The element, which draws nothing of its children outside itself, with corners of `radius`.
#[cfg(any(
    feature = "free-canvas",
    feature = "charts-base",
    feature = "planning-base",
    feature = "print-view"
))]
pub(crate) fn clipped(element: rune::El, radius: f32) -> rune::El {
    element.clip_rounded(radius)
}
