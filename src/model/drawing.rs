//! Module `model.drawing`: drawings after the manner of technical illustrations (`drawings`).
//!
//! A kind of drawing is plain data that implements [`Picture`]: it puts lines, shapes, texts and the
//! parts that a user can select on a [`Sketch`]. Nothing here knows Rune (`RKA-019`). The view
//! `DrawingView` gives every kind zoom, selection, keys and words for assistive technology.

mod arrows_diagram;
mod automaton;
mod chain;
mod circuit;
mod figure;
mod gates;
mod lines;
mod links;
mod mindmap;
mod petri;
mod proof;
mod quantum;
mod relations;
mod sets;
mod sketch;
mod syntax;
#[cfg(test)]
mod tests;
mod texts;

pub use arrows_diagram::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, LabelSide, MOST_ARROWS,
    MOST_COLUMNS, MOST_OBJECTS,
};
pub use automaton::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
pub use lines::{arc, bezier, bow, corners, middle};
pub use petri::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
pub use proof::{MOST_DEPTH, MOST_STEPS, Proof, ProofLine, ProofStep};
pub use quantum::{
    Carries, MOST_QUANTUM_FRAMES, MOST_QUANTUM_LINKS, MOST_QUANTUM_STEPS, MOST_QUANTUM_WIRES,
    QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire,
};
pub use sketch::{
    Anchor, Area, Dash, Drawing, Ink, MOST_DRAWN, Mark, Paint, Part, Picture, Sketch, Spacing,
    Stroke, Tip, Tone, Type, Weight,
};
