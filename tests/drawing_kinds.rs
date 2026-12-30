//! `drawings@v1`: the kinds of drawings from outside of the crate.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "drawings")]

use std::cell::RefCell;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::drawing::{
    Attribute, Automaton, Cardinality, Chain, ChainBranch, ChainStep, Circuit, CircuitPart, Course,
    DeviceKind, Drawing, Entity, EntityDiagram, EntityNotation, Figure, FigureMark, FigurePoint,
    GateKind, Logic, LogicPart, Mindmap, NetArc, NetPlace, NetTransition, PartKind, PetriNet,
    Picture, Relation, SetItem, SetRegion, Sets, Sketch, Spacing, State, StepState, Transition,
    Type,
};
use rune_kit_extended::model::graph::TreeItem;
use rune_kit_extended::view::messages::DrawingMessages;

/// A letter is 7 wide and a line 16 high.
fn sketched(picture: &dyn Picture) -> Drawing {
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, places: usize| format!("{value:.places$}");
    let spoken = RefCell::new(Vec::new());
    let say = |words: &str| {
        spoken.borrow_mut().push(words.to_owned());
        words.to_owned()
    };
    let mut pen = Sketch::new(&measure, &number, Spacing::default()).say(&say);
    picture.sketch(&mut pen);
    let drawing = pen.finish();
    // Whatever a kind says in English, there is a German text for it.
    let german = DrawingMessages::german();
    for words in spoken.borrow().iter() {
        assert_ne!(german.say(words), words, "no German text");
    }
    assert!(!drawing.is_cut() && !drawing.summary().is_empty());
    drawing
}

fn detail(drawing: &Drawing, id: &str) -> String {
    let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
    part.unwrap().detail.clone()
}

/// Which words over a and b end in "ab", guessed: two ways for the same letter.
fn guess() -> Automaton {
    let states = vec![
        State::new("0", "0").start(),
        State::new("1", "1"),
        State::new("2", "2").accepting(),
    ];
    let links = [
        Transition::new("0", "0", "a").or("b"),
        Transition::new("0", "1", "a"),
        Transition::new("1", "2", "b"),
    ];
    Automaton::new(states, &links).unwrap()
}

#[test]
fn an_automaton_takes_every_way_for_a_symbol() {
    let mut automaton = guess();
    for (word, accepted) in [("ab", true), ("ba", false), ("aabab", true), ("abb", false)] {
        automaton.restart();
        for symbol in word.chars() {
            assert!(automaton.step(&symbol.to_string()));
        }
        assert_eq!(automaton.accepts(), accepted, "{word}");
    }
    assert!(!automaton.step("c"));
    assert_eq!(automaton.active().count(), 0);
}

#[test]
fn an_automaton_says_its_states_and_joins_symbols() {
    let drawing = sketched(&guess());
    assert_eq!(drawing.summary(), "States: 3, transitions: 3");
    assert_eq!(detail(&drawing, "0>0"), "a, b");
    assert_eq!(
        detail(&drawing, "0"),
        "start; active; a, b leads to 0; a leads to 1"
    );
    assert_eq!(detail(&drawing, "2"), "accepting; no transition leaves it");
}

