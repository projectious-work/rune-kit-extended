//! The stories of the drawings in the style of textbooks. Each kind adds its own.

use super::Story;
use crate::view::graph::drawing_samples::{automaton, diagram, feynman, petri, proof};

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
    ]
}
