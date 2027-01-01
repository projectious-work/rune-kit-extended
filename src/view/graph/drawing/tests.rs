//! Tests of what a [`DrawingState`] keeps between two builds.

use super::*;
use crate::model::drawing::Automaton;

/// `DRW-012`: another text of the host shows at once, also in the same language.
#[test]
fn drw_012_a_new_text_makes_the_drawing_anew() {
    let state = DrawingState::new("one", Automaton::new(Vec::new(), &[]).unwrap());
    let kit = Kit::neutral(false);
    let said = state.drawing(&kit).summary().to_owned();
    assert_eq!(said, "States: 0, transitions: 0");
    assert!(Rc::ptr_eq(&state.drawing(&kit), &state.drawing(&kit)));
    let words = "States: {states}, transitions: {transitions}";
    let own = DrawingMessages::english().with(words, "{states} of them");
    let drawing = state.drawing(&kit.with_ext(own));
    assert_eq!(drawing.summary(), "0 of them");
}

#[test]
fn every_text_of_the_notations_is_german_too() {
    use crate::model::drawing::{Circuit, FeynmanDiagram, Figure, Logic, QuantumCircuit, Sets};

    let german = crate::view::messages::DrawingMessages::german();
    let mut all = Circuit::said();
    all.extend(Logic::said());
    all.extend(FeynmanDiagram::said());
    all.extend(QuantumCircuit::said());
    all.extend(Figure::said());
    all.extend(Sets::said());
    assert!(all.len() > 300, "{}", all.len());
    all.retain(|text| german.say(text) == *text);
    assert!(all.is_empty(), "Without a German text: {all:#?}");
}
