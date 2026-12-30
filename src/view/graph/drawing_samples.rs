//! The fixed data of the stories of drawings.

use rune::{El, col};
use rune_kit::Kit;

use super::drawing::{DrawingState, story_drawing};
use crate::model::base::Id;
use crate::model::drawing::{
    Attribute, Automaton, Cardinality, Chain, ChainBranch, ChainStep, Course, Entity,
    EntityDiagram, Mindmap, NetArc, NetPlace, NetTransition, PetriNet, Relation, State, StepShape,
    StepState, Transition,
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
