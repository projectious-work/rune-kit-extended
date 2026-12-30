//! Module `model.drawing`: drawings after the manner of technical illustrations (`drawings`).
//!
//! A kind of drawing is plain data that implements [`Picture`]: it puts lines, shapes, texts and the
//! parts that a user can select on a [`Sketch`]. Nothing here knows Rune (`RKA-019`). The view
//! `DrawingView` gives every kind zoom, selection, keys and words for assistive technology.

mod automaton;
mod chain;
mod circuit;
mod figure;
mod gates;
mod lines;
mod links;
mod mindmap;
mod petri;
mod relations;
mod sets;
mod sketch;
mod syntax;
#[cfg(test)]
mod tests;

pub use automaton::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
pub use chain::{
    Chain, ChainBranch, ChainStep, Course, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS, StepShape,
    StepState,
};
pub use lines::{arc, bezier, bow, corners, middle};
pub use petri::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
pub use relations::{
    Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_ENTITIES,
    MOST_RELATION_ENDS, MOST_RELATIONS, Relation, RelationEnd,
};
pub use sketch::{
    Anchor, Area, Dash, Drawing, Ink, MOST_DRAWN, Mark, Paint, Part, Picture, Sketch, Spacing,
    Stroke, Tip, Tone, Type, Weight,
};
