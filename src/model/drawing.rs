//! Module `model.drawing`: drawings after the manner of technical illustrations (`drawings`).
//!
//! A kind of drawing is plain data that implements [`Picture`]: it puts lines, shapes, texts and the
//! parts that a user can select on a [`Sketch`]. Nothing here knows Rune (`RKA-019`). The view
//! `DrawingView` gives every kind zoom, selection, keys and words for assistive technology.

mod automaton;
mod chain;
mod circuit;
mod fields;
mod figure;
mod gates;
mod lines;
mod links;
mod loose;
mod mindmap;
mod petri;
mod relations;
mod sets;
mod sketch;
mod syntax;
#[cfg(test)]
mod tests;
mod timing;

pub use automaton::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
pub use fields::{BitFields, Field, MOST_BITS, MOST_FIELDS, MOST_WIDTH};
pub use lines::{arc, bezier, bow, corners, middle};
pub use loose::{MOST_TEXT, WaveError, WaveFault};
pub use petri::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
pub use sketch::{
    Anchor, Area, Dash, Drawing, Ink, MOST_DRAWN, Mark, Paint, Part, Picture, Sketch, Spacing,
    Stroke, Tip, Tone, Type, Weight,
};
pub use timing::{
    Clock, MOST_PIECES, MOST_ROWS, MOST_TIME, MOST_TIMING_LINKS, Signal, TimingDiagram, TimingLink,
    TimingRow,
};
