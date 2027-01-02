//! Module `model.drawing`: drawings after the manner of technical illustrations (`drawings`).
//!
//! A kind of drawing is plain data that implements [`Picture`]: it puts lines, shapes, texts and the
//! parts that a user can select on a [`Sketch`]. Nothing here knows Rune (`RKA-019`). The view
//! `DrawingView` gives every kind zoom, selection, keys and words for assistive technology.

#[cfg(feature = "commutative-diagrams")]
mod arrows_diagram;
#[cfg(feature = "automata")]
mod automaton;
#[cfg(feature = "process-chains")]
mod chain;
#[cfg(feature = "circuits")]
mod circuit;
#[cfg(feature = "feynman-diagrams")]
mod feynman;
#[cfg(feature = "bit-fields")]
mod fields;
#[cfg(feature = "geometry")]
mod figure;
#[cfg(feature = "logic-diagrams")]
mod gates;
pub(crate) mod grip;
mod lines;
mod links;
mod loose;
#[cfg(feature = "mind-maps")]
mod mindmap;
#[cfg(feature = "mind-maps")]
mod mindmap_label;
#[cfg(feature = "mind-maps")]
mod mindmap_places;
#[cfg(test)]
mod mindmap_tests;
#[cfg(any(feature = "circuits", feature = "logic-diagrams"))]
mod norms;
mod notation;
#[cfg(any(feature = "circuits", feature = "logic-diagrams"))]
mod over;
mod parts;
#[cfg(feature = "petri-nets")]
mod petri;
mod phrase;
#[cfg(feature = "proofs")]
mod proof;
#[cfg(feature = "quantum-circuits")]
mod quantum;
#[cfg(feature = "entity-diagrams")]
mod relations;
#[cfg(feature = "set-diagrams")]
mod sets;
mod sketch;
#[cfg(feature = "syntax-diagrams")]
mod syntax;
#[cfg(test)]
mod tests;
mod texts;
#[cfg(feature = "tikz")]
mod tikz;
#[cfg(feature = "timing-diagrams")]
mod timing;
#[cfg(any(feature = "bit-fields", feature = "timing-diagrams"))]
mod wave_aid;

#[cfg(feature = "commutative-diagrams")]
pub use arrows_diagram::{
    CommutativeDiagram, DiagramArrow, DiagramCell, DiagramObject, LabelSide, MOST_ARROWS,
    MOST_COLUMNS, MOST_OBJECTS,
};
#[cfg(feature = "automata")]
pub use automaton::{Automaton, MOST_STATES, MOST_TRANSITIONS, State, Transition};
#[cfg(feature = "process-chains")]
pub use chain::{
    Chain, ChainBranch, ChainStep, Course, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS, StepShape,
    StepState,
};
#[cfg(feature = "circuits")]
pub use circuit::{
    Circuit, CircuitPart, DeviceKind, FARTHEST_GRID_POINT, GridPoint, MOST_CIRCUIT_PARTS,
    MOST_CIRCUIT_POINTS, PartKind, Turn,
};
#[cfg(feature = "feynman-diagrams")]
pub use feynman::{
    FARTHEST_VERTEX, FeynmanDiagram, FeynmanLine, FeynmanVertex, MOST_PARTICLES, MOST_VERTICES,
    Particle, VertexLook,
};
#[cfg(feature = "bit-fields")]
pub use fields::{BitFields, Field, MOST_BITS, MOST_FIELDS, MOST_WIDTH};
#[cfg(feature = "geometry")]
pub use figure::{
    Figure, FigureMark, FigurePoint, FigureTone, MOST_CURVE_VALUES, MOST_FIGURE_MARKS,
    MOST_FIGURE_POINTS, SchoolAxes,
};
#[cfg(feature = "logic-diagrams")]
pub use gates::{
    FARTHEST_LOGIC_COLUMN, FARTHEST_LOGIC_ROW, GateKind, Logic, LogicKind, LogicPart,
    MOST_LOGIC_LINKS, MOST_LOGIC_PARTS, Signal,
};
pub use lines::{arc, bezier, bow, corners, middle};
pub use loose::{MOST_TEXT, WaveError, WaveFault};
#[cfg(feature = "mind-maps")]
pub use mindmap::{MOST_CONCEPTS, Mindmap};
#[cfg(any(feature = "circuits", feature = "logic-diagrams"))]
pub use norms::Norm;
pub use notation::{MOST_NOTATION_BYTES, NotationError};
#[cfg(feature = "petri-nets")]
pub use petri::{MOST_ARCS, MOST_PLACES, NetArc, NetPlace, NetTransition, PetriNet};
#[cfg(feature = "proofs")]
pub use proof::{MOST_DEPTH, MOST_STEPS, Proof, ProofLine, ProofStep};
#[cfg(feature = "quantum-circuits")]
pub use quantum::{
    Carries, MOST_QUANTUM_FRAMES, MOST_QUANTUM_LINKS, MOST_QUANTUM_STEPS, MOST_QUANTUM_WIRES,
    QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire,
};
#[cfg(feature = "entity-diagrams")]
pub use relations::{
    Attribute, Cardinality, Entity, EntityDiagram, EntityNotation, MOST_ATTRIBUTES, MOST_ENTITIES,
    MOST_RELATION_ENDS, MOST_RELATIONS, Relation, RelationEnd,
};
#[cfg(feature = "set-diagrams")]
pub use sets::{MOST_SET_ENTRIES, MOST_SETS, SetItem, SetRegion, Sets};
pub use sketch::{
    Anchor, Area, Dash, Drawing, Ink, MOST_DRAWN, Mark, Paint, Part, Picture, Sketch, Spacing,
    Stroke, Tip, Tone, Type, Weight,
};
#[cfg(feature = "syntax-diagrams")]
pub use syntax::{
    Grammar, GrammarError, GrammarSpot, MOST_GRAMMAR_BYTES, MOST_SYNTAX_DEPTH, MOST_SYNTAX_LETTERS,
    MOST_SYNTAX_PARTS, MOST_SYNTAX_RULES, Syntax, SyntaxBox, SyntaxBoxKind, SyntaxDiagram,
    SyntaxNote, SyntaxPlaces, SyntaxRule, SyntaxTrack,
};
#[cfg(feature = "tikz")]
pub use tikz::{MOST_TIKZ_BYTES, MOST_TIKZ_ITEMS, Tikz};
#[cfg(feature = "timing-diagrams")]
pub use timing::{
    Clock, MOST_PIECES, MOST_ROWS, MOST_TIME, MOST_TIMING_LINKS, TimingDiagram, TimingLink,
    TimingRow, TimingSignal,
};
