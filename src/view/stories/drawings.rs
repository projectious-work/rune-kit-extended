//! The stories of the drawings in the style of textbooks. Each kind adds its own.

use super::Story;
use crate::view::graph::drawing_samples::{
    automaton, chain, diagram, feynman, fields, mindmap, petri, proof, quantum, syntax, tables,
    timing,
};

pub(super) fn stories() -> Vec<Story> {
    let story = |id, variant, build| Story {
        id,
        component: "DrawingView",
        variant,
        states: &[],
        feature: "drawings",
        fixture: "fixed data",
        seed: 0,
        controls: &["+", "-", "0", "1", "Arrows", "Enter", "Escape"],
        expected: &[],
        build,
    };
    vec![
        Story {
            states: &["state active", "part selected"],
            expected: &[("list-box", "q₂: accepting; a leads to q₀")],
            ..story("graph.drawing.automaton", "automaton", automaton)
        },
        Story {
            states: &["transition can fire", "transition cannot fire"],
            expected: &[("list-box", "Places: 3, transitions: 2, tokens: 3")],
            ..story("graph.drawing.petri", "petri", petri)
        },
        Story {
            states: &["track around", "track back", "further rows"],
            expected: &[("list-box", "Rules: 2")],
            ..story("graph.drawing.syntax", "syntax", syntax)
        },
        Story {
            states: &["part selected"],
            expected: &[("list-box", "Old town: See")],
            ..story("graph.drawing.mindmap", "mindmap", mindmap)
        },
        Story {
            states: &["entity selected"],
            expected: &[("list-box", "Order: id (key), customer (foreign key)")],
            ..story("graph.drawing.tables", "tables", tables)
        },
        Story {
            states: &["step done", "step in progress", "step ahead"],
            expected: &[("list-box", "Steps: 4")],
            ..story("graph.drawing.chain", "chain", chain)
        },
        Story {
            states: &["clock", "value", "unknown", "not driven", "measure"],
            expected: &[("list-box", "Signals: 3, length: 50 ns")],
            ..story("graph.drawing.timing", "timing", timing)
        },
        Story {
            states: &["value", "reserved", "name below the row"],
            expected: &[("list-box", "Fields: 5, bits: 16")],
            ..story("graph.drawing.fields", "fields", fields)
        },
        Story {
            states: &["way shown"],
            expected: &[("list-box", "Objects: 4, arrows: 4; shown way: p, f")],
            ..story("graph.drawing.diagram", "diagram", diagram)
        },
        Story {
            states: &["part selected"],
            expected: &[(
                "list-box",
                "The street is wet: by so; from It rains; Rain wets the street",
            )],
            ..story("graph.drawing.proof", "proof", proof)
        },
        Story {
            states: &["lines of several kinds", "momentum"],
            expected: &[(
                "list-box",
                "Incoming: 2, outgoing: 2, vertices: 2, loops: 0",
            )],
            ..story("graph.drawing.feynman", "feynman", feynman)
        },
        Story {
            states: &["part selected"],
            expected: &[(
                "list-box",
                "NOT gate: acts on |0⟩ on wire 2; where |0⟩ on wire 1 is 1; column 2",
            )],
            ..story("graph.drawing.quantum", "quantum", quantum)
        },
    ]
}
