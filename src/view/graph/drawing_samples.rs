//! The fixed data of the stories of drawings.

use rune::{El, col};
use rune_kit::Kit;

use super::drawing::{DrawingState, story_drawing};
use crate::model::base::Id;
use crate::model::drawing::{
    Automaton, CommutativeDiagram, DiagramArrow, DiagramObject, FeynmanDiagram, FeynmanLine,
    FeynmanVertex, NetArc, NetPlace, NetTransition, Particle, PetriNet, Proof, ProofStep, State,
    Transition,
};
use crate::view::tokens::measures;

fn page(kit: &Kit, state: &DrawingState) -> El {
    let layout = measures(kit);
    let side = layout.size.touch * 8.0;
    col()
        .padding(layout.space.page)
        .fill(kit.c.bg_base)
        .child(story_drawing(state, [side; 2], kit))
}

pub(in crate::view) fn automaton(kit: &Kit) -> El {
    let states = vec![
        State::new("q0", "q₀").start().at(0.0, 0.0),
        State::new("q1", "q₁").at(1.0, 0.0),
        State::new("q2", "q₂").accepting().at(0.5, 1.0),
    ];
    let links = [
        Transition::new("q0", "q0", "b"),
        Transition::new("q0", "q1", "a"),
        Transition::new("q1", "q2", "b"),
        Transition::new("q2", "q0", "a"),
    ];
    // Fixed data without a fault is never refused, here and below.
    let Ok(mut automaton) = Automaton::new(states, &links) else {
        return col();
    };
    automaton.step("a");
    let mut state = DrawingState::new("story-automaton", automaton);
    state.select(Some(&Id::new("q2")));
    page(kit, &state)
}

pub(in crate::view) fn petri(kit: &Kit) -> El {
    let places = vec![
        NetPlace::new("in", "Orders").tokens(3).at(0.0, 0.0),
        NetPlace::new("work", "At work").room(1).at(1.0, 0.0),
        NetPlace::new("out", "Packed").at(1.0, 1.0),
    ];
    let gates = vec![
        NetTransition::new("start", "Start").at(0.5, 0.0),
        NetTransition::new("end", "Finish").at(1.0, 0.5),
    ];
    let arcs = [
        NetArc::new("in", "start"),
        NetArc::new("start", "work"),
        NetArc::new("work", "end"),
        NetArc::new("end", "out"),
    ];
    match PetriNet::new(places, gates, &arcs) {
        Ok(net) => page(kit, &DrawingState::new("story-petri", net)),
        Err(_) => col(),
    }
}

pub(in crate::view) fn diagram(kit: &Kit) -> El {
    let objects = vec![
        DiagramObject::new("P", "P", 0.0, 0.0).pullback(),
        DiagramObject::new("X", "X", 1.0, 0.0),
        DiagramObject::new("Y", "Y", 0.0, 1.0),
        DiagramObject::new("Z", "Z", 1.0, 1.0),
    ];
    let arrows = vec![
        DiagramArrow::new("p", "P", "X").label("p").epi(),
        DiagramArrow::new("q", "P", "Y").label("q").dashed(),
        DiagramArrow::new("f", "X", "Z").label("f").inclusion(),
        DiagramArrow::new("g", "Y", "Z").label("g").mono(),
    ];
    let Ok(mut diagram) = CommutativeDiagram::new(objects, arrows) else {
        return col();
    };
    diagram.follow(&["p", "f"].map(Id::new));
    page(kit, &DrawingState::new("story-diagram", diagram))
}

pub(in crate::view) fn proof(kit: &Kit) -> El {
    let steps = vec![
        ProofStep::new("rain", "It rains"),
        ProofStep::new("wet", "Rain wets the street"),
        ProofStep::new("end", "The street is wet")
            .from(["rain", "wet"])
            .rule("so"),
    ];
    let Ok(proof) = Proof::new(steps) else {
        return col();
    };
    let mut state = DrawingState::new("story-proof", proof);
    state.select(Some(&Id::new("end")));
    page(kit, &state)
}

pub(in crate::view) fn feynman(kit: &Kit) -> El {
    let vertices = vec![
        FeynmanVertex::incoming("in", "u"),
        FeynmanVertex::incoming("anti-in", "ū"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
        FeynmanVertex::outgoing("out", "d"),
        FeynmanVertex::outgoing("light", "γ"),
    ];
    let line = |particle, from: &str, to: &str| {
        FeynmanLine::new(format!("{from}-{to}"), particle, from, to)
    };
    let lines = vec![
        line(Particle::Fermion, "in", "a").momentum("p"),
        line(Particle::Fermion, "a", "anti-in"),
        line(Particle::Gluon, "a", "b").named("g"),
        line(Particle::Fermion, "b", "out"),
        line(Particle::Photon, "b", "light"),
    ];
    match FeynmanDiagram::new(vertices, lines) {
        Ok(diagram) => page(kit, &DrawingState::new("story-feynman", diagram)),
        Err(_) => col(),
    }
}
