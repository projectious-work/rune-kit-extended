//! The stories of the drawings in the style of textbooks. Each kind adds its own.

use super::Story;
use crate::view::graph::drawing_samples::{automaton, fields, petri, timing};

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
            states: &["clock", "value", "unknown", "not driven", "measure"],
            expected: &[("list-box", "Signals: 3, length: 50 ns")],
            ..story("graph.drawing.timing", "timing", timing)
        },
        Story {
            states: &["value", "reserved", "name below the row"],
            expected: &[("list-box", "Fields: 5, bits: 16")],
            ..story("graph.drawing.fields", "fields", fields)
        },
    ]
}
