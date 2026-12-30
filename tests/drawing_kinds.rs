//! `drawings@v1`: the kinds of drawings from outside of the crate.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "drawings")]

use std::cell::RefCell;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::drawing::{
    Attribute, Automaton, Cardinality, Chain, ChainBranch, ChainStep, Circuit, CircuitPart,
    CommutativeDiagram, Course, DeviceKind, DiagramArrow, DiagramCell, DiagramObject, Drawing,
    Entity, EntityDiagram, EntityNotation, FeynmanDiagram, FeynmanLine, FeynmanVertex, Figure,
    FigureMark, FigurePoint, GateKind, Grammar, Logic, LogicPart, Mindmap, NetArc, NetPlace,
    NetTransition, PartKind, Particle, PetriNet, Picture, Proof, ProofLine, ProofStep, Relation,
    SetItem, SetRegion, Sets, Sketch, Spacing, State, StepState, SyntaxDiagram, Transition, Type,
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

#[test]
fn rules_say_what_they_stand_for() {
    let rules = r#"a = b, "x", ? any sign ?, 2 * c; b = "y" | "z";"#;
    let drawing = sketched(&SyntaxDiagram::new(Grammar::parse(rules).unwrap()));
    assert_eq!(drawing.summary(), "Rules: 2");
    assert_eq!(detail(&drawing, "0.0"), r#"b = "y" | "z""#);
    assert_eq!(detail(&drawing, "0.1"), "exactly these letters");
    assert_eq!(detail(&drawing, "0.2"), "letters in words");
    assert_eq!(detail(&drawing, "0.3"), "a rule that is not here");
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

/// A square in which an arrow of every look occurs.
fn square() -> CommutativeDiagram {
    let objects = vec![
        DiagramObject::new("a", "A", 0.0, 0.0).pullback(),
        DiagramObject::new("b", "B", 1.0, 0.0),
        DiagramObject::new("c", "C", 0.0, 1.0),
        DiagramObject::new("d", "D", 1.0, 1.0).pushout(),
    ];
    let arrows = vec![
        DiagramArrow::new("f", "a", "b").label("f").inclusion(),
        DiagramArrow::new("g", "a", "c").label("g").mono().dashed(),
        DiagramArrow::new("h", "b", "d").label("h").epi().over(),
        DiagramArrow::new("k", "c", "d").label("k").iso().maps_to(),
        DiagramArrow::new("e", "d", "d").equal(),
    ];
    let cell = DiagramCell::new("t", "f", "k").label("t");
    let diagram = CommutativeDiagram::new(objects, arrows).unwrap();
    diagram.cells(vec![cell]).unwrap()
}

/// `NDG-026`: a voice says what the looks of arrows and marks mean.
#[test]
fn ndg_026_a_diagram_says_its_arrows() {
    let drawing = sketched(&square());
    assert_eq!(drawing.summary(), "Objects: 4, arrows: 6");
    for (id, said) in [
        ("a", "pullback; f to B; g to C"),
        ("b", "h to D"),
        ("d", "pushout; an arrow to D"),
        ("f", "A to B; inclusion"),
        ("g", "A to C; monomorphism; follows from the others"),
        ("h", "B to D; epimorphism"),
        ("k", "C to D; maps an element; isomorphism"),
        ("e", "D to D; equal"),
        ("t", "f to k"),
    ] {
        assert_eq!(detail(&drawing, id), said, "{id}");
    }
    let objects = vec![DiagramObject::new("a", "A", 0.0, 0.0)];
    let alone = CommutativeDiagram::new(objects, Vec::new()).unwrap();
    assert_eq!(detail(&sketched(&alone), "a"), "no arrow leaves it");
}

/// `NDG-025`: only arrows that follow each other are a way.
#[test]
fn ndg_025_a_way_follows_the_arrows() {
    let mut diagram = square();
    assert!(diagram.follow(&["f", "h"].map(Id::new)));
    assert!(!diagram.follow(&["f", "k"].map(Id::new)));
    assert!(!diagram.follow(&[Id::new("t")]));
    let drawing = sketched(&diagram);
    assert_eq!(drawing.summary(), "Objects: 4, arrows: 6; shown way: f, h");
    assert_eq!(detail(&drawing, "f"), "A to B; inclusion; on the shown way");
    assert!(diagram.follow(&[]) && diagram.way().count() == 0);
}

/// `NDG-020`: bad data are refused with a reason.
#[test]
fn ndg_020_diagrams_with_faults_are_refused() {
    let object = |id: &str, column: f32| DiagramObject::new(id, "", column, 0.0);
    let made = CommutativeDiagram::new;
    let arrow = |from: &str, to: &str| DiagramArrow::new("f", from, to);
    let refused = [
        (
            made(vec![object("a", 0.0), object("a", 1.0)], vec![]),
            "duplicate_id",
        ),
        (
            made(vec![object("f", 0.0)], vec![arrow("f", "f")]),
            "duplicate_id",
        ),
        (
            made(vec![object("a", 0.0)], vec![arrow("a", "b")]),
            "unknown_id",
        ),
        (made(vec![object("a", f32::NAN)], vec![]), "non_finite"),
        (
            made(
                vec![object("a", 0.0)],
                vec![arrow("a", "a").bend(f32::INFINITY)],
            ),
            "non_finite",
        ),
        (made(vec![object("a", -1.0)], vec![]), "invalid_domain"),
        (made(vec![object("a", 1.0e9)], vec![]), "invalid_domain"),
        (
            made(
                (0..201).map(|n| object(&n.to_string(), 0.0)).collect(),
                vec![],
            ),
            "limit_exceeded",
        ),
        (
            square().cells(vec![DiagramCell::new("t", "f", "a")]),
            "unknown_id",
        ),
        (
            square().cells(vec![DiagramCell::new("f", "f", "g")]),
            "duplicate_id",
        ),
    ];
    for (diagram, code) in refused {
        assert_eq!(diagram.unwrap_err().code(), code);
    }
}

/// `NDG-020`: the largest diagram is drawn.
#[test]
fn ndg_020_the_largest_diagram_is_drawn() {
    let object = |n: u16| {
        let (column, row) = (f32::from(n % 20), f32::from(n / 20));
        DiagramObject::new(n.to_string(), n.to_string(), column, row)
    };
    let arrow = |n: u16| {
        let (from, to) = (n % 200, (n * 7 + 1) % 200);
        DiagramArrow::new(format!("a{n}"), from.to_string(), to.to_string()).label("x")
    };
    let arrows = (0..500).map(arrow).collect();
    let diagram = CommutativeDiagram::new((0..200).map(object).collect(), arrows).unwrap();
    assert!(sketched(&diagram).marks().len() > 1_000);
}

fn proof() -> Vec<ProofStep> {
    vec![
        ProofStep::new("end", "B").from(["if", "a"]).rule("MP"),
        ProofStep::new("if", "A to B"),
        ProofStep::new("a", "A").rule("Ax"),
    ]
}

/// `NDG-041`: a proof is read from its premises to its end.
#[test]
fn ndg_041_a_proof_says_its_steps() {
    let proof = Proof::new(proof()).unwrap();
    assert_eq!(proof.conclusion().unwrap().words(), "B");
    let drawing = sketched(&proof);
    assert_eq!(
        drawing.summary(),
        "Proof of B; statements: 3, assumptions: 1"
    );
    assert_eq!(detail(&drawing, "end"), "by MP; from A to B; A");
    assert_eq!(detail(&drawing, "if"), "assumption");
    assert_eq!(detail(&drawing, "a"), "axiom Ax");
    assert_eq!(drawing.parts().last().unwrap().id.as_str(), "end");
}

/// `NDG-030`: what is no tree is refused.
#[test]
fn ndg_030_proofs_with_faults_are_refused() {
    let step = |id: &str, from: &[&str]| ProofStep::new(id, id).from(from.iter().copied());
    let chain = |count: usize| -> Vec<ProofStep> {
        let above = |n: usize| (n + 1 < count).then(|| (n + 1).to_string());
        let step = |n: usize| ProofStep::new(n.to_string(), "").from(above(n));
        (0..count).map(step).collect()
    };
    let refused = [
        (vec![step("a", &[]), step("a", &[])], "duplicate_id"),
        (vec![step("a", &["b"])], "unknown_id"),
        (vec![step("a", &[]), step("b", &[])], "invalid_domain"),
        (
            vec![step("a", &["b", "b"]), step("b", &[])],
            "invalid_domain",
        ),
        (vec![step("a", &["a"])], "invalid_domain"),
        (
            vec![step("a", &[]), step("b", &["c"]), step("c", &["b"])],
            "invalid_domain",
        ),
        (chain(201), "limit_exceeded"),
        (chain(2_001), "limit_exceeded"),
    ];
    for (steps, code) in refused {
        assert_eq!(Proof::new(steps).unwrap_err().code(), code);
    }
    assert!(Proof::new(chain(200)).is_ok());
}

/// `NDG-042`: the line says what kind of step it is.
#[test]
fn ndg_042_lines_of_a_proof() {
    use rune_kit_extended::model::drawing::Mark;
    let lines = |line: ProofLine| {
        let mut steps = proof();
        steps[0] = steps[0].clone().line(line);
        let drawing = sketched(&Proof::new(steps).unwrap());
        let lines = drawing.marks().iter();
        lines.filter(|m| matches!(m, Mark::Line { .. })).count()
    };
    let all = [
        ProofLine::Solid,
        ProofLine::Dashed,
        ProofLine::Double,
        ProofLine::None,
    ];
    // The axiom has a line of its own.
    assert_eq!(all.map(lines), [2, 2, 3, 1]);
}

/// Formulas are asked for: without that a name may hold amounts in dollars (`NDG-010`).
#[test]
fn ndg_010_formulas_are_asked_for() {
    use rune_kit_extended::model::drawing::Mark;
    let made = || {
        let objects = vec![DiagramObject::new("a", "$5$ and more", 0.0, 0.0)];
        CommutativeDiagram::new(objects, Vec::new()).unwrap()
    };
    let formulas = |drawing: &Drawing| {
        let marks = drawing.marks().iter();
        marks.filter(|m| matches!(m, Mark::Formula { .. })).count()
    };
    let (plain, set) = (sketched(&made()), sketched(&made().formulas()));
    assert_eq!((formulas(&plain), formulas(&set)), (0, 1));
    assert!(!plain.has_formulas_in_names() && set.has_formulas_in_names());
}

/// Each kind of particle, with and without names, and a momentum in both directions.
#[test]
fn a_feynman_diagram_says_its_particles() {
    let (mut points, mut lines) = (vec![FeynmanVertex::new("v")], Vec::new());
    for (n, particle) in Particle::ALL.into_iter().enumerate() {
        let end = format!("end-{n}");
        points.push(if n % 2 == 0 {
            FeynmanVertex::incoming(&end, "")
        } else {
            FeynmanVertex::outgoing(&end, format!("P{n}"))
        });
        let line = FeynmanLine::new(format!("line-{n}"), particle, &end, "v");
        lines.push(match n {
            0 => line.momentum("p"),
            1 => line.momentum_back("q"),
            _ => line,
        });
    }
    let drawing = sketched(&FeynmanDiagram::new(points, lines).unwrap());
    let summary = "Incoming: 7, outgoing: 6, vertices: 1, loops: 0";
    assert_eq!(drawing.summary(), summary);
    assert_eq!(detail(&drawing, "end-0"), "comes in, to Vertex 1");
    assert_eq!(detail(&drawing, "end-1"), "goes out, from Vertex 1");
    assert_eq!(
        detail(&drawing, "line-0"),
        "fermion from Incoming particle 1 to Vertex 1; momentum p toward Vertex 1"
    );
    assert_eq!(
        detail(&drawing, "line-1"),
        "Majorana fermion between P1 and Vertex 1; momentum q toward P1"
    );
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
