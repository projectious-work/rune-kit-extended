//! The stories of the drawings in the style of textbooks. Each kind adds its own.

use super::Story;
use crate::view::graph::drawing_samples::{automaton, chain, petri, tables};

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
            expected: &[("listbox", "States: 3, transitions: 4")],
            ..story("graph.drawing.automaton", "automaton", automaton)
        },
        Story {
            states: &["transition can fire", "transition cannot fire"],
            expected: &[("listbox", "Places: 3, transitions: 2, tokens: 3")],
            ..story("graph.drawing.petri", "petri", petri)
        },
        Story {
            states: &["entity selected"],
            expected: &[("listbox", "Entities: 2, relations: 1")],
            ..story("graph.drawing.tables", "tables", tables)
        },
        Story {
            states: &["step done", "step in progress", "step ahead"],
            expected: &[("listbox", "Steps: 4")],
            ..story("graph.drawing.chain", "chain", chain)
        },
    ]
}
