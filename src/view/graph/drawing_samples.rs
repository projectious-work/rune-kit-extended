//! The fixed data of the stories of drawings.

use rune::{El, col};
use rune_kit::Kit;

use super::drawing::{DrawingState, story_drawing};
use crate::model::base::Id;
use crate::model::drawing::{
    Attribute, Automaton, BitFields, Cardinality, Chain, ChainBranch, ChainStep, Clock,
    CommutativeDiagram, Course, DiagramArrow, DiagramObject, Entity, EntityDiagram, FeynmanDiagram,
    FeynmanLine, FeynmanVertex, Field, Grammar, Mindmap, NetArc, NetPlace, NetTransition, Particle,
    PetriNet, Proof, ProofStep, QuantumCircuit, QuantumStep, QuantumWire, Relation, State,
    StepShape, StepState, SyntaxDiagram, TimingDiagram, TimingLink, TimingSignal, Tone, Transition,
};
use crate::model::graph::{Direction, TreeItem};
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

pub(in crate::view) fn syntax(kit: &Kit) -> El {
    let rules = r#"
        sum = [ "-" ], term, { ( "+" | "-" ), term } ;
        term = digit, { digit } | "(", sum, ")" | ? a name ? ;
    "#;
    match Grammar::parse(rules) {
        Ok(rules) => {
            let diagram = SyntaxDiagram::new(rules);
            page(kit, &DrawingState::new("story-syntax", diagram))
        }
        Err(_) => col(),
    }
}

pub(in crate::view) fn mindmap(kit: &Kit) -> El {
    let concepts = vec![
        TreeItem::new("trip", "Trip"),
        TreeItem::new("stay", "Stay").below("trip"),
        TreeItem::new("hotel", "Hotel").below("stay"),
        TreeItem::new("tent", "Tent").below("stay"),
        TreeItem::new("see", "See").below("trip"),
        TreeItem::new("old", "Old town").below("see"),
        TreeItem::new("eat", "Eat").below("trip"),
    ];
    match Mindmap::new(concepts) {
        Ok(map) => {
            let mut state = DrawingState::new("story-mindmap", map.quiet("tent"));
            state.select(Some(&Id::new("old")));
            page(kit, &state)
        }
        Err(_) => col(),
    }
}

pub(in crate::view) fn tables(kit: &Kit) -> El {
    let entities = vec![
        Entity::new("customer", "Customer")
            .with(Attribute::new("id").key())
            .with(Attribute::new("name")),
        Entity::new("order", "Order")
            .with(Attribute::new("id").key())
            .with(Attribute::new("customer").foreign()),
    ];
    let relations = vec![
        Relation::new("places", "places")
            .end("customer", Cardinality::One)
            .end("order", Cardinality::ZeroOrMore),
    ];
    let Ok(diagram) = EntityDiagram::new(entities, relations) else {
        return col();
    };
    let mut state = DrawingState::new("story-tables", diagram.direction(Direction::Down));
    state.select(Some(&Id::new("order")));
    page(kit, &state)
}

pub(in crate::view) fn chain(kit: &Kit) -> El {
    let steps = vec![
        ChainStep::new("offer", "Offer").state(StepState::Done),
        ChainStep::new("check", "Accepted?")
            .shape(StepShape::Diamond)
            .state(StepState::Current),
        ChainStep::new("send", "Send")
            .via("yes")
            .state(StepState::Ahead),
    ];
    let revise = ChainStep::new("revise", "Revise").via("no");
    let branches = vec![ChainBranch::new("check", vec![revise])];
    match Chain::new(Course::Line(Direction::Down), steps, branches) {
        Ok(chain) => page(kit, &DrawingState::new("story-chain", chain)),
        Err(_) => col(),
    }
}

pub(in crate::view) fn timing(kit: &Kit) -> El {
    let rows = vec![
        TimingSignal::new("clock", "Clock")
            .clock(Clock::rising(5).arrows())
            .into(),
        TimingSignal::new("select", "CS")
            .active_low()
            .high(1.0)
            .mark("select")
            .low(3.0)
            .high(1.0)
            .into(),
        TimingSignal::new("data", "Data")
            .floating(1.0)
            .unknown(1.0)
            .mark("valid")
            .colored("7F", 2.0, Tone::Series(0))
            .floating(1.0)
            .into(),
    ];
    let links = vec![TimingLink::measure("access", "select", "valid")];
    match TimingDiagram::new(rows, links) {
        Ok(diagram) => page(
            kit,
            &DrawingState::new("story-timing", diagram.step(10.0, "ns")),
        ),
        Err(_) => col(),
    }
}

pub(in crate::view) fn fields(kit: &Kit) -> El {
    let fields = vec![
        Field::new("enable", "EN", 1).value(1),
        Field::new("overrun", "Overrun", 1).value(0),
        Field::reserved("free", 2),
        Field::new("mode", "Mode", 4).value(6),
        Field::new("count", "Count", 8)
            .value(0x5A)
            .tone(Tone::Series(0)),
    ];
    match BitFields::register(16, fields) {
        Ok(register) => page(kit, &DrawingState::new("story-fields", register)),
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

pub(in crate::view) fn quantum(kit: &Kit) -> El {
    let wires = vec![
        QuantumWire::qubit("a", "|0⟩"),
        QuantumWire::qubit("b", "|0⟩"),
        QuantumWire::bit("c", "c"),
    ];
    let steps = vec![
        QuantumStep::gate("h", "H", ["a"]),
        QuantumStep::not("x", ["b"]).controlled_by(["a"]),
        QuantumStep::measure("m", ["b"]).into_bit("c"),
    ];
    let Ok(circuit) = QuantumCircuit::new(wires, steps) else {
        return col();
    };
    let mut state = DrawingState::new("story-quantum", circuit);
    state.select(Some(&Id::new("x")));
    page(kit, &state)
}
