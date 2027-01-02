//! Module `model.drawing`: drawings after the manner of technical illustrations (`drawings`).
//!
//! A kind of drawing is plain data that implements [`Picture`]: it puts lines, shapes, texts and the
//! parts that a user can select on a [`Sketch`]. Nothing here knows Rune (`RKA-019`). The view
//! `DrawingView` gives every kind zoom, selection, keys and words for assistive technology.

mod arrows_diagram;
mod automaton;
mod chain;
mod circuit;
mod feynman;
mod fields;
mod figure;
mod gates;
pub(crate) mod grip;
mod lines;
mod links;
mod loose;
mod mindmap;
mod mindmap_label;
mod mindmap_places;
#[cfg(test)]
mod mindmap_tests;
mod norms;
mod notation;
mod parts;
mod petri;
mod phrase;
mod proof;
mod quantum;
mod relations;
mod sets;
mod sketch;
mod syntax;
#[cfg(test)]
mod tests;
mod texts;
mod tikz;
mod timing;
mod wave_aid;

pub use arrows_diagram::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, LabelSide, MOST_ARROWS,
    MOST_COLUMNS, MOST_OBJECTS,
};
pub use automaton::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
pub use chain::{
    Chain, ChainBranch, ChainStep, Course, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS, StepShape,
    StepState,
};
pub use circuit::{
    Circuit, CircuitPart, DeviceKind, FARTHEST_GRID_POINT, GridPoint, MOST_CIRCUIT_PARTS,
    MOST_CIRCUIT_POINTS, PartKind, Turn,
};
pub use feynman::{
    FARTHEST_VERTEX, FeynmanDiagram, FeynmanLine, FeynmanVertex, MOST_PARTICLES, MOST_VERTICES,
    Particle, VertexLook,
};
pub use fields::{BitFields, Field, MOST_BITS, MOST_FIELDS, MOST_WIDTH};
pub use figure::{
    Figure, FigureMark, FigurePoint, FigureTone, MOST_CURVE_VALUES, MOST_FIGURE_MARKS,
    MOST_FIGURE_POINTS, SchoolAxes,
};
pub use gates::{
    FARTHEST_LOGIC_COLUMN, FARTHEST_LOGIC_ROW, GateKind, Logic, LogicKind, LogicPart,
    MOST_LOGIC_LINKS, MOST_LOGIC_PARTS, Norm, Signal,
};
pub use lines::{arc, bezier, bow, corners, middle};
pub use loose::{MOST_TEXT, WaveError, WaveFault};
pub use mindmap::{MOST_CONCEPTS, Mindmap};
pub use notation::{MOST_NOTATION_BYTES, NotationError};
pub use petri::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
pub use proof::{MOST_DEPTH, MOST_STEPS, Proof, ProofLine, ProofStep};
pub use quantum::{
    Carries, MOST_QUANTUM_FRAMES, MOST_QUANTUM_LINKS, MOST_QUANTUM_STEPS, MOST_QUANTUM_WIRES,
    QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire,
};
pub use relations::{
    Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_ENTITIES,
    MOST_RELATION_ENDS, MOST_RELATIONS, Relation, RelationEnd,
};
pub use sets::{MOST_SET_ENTRIES, MOST_SETS, SetItem, SetRegion, Sets};
pub use sketch::{
    Anchor, Area, Dash, Drawing, Ink, MOST_DRAWN, Mark, Paint, Part, Picture, Sketch, Spacing,
    Stroke, Tip, Tone, Type, Weight,
};
pub use syntax::{
    Grammar, GrammarError, GrammarSpot, MOST_GRAMMAR_BYTES, MOST_SYNTAX_DEPTH, MOST_SYNTAX_LETTERS,
    MOST_SYNTAX_PARTS, MOST_SYNTAX_RULES, Syntax, SyntaxBox, SyntaxBoxKind, SyntaxDiagram,
    SyntaxNote, SyntaxPlaces, SyntaxRule, SyntaxTrack,
};
pub use tikz::{MOST_TIKZ_BYTES, MOST_TIKZ_ITEMS, Tikz};
pub use timing::{
    Clock, MOST_PIECES, MOST_ROWS, MOST_TIME, MOST_TIMING_LINKS, TimingDiagram, TimingLink,
    TimingRow, TimingSignal,
};
