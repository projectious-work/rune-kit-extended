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

/// `DRP-053`: the keys lead an entry from each region to each other one.
#[test]
fn every_region_is_reached_by_keys() {
    use std::collections::BTreeSet;

    use crate::model::drawing::{SetItem, SetRegion, Sets};

    let names = ["A", "B", "C", "D"];
    for count in 1..=4 {
        let kit = Kit::neutral(false);
        let next = |mask: usize| {
            let inside = (0..count).filter(|at| mask & (1 << at) != 0);
            let inside: Vec<&str> = inside.map(|at| names[at]).collect();
            let items = names[..count].iter().map(|name| SetItem::new(*name, *name));
            let regions = vec![SetRegion::new(&inside).entries(&["x"])];
            let sets = Sets::new(items.collect(), regions).unwrap().around("All");
            let drawing = DrawingState::new("sets", sets).drawing(&kit);
            let ways = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
            let onto = ways.map(|way| grab::beyond(&drawing, &Id::new("entry/x"), way));
            let number = |id: Id| id.as_str()["region/".len()..].parse::<usize>().unwrap();
            onto.into_iter().flatten().map(number).collect::<Vec<_>>()
        };
        let steps: Vec<_> = (0..1 << count).map(next).collect();
        for from in 0..1 << count {
            let (mut seen, mut open) = (BTreeSet::from([from]), vec![from]);
            while let Some(at) = open.pop() {
                open.extend(steps[at].iter().copied().filter(|to| seen.insert(*to)));
            }
            assert_eq!(
                seen.len(),
                1 << count,
                "{count} sets, from {from}: {steps:?}"
            );
        }
    }
}