#[test]
fn automata_with_faults_are_refused() {
    let two = || vec![State::new("a", "A"), State::new("a", "B")];
    let twice = Automaton::new(two(), &[]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let far = Automaton::new(
        vec![State::new("a", "A")],
        &[Transition::new("a", "b", "x")],
    );
    assert!(matches!(far, Err(ModelError::UnknownId { .. })));
    let nowhere = Automaton::new(vec![State::new("a", "A").at(f32::NAN, 0.0)], &[]);
    assert!(matches!(nowhere, Err(ModelError::NonFinite { .. })));
    let many = (0..501).map(|n| State::new(n.to_string(), "")).collect();
    let many = Automaton::new(many, &[]);
    assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
}

/// A machine that works while the light is off, with room for two pieces.
fn machine() -> PetriNet {
    let places = vec![
        NetPlace::new("in", "In").tokens(5),
        NetPlace::new("light", "Light"),
        NetPlace::new("out", "Out").room(2),
    ];
    let gates = vec![NetTransition::new("work", "Work")];
    let arcs = [
        NetArc::new("in", "work").tokens(2),
        NetArc::new("light", "work").blocks(),
        NetArc::new("work", "out"),
    ];
    PetriNet::new(places, gates, &arcs).unwrap()
}

#[test]
fn a_transition_fires_only_with_tokens_and_room() {
    let (mut net, work) = (machine(), Id::new("work"));
    assert!(net.fire(&work) && net.fire(&work));
    assert_eq!(net.tokens(&Id::new("in")), Some(1));
    assert_eq!(net.tokens(&Id::new("out")), Some(2));
    assert!(!net.fire(&work) && net.enabled().count() == 0);
    net.restart();
    assert_eq!(net.enabled().count(), 1);
    assert!(!net.fire(&Id::new("other")));
}

#[test]
fn a_net_says_its_tokens_and_what_can_fire() {
    let drawing = sketched(&machine());
    assert_eq!(drawing.summary(), "Places: 3, transitions: 1, tokens: 5");
    assert_eq!(detail(&drawing, "out"), "no token; room for 2");
    assert_eq!(
        detail(&drawing, "work"),
        "can fire; takes from 2 from In; needs Light to be empty; gives to Out"
    );
}

#[test]
fn nets_with_faults_are_refused() {
    let made = |arcs: &[NetArc]| {
        let places = vec![NetPlace::new("p", "P"), NetPlace::new("q", "Q")];
        PetriNet::new(places, vec![NetTransition::new("t", "T")], arcs)
    };
    assert!(matches!(
        made(&[NetArc::new("p", "q")]),
        Err(ModelError::UnknownId { .. })
    ));
    let none = made(&[NetArc::new("p", "t").tokens(0)]);
    assert!(matches!(none, Err(ModelError::InvalidDomain)));
    let back = made(&[NetArc::new("t", "p").blocks()]);
    assert!(matches!(back, Err(ModelError::InvalidDomain)));
}

/// Many states and transitions stay within the time of a frame or two, counted in marks.
#[test]
fn the_largest_automaton_is_drawn() {
    let states = (0..500).map(|n| State::new(n.to_string(), n.to_string()));
    let links = (0..2_000).map(|n| {
        let (from, to) = (n % 500, (n * 7 + 1) % 500);
        Transition::new(from.to_string(), to.to_string(), "x")
    });
    let links: Vec<_> = links.collect();
    let automaton = Automaton::new(states.collect(), &links).unwrap();
    assert!(sketched(&automaton).marks().len() > 1_000);
}

/// A right triangle that says its angle and the length of a side.
#[test]
fn a_figure_says_its_angles_and_lengths() {
    let points = vec![
        FigurePoint::at("A", [0.0, 0.0]),
        FigurePoint::at("B", [4.0, 0.0]),
        FigurePoint::at("C", [0.0, 3.0]),
    ];
    let marks = vec![
        FigureMark::polygon(&["A", "B", "C"]),
        FigureMark::circle("A", "B"),
        FigureMark::segment(["A", "B"]),
        FigureMark::arrow(["A", "C"]),
        FigureMark::angle(["B", "A", "C"]),
        FigureMark::angle(["C", "B", "A"]),
        FigureMark::length(["B", "C"]),
        FigureMark::equal(["A", "B"], 1),
        FigureMark::brace(["A", "B"], "c"),
        FigureMark::function([0.0, 1.0], |x| x),
    ];
    let drawing = sketched(&Figure::new(points, marks).unwrap());
    let said: Vec<_> = drawing.parts().iter().map(|p| &p.detail).collect();
    assert!(said.iter().any(|one| one.contains("90")), "{said:?}");
    assert!(said.iter().any(|one| one.contains('5')), "{said:?}");
}

#[test]
fn sets_say_what_is_in_their_regions() {
    let sets = vec![SetItem::new("a", "A"), SetItem::new("b", "B")];
    let regions = vec![
        SetRegion::new(&["a"]).value(3.0),
        SetRegion::new(&["a", "b"]).entries(&["Whale"]).marked(),
        SetRegion::new(&[]).entries(&["Eagle"]),
    ];
    let drawing = sketched(&Sets::new(sets, regions).unwrap().around("Animals"));
    let said: Vec<_> = drawing.parts().iter().map(|p| &p.detail).collect();
    assert!(said.iter().any(|one| one.contains("Whale")), "{said:?}");
}

#[test]
fn a_circuit_says_its_parts_and_their_connections() {
    let parts = vec![
        CircuitPart::between("u", PartKind::Battery, [0, 0], [0, 4])
            .named("U1")
            .value("9 V"),
        CircuitPart::between("r", PartKind::Resistor, [0, 0], [6, 0]).named("R1"),
        CircuitPart::between("h", PartKind::Lamp, [6, 0], [6, 4]).named("H1"),
        CircuitPart::at("g", DeviceKind::Ground, [0, 4]),
    ];
    let circuit = Circuit::new(parts, vec![vec![[0, 4], [6, 4]]]).unwrap();
    let drawing = sketched(&circuit);
    assert_eq!(drawing.summary(), "Parts: 4");
    assert_eq!(detail(&drawing, "r"), "Resistor; connected to U1, H1");
}

#[test]
fn a_logic_diagram_says_the_values_of_its_gates() {
    let parts = vec![
        LogicPart::input("a", "A").holding([true]),
        LogicPart::input("b", "B").holding([true]),
        LogicPart::gate("n", GateKind::Nand, ["a", "b"]),
        LogicPart::output("y", "Y", "n"),
    ];
    let drawing = sketched(&Logic::new(parts).unwrap());
    assert_eq!(drawing.summary(), "Parts: 4");
    assert_eq!(detail(&drawing, "n"), "value 0; takes A, B");
}

#[test]
fn entities_and_relations_say_what_the_picture_shows() {
    use Cardinality::{One, OneOrMore, ZeroOrMore, ZeroOrOne};
    let entities = vec![
        Entity::new("a", "House")
            .with(Attribute::new("number").key())
            .with(Attribute::new("age").derived()),
        Entity::new("b", "Room")
            .weak()
            .with(Attribute::new("house").of("int").key().foreign())
            .with(Attribute::new("use").many()),
    ];
    let relations = vec![
        Relation::new("has", "has")
            .end("a", One)
            .end("b", OneOrMore),
        Relation::new("next", "")
            .end("b", ZeroOrOne)
            .role("left")
            .end("b", ZeroOrMore),
    ];
    let diagram = EntityDiagram::new(entities, relations).unwrap();
    for notation in [EntityNotation::Chen, EntityNotation::CrowsFoot] {
        let drawing = sketched(&diagram.clone().notation(notation));
        assert_eq!(drawing.summary(), "Entities: 2, relations: 2");
        assert_eq!(detail(&drawing, "a"), "number (key), age (calculated)");
        let room = "weak entity, house (int, key, foreign key), use (several values)";
        assert_eq!(detail(&drawing, "b"), room);
        assert_eq!(
            detail(&drawing, "has"),
            "House: exactly one; Room: one or more"
        );
        let next = "Room (left): none or one; Room: any number";
        assert_eq!(detail(&drawing, "next"), next);
    }
}

#[test]
fn a_chain_says_the_state_of_its_steps_and_what_comes_next() {
    let steps = vec![
        ChainStep::new("a", "Ask").state(StepState::Done),
        ChainStep::new("b", "Build")
            .via("yes")
            .state(StepState::Current),
        ChainStep::new("c", "Close").state(StepState::Ahead),
    ];
    let stop = ChainStep::new("d", "Stop").via("no");
    let branch = ChainBranch::new("a", vec![stop]).into("c");
    let chain = Chain::new(Course::default(), steps, vec![branch]).unwrap();
    let drawing = sketched(&chain);
    assert_eq!(drawing.summary(), "Steps: 4");
    assert_eq!(detail(&drawing, "a"), "done; then Build (yes), Stop (no)");
    assert_eq!(detail(&drawing, "b"), "in progress; then Close");
    assert_eq!(detail(&drawing, "c"), "not started");
    assert_eq!(detail(&drawing, "d"), "then Close");
    let one = Chain::new(Course::Circle, vec![ChainStep::new("a", "Ask")], Vec::new());
    assert_eq!(sketched(&one.unwrap()).summary(), "Steps: 1");
}

#[test]
fn a_mind_map_says_its_topic_and_what_a_concept_hangs_on() {
    let concepts = vec![
        TreeItem::new("trip", "Trip"),
        TreeItem::new("stay", "Where to stay").below("trip"),
        TreeItem::new("tent", "Camping\u{AD}place")
            .below("stay")
            .detail("If it is dry"),
    ];
    let map = Mindmap::new(concepts).unwrap().quiet("tent");
    let drawing = sketched(&map);
    assert_eq!(drawing.summary(), "Trip");
    assert_eq!(drawing.parts()[2].name, "Campingplace");
    assert_eq!(detail(&drawing, "tent"), "If it is dry, Where to stay");
}
