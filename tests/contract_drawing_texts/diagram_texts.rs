//! `diagram-texts@v1`: six kinds of drawings as text.

use rune_kit_extended::model::drawing::{
    Attribute, Cardinality, Chain, ChainBranch, ChainStep, CommutativeDiagram, Course,
    DiagramArrow, DiagramCell, DiagramObject, Entity, EntityDiagram, EntityNotation, LabelSide,
    Mindmap, NetArc, NetPlace, NetTransition, PetriNet, Proof, ProofLine, ProofStep, Relation,
    StepShape, StepState,
};
use rune_kit_extended::model::graph::{Direction, TreeItem};

use crate::common::*;

/// Names with spaces, signs and words of the notations.
const ODD: [&str; 12] = [
    "my place",
    "at",
    "->",
    "a \"quote\" in",
    "back\\slash",
    "# no remark",
    "x: y, z",
    "{.quiet}",
    "100 %% of it",
    "from",
    "[1]",
    "übermäßig 日本",
];

const NET: &str = "place ready \"Ready\" tokens 1 room 2 at 0, 0\n\
    transition go \"Go\" at 1, 0\nplace done\nready -> go : 1\ngo -> done";
const MAP: &str = "Garden\n  Spring {#spring .quiet detail=\"from March\"}\n    Tulips\n  Autumn";
const ENTITIES: &str = "erDiagram\ndirection LR\nnotation crow\nCUSTOMER[\"Client\"] {\n  \
    string name PK\n  string[] phones many\n}\nCUSTOMER ||--o{ ORDER : places";
const CHAIN: &str = "course right\na \"Start\" round done\nb \"Check\" diamond current via \"then\"\n\
    branch a -> c opposite\n  x \"Aside\"\nc \"End\" box ahead detail \"late\" series 2";
const PROOF: &str = "rain \"$r$\"\nrule \"if it rains it is wet\"\n\
    wet \"wet\" from rain, rule by \"MP\" double";
const SQUARE: &str = "A \"$A$\" pullback at 0, 0\nB at 1, 0\nC at 0, 1\nf: A -> B \"$f$\" mono left\n\
    g: A -> C dashed bend 20\nn: f => g \"$n$\"";

// --- Every notation ---

/// `DGT-001`, DJ2.2: a text gives its drawing, a wrong one the place and the cause of its first mistake.
#[test]
fn dgt001_a_text_gives_the_drawing_or_the_first_mistake() {
    assert!(!draw(&read::<PetriNet>(NET)).parts().is_empty());
    assert!(!draw(&read::<Mindmap>(MAP)).parts().is_empty());
    assert!(!draw(&read::<EntityDiagram>(ENTITIES)).parts().is_empty());
    assert!(!draw(&read::<Chain>(CHAIN)).parts().is_empty());
    assert!(!draw(&read::<Proof>(PROOF)).parts().is_empty());
    assert!(!draw(&read::<CommutativeDiagram>(SQUARE)).parts().is_empty());

    assert_refused_at::<PetriNet>("place a\nplace b sideways\nplace c upwards", "sideways");
    assert_refused_at::<Mindmap>("Garden\n  Spring\nOther\nThird", "Other");
    assert_refused_at::<EntityDiagram>("A ||--|| B : r\nC sometimes D : s\nE never F", "sometimes");
    assert_refused_at::<Chain>("a\nb pentagon\nc octagon", "pentagon");
    assert_refused_at::<Proof>("a\nb from a, missing\n", "missing");
    assert_refused_at::<CommutativeDiagram>("A\nB\nA -> nowhere\nB -> beyond", "nowhere");
}

/// `DGT-001`, `Reliability`: 0 broken texts stop the application.
#[test]
fn dgt001_no_broken_text_stops_the_program() {
    assert_survives::<PetriNet>(NET);
    assert_survives::<Mindmap>(MAP);
    assert_survives::<EntityDiagram>(ENTITIES);
    assert_survives::<Chain>(CHAIN);
    assert_survives::<Proof>(PROOF);
    assert_survives::<CommutativeDiagram>(SQUARE);
}

/// `DGT-002`: a net with odd names is read as the same one again.
#[test]
fn dgt002_a_net_is_read_again() {
    let places = ODD
        .iter()
        .map(|n| NetPlace::new(*n, format!("P {n}")).tokens(2).room(9));
    let mut places: Vec<NetPlace> = places.collect();
    places.push(NetPlace::new("plain", "plain").at(2.0, 1.0));
    places.push(NetPlace::new("empty", "empty").at(-3.0, 0.5));
    let gates = vec![
        NetTransition::new("transition", "T \"1\"").at(1.0, 1.0),
        NetTransition::new("t 2", "t 2"),
    ];
    let mut arcs: Vec<NetArc> = ODD
        .iter()
        .map(|n| NetArc::new(*n, "transition").tokens(2))
        .collect();
    arcs.push(NetArc::new("transition", "plain"));
    arcs.push(NetArc::new("plain", "t 2").blocks());
    arcs.push(NetArc::new("t 2", "at").tokens(12));
    assert_written_again(&PetriNet::new(places, gates, &arcs).unwrap());
    assert_written_again(&read::<PetriNet>(NET));
}

/// `DGT-002`: a map with odd names, second lines, quiet concepts and equal names is read again.
#[test]
fn dgt002_a_map_is_read_again() {
    let mut items = vec![TreeItem::new("root", "The \"middle\" - of {it}")];
    for (at, name) in ODD.iter().enumerate() {
        let item = TreeItem::new(format!("c{at}"), *name).below("root");
        items.push(item.detail(format!("more \"{name}\"")));
        items.push(TreeItem::new(format!("d{at}"), "twice").below(format!("c{at}")));
    }
    items.push(TreeItem::new("list", "- a dash").below("c1"));
    items.push(TreeItem::new("soft", "Donau\u{ad}dampfer").below("c2"));
    let map = Mindmap::new(items).unwrap().quiet("c3").quiet("d4");
    assert_written_again(&map);
    let again = read::<Mindmap>(&map.write());
    for item in map.concepts().items() {
        let at = again.concepts().position(item.id());
        let other = &again.concepts().items()[at.unwrap_or_else(|| panic!("{item:?}"))];
        assert_eq!(
            (item.name(), item.second_line()),
            (other.name(), other.second_line())
        );
        assert_eq!(item.parent(), other.parent());
    }
}

/// `DGT-002`: entities and relations with everything that they can have are read again.
#[test]
fn dgt002_entities_are_read_again() {
    for notation in [EntityNotation::Chen, EntityNotation::CrowsFoot] {
        for direction in [Direction::Right, Direction::Down] {
            let mut entities: Vec<Entity> = ODD
                .iter()
                .map(|n| Entity::new(*n, format!("{n}!")).weak())
                .collect();
            let plain = Entity::new("A", "A")
                .with(Attribute::new("id").of("int").key())
                .with(Attribute::new("owner").of("numeric(10,2)").foreign())
                .with(Attribute::new("many").of("string").many())
                .with(Attribute::new("PK").derived())
                .with(Attribute::new("two words"));
            entities.push(plain);
            let relations = vec![
                Relation::new("r1", "places")
                    .end("A", Cardinality::One)
                    .role("boss \"1\"")
                    .end("at", Cardinality::ZeroOrMore)
                    .identifying(),
                Relation::new("r 2", "three of them")
                    .end("A", Cardinality::ZeroOrOne)
                    .end("->", Cardinality::OneOrMore)
                    .end("my place", Cardinality::One)
                    .role("third")
                    .with(Attribute::new("since").of("date")),
                Relation::new("r3", "r3")
                    .end("A", Cardinality::One)
                    .end("A", Cardinality::One),
            ];
            let diagram = EntityDiagram::new(entities, relations).unwrap();
            assert_written_again(&diagram.notation(notation).direction(direction));
        }
    }
}

/// `DGT-002`: a chain in each course, with each shape and state, is read again.
#[test]
fn dgt002_chains_are_read_again() {
    let shapes = [
        StepShape::Box,
        StepShape::Round,
        StepShape::Diamond,
        StepShape::Hexagon,
        StepShape::Cylinder,
        StepShape::Document,
        StepShape::Signal,
        StepShape::Arrow,
    ];
    let states = [StepState::Done, StepState::Current, StepState::Ahead];
    let steps = || -> Vec<ChainStep> {
        ODD.iter()
            .enumerate()
            .map(|(at, name)| {
                let step = ChainStep::new(*name, format!("S {name}")).shape(shapes[at % 8]);
                let step = step.state(states[at % 3]).series(at % 4);
                step.via(format!("by {name}"))
                    .detail(format!("d \"{name}\""))
            })
            .collect()
    };
    for course in [Course::Rows(3), Course::Circle] {
        assert_written_again(&Chain::new(course, steps(), Vec::new()).unwrap());
    }
    for direction in [Direction::Right, Direction::Down] {
        let branches = vec![
            ChainBranch::new(
                "at",
                vec![ChainStep::new("branch", "branch"), ChainStep::new("y", "Y")],
            )
            .into("from")
            .other_side(),
            ChainBranch::new("my place", vec![ChainStep::new("course", "way out")]),
        ];
        assert_written_again(&Chain::new(Course::Line(direction), steps(), branches).unwrap());
    }
}

/// `DGT-002`, `DGT-004`: proofs and commutative diagrams with formulas and odd names are read again.
#[test]
fn dgt002_proofs_and_diagrams_are_read_again() {
    let lines = [
        ProofLine::Solid,
        ProofLine::Double,
        ProofLine::Dashed,
        ProofLine::None,
    ];
    let mut steps: Vec<ProofStep> = ODD
        .iter()
        .enumerate()
        .map(|(at, name)| {
            let step = ProofStep::new(
                *name,
                format!("{name} and $\\frac{{a}}{{\\text{{\"b\"}}}}$"),
            );
            step.rule(format!("R$_{at}$")).line(lines[at % 4])
        })
        .collect();
    steps.push(ProofStep::new("end", "end").from(ODD).rule("all"));
    assert_written_again(&Proof::new(steps).unwrap().formulas());

    let sides = [
        LabelSide::Auto,
        LabelSide::Left,
        LabelSide::Right,
        LabelSide::On,
    ];
    let objects = (0_u8..).zip(ODD).map(|(at, name)| {
        let object =
            DiagramObject::new(name, format!("$\\mathbb{{Z}}$ {name}"), f32::from(at), 1.5);
        if at % 2 == 0 {
            object.pullback()
        } else {
            object.pushout()
        }
    });
    let arrows = ODD.windows(2).enumerate().map(|(at, ends)| {
        let arrow = DiagramArrow::new(format!("f {at}"), ends[0], ends[1]);
        let arrow = arrow.label(format!("$f_{at}$")).side(sides[at % 4]);
        match at {
            0 => arrow.mono().dashed(),
            1 => arrow.inclusion().epi(),
            2 => arrow.maps_to().over(),
            3 => arrow.equal(),
            4 => arrow.iso().bend(30.0),
            _ => arrow.bend(-12.5),
        }
    });
    let diagram = CommutativeDiagram::new(objects.collect(), arrows.collect()).unwrap();
    let cell = DiagramCell::new("the cell", "f 0", "f 1")
        .label("$\\eta$")
        .side(LabelSide::On);
    assert_written_again(&diagram.cells(vec![cell]).unwrap().formulas());
}

/// `DGT-003`: names with spaces, signs or words of the notation stand in quotes, with backslashes before
/// quotes and backslashes.
#[test]
fn dgt003_odd_names_stand_in_quotes() {
    let net = read::<PetriNet>(
        r#"transition "a \"b\" \\ c"
place "my place" tokens 3
place "place" tokens 4"#,
    );
    assert_eq!(net.transitions()[0].id().as_str(), r#"a "b" \ c"#);
    assert_eq!(net.tokens(&id("my place")), Some(3));
    assert_eq!(net.tokens(&id("place")), Some(4));
    assert!(PetriNet::parse("place my place").is_err());

    let written = PetriNet::new(
        vec![NetPlace::new("my place", "x"), NetPlace::new("place", "x")],
        vec![NetTransition::new(r#"a "b" \ c"#, "x")],
        &[],
    )
    .unwrap()
    .write();
    for name in [r#""my place""#, r#"place "place""#, r#""a \"b\" \\ c""#] {
        assert!(written.contains(name), "{name} in\n{written}");
    }

    let chain = read::<Chain>("\"two words\" \"T \\\"q\\\"\"\n\"branch\"");
    assert_eq!(chain.steps()[0].id().as_str(), "two words");
    assert_eq!(chain.steps()[0].name(), "T \"q\"");
    assert_eq!(chain.steps()[1].id().as_str(), "branch");
    let entities = read::<EntityDiagram>("\"Order line\" ||--|| \"weak\" : \"is \\\\ in\"");
    assert_eq!(entities.entities()[0].id().as_str(), "Order line");
    assert_eq!(entities.entities()[1].id().as_str(), "weak");
    assert_eq!(entities.relations()[0].name(), r"is \ in");
    let proof = read::<Proof>("\"from\" \"say \\\"so\\\"\"\nb from \"from\"");
    assert_eq!(proof.steps()[0].words(), "say \"so\"");
    let diagram = read::<CommutativeDiagram>("\"at\"\n\"X Y\"\n\"at\" -> \"X Y\"");
    assert_eq!(diagram.objects()[1].id().as_str(), "X Y");
}

/// `DGT-004`: between dollar signs a backslash stays one; a dollar sign alone has one before it.
#[test]
fn dgt004_formulas_stand_as_they_are() {
    let proof = read::<Proof>(r#"a "if $\alpha \to \beta$ then""#);
    assert_eq!(proof.steps()[0].words(), r"if $\alpha \to \beta$ then");
    let drawn = draw(&proof);
    assert!(
        formulas(&drawn)
            .iter()
            .any(|f| f.contains(r"\alpha \to \beta")),
        "{:?}",
        drawn.marks()
    );

    let diagram = read::<CommutativeDiagram>("A \"$\\mathbb{Z}$\"\nB\nA -> B \"$\\pi_1$\"");
    assert_eq!(diagram.objects()[0].name(), r"$\mathbb{Z}$");
    assert!(
        formulas(&draw(&diagram))
            .iter()
            .any(|f| f.contains(r"\pi_1"))
    );
    assert!(
        diagram.write().contains(r#""$\mathbb{Z}$""#),
        "{}",
        diagram.write()
    );

    let price = read::<Proof>(r#"a "it costs \$5""#);
    assert!(formulas(&draw(&price)).iter().all(|f| !f.contains('5')));
    assert!(price.write().contains(r"\$5"), "{}", price.write());
    assert_written_again(&price);
}

/// `DGT-005`: empty lines and remarks change nothing; `%%` begins one in entities, `#` in a map only a line.
#[test]
fn dgt005_empty_lines_and_remarks_say_nothing() {
    fn same<N: Notation>(plain: &str, with: &str) {
        assert_same(&read::<N>(plain), &read::<N>(with), with);
    }
    same::<PetriNet>(
        "place a\ntransition t",
        "\n# one\nplace a # two\n\n   \ntransition t #three\n",
    );
    same::<Mindmap>("Root\n  A\n  B", "# one\nRoot\n\n  A\n# two\n\n  B\n");
    same::<EntityDiagram>(
        "A ||--|| B : r",
        "%% one\nA ||--|| B : r %% two\n\n# three\n",
    );
    same::<Chain>("a\nb", "# one\n\na # two\n\nb\n# three");
    same::<Proof>("a\nb from a", "\n\n# one\na\n# two\nb from a # three");
    same::<CommutativeDiagram>("A\nB\nA -> B", "# one\nA\n\nB # two\nA -> B\n# three");
    let map = read::<Mindmap>("Root\n  Issue # 12");
    assert_eq!(map.concepts().items()[1].name(), "Issue # 12");
}

// --- Limits ---

fn lines(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).map(|at| line(at) + "\n").collect()
}

fn assert_most<N: Notation>(most: usize, text: impl Fn(usize) -> String) {
    read::<N>(&text(most));
    assert!(N::read(&text(most + 1)).is_err(), "{} is read", most + 1);
}

/// `DGT-006`: a text above 200,000 bytes is refused in each notation, one of that length is read.
#[test]
fn dgt006_a_text_has_a_longest_length() {
    assert_length_ends::<PetriNet>(NET);
    assert_length_ends::<Mindmap>(MAP);
    assert_length_ends::<EntityDiagram>(ENTITIES);
    assert_length_ends::<Chain>(CHAIN);
    assert_length_ends::<Proof>(PROOF);
    assert_length_ends::<CommutativeDiagram>(SQUARE);
}

/// `DGT-006`: more parts than `drawings`, `mind-map` and `relations-and-chains` allow are refused.
#[test]
fn dgt006_nets_maps_entities_and_chains_have_most_parts() {
    assert_most::<PetriNet>(500, |n| lines(n, |at| format!("place p{at}")));
    assert_most::<PetriNet>(5_000, |n| {
        let arcs = lines(n, |at| format!("p{} -> t{}", at % 90, at / 90));
        lines(90, |at| format!("place p{at}"))
            + &lines(60, |at| format!("transition t{at}"))
            + &arcs
    });
    assert_most::<Mindmap>(500, |n| {
        "Root\n".to_owned() + &lines(n - 1, |at| format!("  c{at}"))
    });
    assert_most::<EntityDiagram>(200, |n| lines(n, |at| format!("E{at}")));
    assert_most::<EntityDiagram>(400, |n| {
        lines(n, |at| {
            format!("E{} ||--|| E{} : r{at}", at % 20, at / 20 % 20)
        })
    });
    assert_most::<EntityDiagram>(40, |n| {
        format!("E {{\n{}}}", lines(n, |at| format!("  int a{at}")))
    });
    assert_most::<Chain>(500, |n| lines(n, |at| format!("s{at}")));
    assert_most::<Chain>(100, |n| {
        "s\nt\n".to_owned() + &lines(n, |at| format!("branch s\n  b{at}"))
    });
}

/// `DGT-006`: more statements, levels, objects, arrows or columns than `notation-diagrams` allows are refused.
#[test]
fn dgt006_proofs_and_diagrams_have_most_parts() {
    // One conclusion from all others.
    assert_most::<Proof>(2_000, |n| {
        let names: Vec<String> = (1..n).map(|at| format!("s{at}")).collect();
        lines(n - 1, |at| format!("s{}", at + 1)) + "end from " + &names.join(", ")
    });
    // Each from the one before. The contract does not say whether the first level counts, so one between
    // is left out.
    let tower =
        |n: usize| "s0\n".to_owned() + &lines(n - 1, |at| format!("s{} from s{at}", at + 1));
    read::<Proof>(&tower(200));
    assert!(Proof::parse(&tower(202)).is_err());

    assert_most::<CommutativeDiagram>(200, |n| {
        lines(n, |at| format!("O{at} at {}, {}", at % 20, at / 20))
    });
    assert_most::<CommutativeDiagram>(500, |n| {
        lines(30, |at| format!("O{at} at {at}, 0"))
            + &lines(n, |at| format!("a{at}: O{} -> O{}", at % 30, at / 30))
    });
    for (place, good) in [
        ("100, 0", true),
        ("0, 100", true),
        ("101, 0", false),
        ("0, 101", false),
    ] {
        let text = format!("A at 0, 0\nB at {place}");
        assert_eq!(CommutativeDiagram::parse(&text).is_ok(), good, "{text}");
    }
}

/// `DGT-002`, `[refused]`: only what the catalog names has a text that is refused: no part, no name, a place
/// beyond 1,000 in a net.
#[test]
fn dgt002_drawings_without_a_text_are_refused() {
    assert!(PetriNet::parse("").is_err());
    assert!(Mindmap::parse("# only a remark").is_err());
    assert!(EntityDiagram::parse("erDiagram").is_err());
    assert!(Chain::parse("course down").is_err());
    assert!(Proof::parse("\n\n").is_err());
    assert!(CommutativeDiagram::parse(" ").is_err());
    read::<PetriNet>("place a at 1000, -1000");
    assert!(PetriNet::parse("place a at 1001, 0").is_err());
    assert!(PetriNet::parse("place a at 0, -1001").is_err());
    assert!(PetriNet::parse("place \"\"").is_err());
}

// --- Aid ---

/// `DGT-010`: in nets, chains and proofs the list has the words that are not in the line, and the parts that fit.
#[test]
fn dgt010_words_and_names_that_fit_are_offered() {
    let net = "place ready\nplace done\ntransition go\n";
    assert_offers::<PetriNet>(net, &["place", "transition"], &["tokens"]);
    assert_offers::<PetriNet>(
        &format!("{net}place more "),
        &["tokens", "room", "at"],
        &["go"],
    );
    assert_offers::<PetriNet>(
        &format!("{net}place more tokens 2 "),
        &["room", "at"],
        &["tokens"],
    );
    assert_offers::<PetriNet>(&format!("{net}ready -> "), &["go"], &["ready", "done"]);
    assert_offers::<PetriNet>(&format!("{net}go -> "), &["ready", "done"], &["go"]);

    let chain = "first\nsecond\n";
    let words = [
        "round", "diamond", "hexagon", "cylinder", "document", "signal", "arrow", "done",
        "current", "ahead", "via", "detail", "series",
    ];
    assert_offers::<Chain>(&format!("{chain}third "), &words, &[]);
    assert_offers::<Chain>(&format!("{chain}third done "), &["round", "via"], &["done"]);
    assert_offers::<Chain>(&format!("{chain}branch "), &["first", "second"], &["round"]);
    assert_offers::<Chain>("course ", &["right", "down", "circle", "rows"], &[]);

    let proof = "rain\nwind\n";
    assert_offers::<Proof>(
        &format!("{proof}storm "),
        &["from", "by", "double", "dashed", "bare"],
        &[],
    );
    assert_offers::<Proof>(
        &format!("{proof}storm from "),
        &["rain", "wind"],
        &["double"],
    );
    assert_offers::<Proof>(&format!("{proof}storm from rain, "), &["wind"], &["rain"]);
}

/// `DGT-010`: the same in maps, entities and commutative diagrams.
#[test]
fn dgt010_words_and_names_in_maps_entities_and_diagrams() {
    let all = Mindmap::suggest("Root\n  Leaf {", 13, &english);
    for word in [".quiet", "detail"] {
        assert!(
            all.iter().any(|o| o.insert.contains(word)),
            "{word} in {all:#?}"
        );
    }
    let all = Mindmap::suggest("Root\n  Leaf {.quiet ", 20, &english);
    assert!(all.iter().any(|o| o.insert.contains("detail")), "{all:#?}");
    assert!(all.iter().all(|o| !o.insert.contains(".quiet")), "{all:#?}");

    let tables = "CUSTOMER\nORDER\n";
    assert_offers::<EntityDiagram>(
        &format!("{tables}CUSTOMER ||--o{{ "),
        &["CUSTOMER", "ORDER"],
        &[],
    );
    assert_offers::<EntityDiagram>("direction ", &["LR", "TB"], &["BT", "RL"]);
    assert_offers::<EntityDiagram>("notation ", &["chen", "crow"], &[]);
    assert_offers::<EntityDiagram>("A {\n  string name ", &["PK", "FK", "many", "derived"], &[]);
    assert_offers::<EntityDiagram>("A {\n  string name PK ", &["FK", "many"], &["PK"]);

    let square = "A\nB\nf: A -> B\ng: A -> B\n";
    assert_offers::<CommutativeDiagram>(
        &format!("{square}C "),
        &["at", "pullback", "pushout"],
        &[],
    );
    assert_offers::<CommutativeDiagram>(&format!("{square}A -> "), &["A", "B"], &["f", "g"]);
    assert_offers::<CommutativeDiagram>(&format!("{square}f => "), &["g"], &["A", "B"]);
    let words = [
        "mono",
        "inclusion",
        "maps",
        "equal",
        "epi",
        "iso",
        "dashed",
        "over",
        "bend",
    ];
    assert_offers::<CommutativeDiagram>(&format!("{square}A -> B "), &words, &[]);
    assert_offers::<CommutativeDiagram>(&format!("{square}A -> B dashed "), &["bend"], &["dashed"]);
}

/// `DGT-011`: each option can stand where it is offered.
#[test]
fn dgt011_no_option_is_a_mistake() {
    assert_options_can_stand::<PetriNet>(NET);
    assert_options_can_stand::<Mindmap>(MAP);
    assert_options_can_stand::<EntityDiagram>(ENTITIES);
    assert_options_can_stand::<Chain>(CHAIN);
    assert_options_can_stand::<Proof>(PROOF);
    assert_options_can_stand::<CommutativeDiagram>(SQUARE);
}

/// `DGT-011`: each line of the help can be read, where the names of its other lines are there; each form of
/// the notation has an example (quality: learnability).
#[test]
fn dgt011_each_line_of_the_help_can_be_read() {
    assert_help_is_readable::<PetriNet>(3, &["place @", "transition @"], &[]);
    assert_help_is_readable::<Mindmap>(2, &[], &["Root\n "]);
    assert_help_is_readable::<EntityDiagram>(4, &["@"], &["A"]);
    assert_help_is_readable::<Chain>(3, &["@"], &["a\nb"]);
    assert_help_is_readable::<Proof>(2, &["@"], &[]);
    assert_help_is_readable::<CommutativeDiagram>(
        3,
        &["@", "@: zza -> zzb"],
        &["A\nB\nf: A -> B\ng: A -> B"],
    );
    for word in ["place", "transition", "->", "tokens", "blocks"] {
        assert!(help_shows::<PetriNet>(word), "{word}");
    }
    for word in ["{", ".quiet", "detail"] {
        assert!(help_shows::<Mindmap>(word), "{word}");
    }
    for word in [
        "direction",
        "notation",
        "weak",
        "||--o{",
        "PK",
        "many",
        "derived",
    ] {
        assert!(help_shows::<EntityDiagram>(word), "{word}");
    }
    for word in ["course", "branch", "via", "detail"] {
        assert!(help_shows::<Chain>(word), "{word}");
    }
    for word in ["from", "by"] {
        assert!(help_shows::<Proof>(word), "{word}");
    }
    for word in ["at", "->", "=>", "pullback"] {
        assert!(help_shows::<CommutativeDiagram>(word), "{word}");
    }
}

/// `DGT-012`: the words of options, help and mistakes go through the function, and all are there in German.
#[test]
fn dgt012_every_word_is_there_in_german() {
    assert_all_german::<PetriNet>(
        NET,
        &[
            "",
            "place",
            "place a a",
            "place a\nplace a",
            "a -> b",
            "place a tokens x",
            "place a at 1",
            "place a\nplace b\na -> b",
            "place a room 1 tokens 2",
            "place \"a",
            "place a at 5000, 0",
            "place a\ntransition t\nt -> a blocks",
        ],
    );
    assert_all_german::<Mindmap>(
        MAP,
        &[
            "",
            "A\nB",
            "A {",
            "A {.loud}",
            "A {#a}\n  B {#a}",
            "A {detail=}",
        ],
    );
    assert_all_german::<EntityDiagram>(
        ENTITIES,
        &[
            "",
            "direction BT",
            "notation x",
            "A {",
            "A ||--",
            "A ||--|| B",
            "A one to many B",
            "classDef x",
            "---\ntitle: x\n---",
            "A { int a }",
            "A {\n numeric(10,2) a\n}",
            "A[\"x\"",
        ],
    );
    assert_all_german::<Chain>(
        CHAIN,
        &[
            "",
            "a\na",
            "a pentagon",
            "course up",
            "course rows x",
            "branch a",
            "a\nbranch b\n  c",
            "a\nbranch a",
            "a via",
            "a series x",
        ],
    );
    assert_all_german::<Proof>(
        PROOF,
        &[
            "",
            "a\nb",
            "a\na",
            "a from b",
            "a from b\nb from a",
            "a by",
            "a from",
        ],
    );
    assert_all_german::<CommutativeDiagram>(
        SQUARE,
        &[
            "",
            "A\nA",
            "A -> B",
            "A at 1",
            "A at 200, 0",
            "A\nB\nA -> B bend x",
            "A\nA -> A wavy",
            "A => B",
        ],
    );
}

/// `DGT-013`: above `MOST_AIDED` nothing is offered.
#[test]
fn dgt013_long_texts_have_no_options() {
    assert_aid_ends::<PetriNet>("place a ");
    assert_aid_ends::<EntityDiagram>("direction ");
    assert_aid_ends::<Chain>("a\nb ");
    assert_aid_ends::<Proof>("a\nb from ");
    assert_aid_ends::<CommutativeDiagram>("A\nB\nA -> B ");
    assert_aid_ends::<Mindmap>("Root\n  Leaf {");
}

// --- Petri nets ---

/// `DGT-020`, `[notation].petri_net`: tokens, room and weights count, and an arc joins a place and a transition.
#[test]
fn dgt020_a_net_has_places_transitions_and_arcs() {
    let text = "place in tokens 3\nplace out \"Results\" room 1\ntransition work \"Work\"\n\
        in -> work : 2\nwork -> out";
    let mut net = read::<PetriNet>(text);
    assert_eq!(net.tokens(&id("in")), Some(3));
    assert_eq!(net.transitions()[0].name(), "Work");
    assert!(net.enabled().any(|t| *t == id("work")));
    assert!(net.fire(&id("work")));
    assert_eq!(
        (net.tokens(&id("in")), net.tokens(&id("out"))),
        (Some(1), Some(1))
    );
    assert!(!net.fire(&id("work")));
    assert_eq!(part(&draw(&net), "out").name, "Results");
    assert_refused_at::<PetriNet>("place a\nplace target\na -> target", "target");
    assert_refused_at::<PetriNet>("transition t\ntransition target\nt -> target", "target");
    assert!(PetriNet::parse("place a place b").is_err());
    assert!(PetriNet::parse("place a tokens 2 room 1").is_err());
}

/// `DGT-020`: `blocks` stands only on the way from a place to a transition, which then needs it to be empty.
#[test]
fn dgt020_only_an_arc_to_a_transition_blocks() {
    let text = |tokens: u32| {
        format!(
            "place stop tokens {tokens}\nplace p tokens 1\ntransition t\np -> t\nstop -> t blocks"
        )
    };
    assert_eq!(read::<PetriNet>(&text(0)).enabled().count(), 1);
    assert_eq!(read::<PetriNet>(&text(1)).enabled().count(), 0);
    assert!(PetriNet::parse("place p\ntransition t\nt -> p blocks").is_err());
}

/// `DGT-021`, `EDB-023`: parts without a place stand in one row below those that have one, which stay.
#[test]
fn dgt021_parts_without_a_place_stand_in_a_row_below() {
    fn below(
        drawing: &rune_kit_extended::model::drawing::Drawing,
        placed: [&str; 2],
        new: [&str; 2],
    ) {
        let [first, second] = new.map(|name| middle(drawing, name));
        assert!(near(first[1], second[1]), "{first:?} {second:?}");
        assert!(!near(first[0], second[0]));
        for name in placed {
            assert!(
                middle(drawing, name)[1] < first[1] - 8.0,
                "{name} is not above"
            );
        }
    }
    let net = "place a at 0, 0\ntransition t at 2, 1";
    let more = draw(&read::<PetriNet>(&format!("{net}\nplace b\ntransition u")));
    below(&more, ["a", "t"], ["b", "u"]);
    let before = draw(&read::<PetriNet>(net));
    let apart = |d, one, two| {
        let (one, two) = (middle(d, one), middle(d, two));
        [two[0] - one[0], two[1] - one[1]]
    };
    let (one, two) = (apart(&before, "a", "t"), apart(&more, "a", "t"));
    assert!(
        near(one[0], two[0]) && near(one[1], two[1]),
        "{one:?} {two:?}"
    );
    let square = "A at 0, 0\nB at 1, 2\nC\nD";
    below(
        &draw(&read::<CommutativeDiagram>(square)),
        ["A", "B"],
        ["C", "D"],
    );
}

// --- Mind maps ---

fn parent_of(map: &Mindmap, name: &str) -> Option<String> {
    let all = map.concepts();
    let item = all.items().iter().find(|i| i.name() == name);
    let parent = item.unwrap_or_else(|| panic!("{name} in {all:?}")).parent();
    parent.map(|id| id.as_str().to_owned())
}

/// `DGT-030`, DJ1.1: a line hangs on the nearest one above that is less deep, however deep that is.
#[test]
fn dgt030_depth_says_where_a_concept_hangs() {
    let map = read::<Mindmap>(
        "Root\n          A\n   B\n       C\n         D\n     E\n   - F\n   * G\n   + H",
    );
    let parents = [
        ("A", "Root"),
        ("B", "Root"),
        ("C", "B"),
        ("D", "C"),
        ("E", "B"),
        ("F", "Root"),
        ("G", "Root"),
        ("H", "Root"),
    ];
    for (name, parent) in parents {
        assert_eq!(parent_of(&map, name).as_deref(), Some(parent), "{name}");
    }
    assert_eq!(parent_of(&map, "Root"), None);
    assert_eq!(
        parent_of(&read("    Root\n      A"), "A").as_deref(),
        Some("Root")
    );
    assert_refused_at::<Mindmap>("Root\n  A\nSecond", "Second");
    assert_refused_at::<Mindmap>("  Root\n    A\nLess", "Less");
}

/// `DGT-030`, `[notation].mind_map`: what stands in braces, and a word that may be broken.
#[test]
fn dgt030_braces_give_look_and_second_line() {
    let map = read::<Mindmap>(
        "Root\n  Two words {#two .quiet detail=\"from \\\"May\\\"\"}\n  Donau\\-dampfer",
    );
    let item = &map.concepts().items()[1];
    assert_eq!((item.id().as_str(), item.name()), ("two", "Two words"));
    assert_eq!(item.second_line(), Some("from \"May\""));
    let built = Mindmap::new(vec![
        TreeItem::new("Root", "Root"),
        TreeItem::new("two", "Two words")
            .below("Root")
            .detail("from \"May\""),
        TreeItem::new("d", "Donau\u{ad}dampfer").below("Root"),
    ]);
    let built = built.unwrap().quiet("two");
    assert_eq!(draw(&map).marks(), draw(&built).marks());
}

/// `DGT-031`: the identity is the name, a name with a number if it is there already, or the given one.
#[test]
fn dgt031_the_name_is_the_identity() {
    let map =
        read::<Mindmap>("Root\n  Ideas\n  Plans\n    Ideas\n    Ideas\n  More {id=\"an id\"}");
    let ids: Vec<&str> = map
        .concepts()
        .items()
        .iter()
        .map(|i| i.id().as_str())
        .collect();
    assert_eq!(ids[..3], ["Root", "Ideas", "Plans"]);
    for other in &ids[3..5] {
        let number = other
            .strip_prefix("Ideas")
            .unwrap_or_else(|| panic!("{ids:?}"));
        assert!(number.chars().any(|c| c.is_ascii_digit()), "{ids:?}");
    }
    assert_ne!(ids[3], ids[4]);
    assert_eq!(ids[5], "an id");
}

// --- Entities ---

/// `DGT-040`: entities, attributes, keys and types of Mermaid mean the same here.
#[test]
fn dgt040_entities_of_mermaid_are_read() {
    let text = "erDiagram\n  %% from a project\n  CUSTOMER[\"The client\"] {\n    string name PK\n    \
        int age\n    string[] tags FK, UK \"a remark\"\n  }\n  CUSTOMER ||--o{ ORDER : places\n  \
        ORDER }|..|{ ITEM : \"is made of\"";
    let diagram = read::<EntityDiagram>(text);
    let names: Vec<(&str, &str)> = diagram
        .entities()
        .iter()
        .map(|e| (e.id().as_str(), e.name()))
        .collect();
    assert_eq!(
        names,
        [
            ("CUSTOMER", "The client"),
            ("ORDER", "ORDER"),
            ("ITEM", "ITEM")
        ]
    );
    let of = diagram.entities()[0].attributes();
    let all: Vec<_> = of
        .iter()
        .map(|a| (a.kind(), a.name(), a.is_key(), a.is_foreign()))
        .collect();
    assert_eq!(
        all,
        [
            (Some("string"), "name", true, false),
            (Some("int"), "age", false, false),
            (Some("string[]"), "tags", false, true),
        ]
    );
    let [places, made] = diagram.relations() else {
        panic!("{diagram:?}")
    };
    assert_eq!((places.name(), made.name()), ("places", "is made of"));
    assert!(places.is_identifying() && !made.is_identifying());
    let without = text.replace(", UK \"a remark\"", "");
    assert_same(&diagram, &read::<EntityDiagram>(&without), &without);
    assert!(!diagram.write().contains("UK") && !diagram.write().contains("a remark"));
}

/// `DGT-040`: the eight signs say how many, on the left and on the right.
#[test]
fn dgt040_eight_signs_say_how_many() {
    use Cardinality::{One, OneOrMore, ZeroOrMore, ZeroOrOne};
    let left = [
        ("|o", ZeroOrOne),
        ("||", One),
        ("}o", ZeroOrMore),
        ("}|", OneOrMore),
    ];
    let right = [
        ("o|", ZeroOrOne),
        ("||", One),
        ("o{", ZeroOrMore),
        ("|{", OneOrMore),
    ];
    for (from, one) in left {
        for (to, other) in right {
            for line in ["--", ".."] {
                let diagram = read::<EntityDiagram>(&format!("A {from}{line}{to} B : r"));
                let ends = diagram.relations()[0].ends();
                assert_eq!(
                    (ends[0].entity().as_str(), ends[1].entity().as_str()),
                    ("A", "B")
                );
                assert_eq!(
                    (ends[0].count(), ends[1].count()),
                    (one, other),
                    "{from}{line}{to}"
                );
                assert_eq!(diagram.relations()[0].is_identifying(), line == "--");
            }
        }
    }
}

/// `DGT-040`: `LR` leads to the right, `TB` down, and without a direction it is `LR`, as `[mermaid].other` says.
#[test]
fn dgt040_the_direction_is_read() {
    let places = |text: &str| {
        let drawn = draw(&read::<EntityDiagram>(text));
        (middle(&drawn, "A"), middle(&drawn, "B"))
    };
    for text in ["A ||--|| B : r", "direction LR\nA ||--|| B : r"] {
        let (a, b) = places(text);
        assert!(b[0] - a[0] > (b[1] - a[1]).abs(), "{text}: {a:?} {b:?}");
    }
    let (a, b) = places("direction TB\nA ||--|| B : r");
    assert!(b[1] - a[1] > (b[0] - a[0]).abs(), "{a:?} {b:?}");
}

/// `DGT-040`, `[mermaid].refused`: what the drawing has no place for is refused where it stands.
#[test]
fn dgt040_the_rest_of_mermaid_is_refused() {
    let rel = "A ||--|| B : r\n";
    for wrong in [
        "direction BT",
        "direction RL",
        "classDef red fill:#f00",
        "class A red",
        "style A fill:#f00",
    ] {
        assert_refused_at::<EntityDiagram>(&format!("{rel}{wrong}"), wrong);
    }
    assert_refused_at::<EntityDiagram>(&format!("{rel}C one to many D : s"), "C one to many D");
    assert_refused_at::<EntityDiagram>("---\ntitle: Shop\n---\nerDiagram", "---\ntitle: Shop");
    assert!(EntityDiagram::parse("A { int a  int b }").is_err());
    assert_refused_at::<EntityDiagram>("A {\n  numeric(10,2) price\n}", "numeric(10,2) price");
    let quoted = read::<EntityDiagram>("A {\n  \"numeric(10,2)\" price\n}");
    assert_eq!(
        quoted.entities()[0].attributes()[0].kind(),
        Some("numeric(10,2)")
    );
}

/// `DGT-041`: weak entities, several values, derived ones, roles, more ends and attributes of a relation.
#[test]
fn dgt041_what_mermaid_does_not_have_has_words() {
    let text = "weak ROOM\nPERSON {\n  string phones many\n  int age derived\n  string \"many\"\n  \
        string \"derived\" PK\n}\nPERSON \"boss\" ||--o{ \"staff\" PERSON : leads\n\
        PERSON ||--o{ ROOM, |{ DAY : books {\n  date since\n}";
    let diagram = read::<EntityDiagram>(text);
    let entity = |name: &str| {
        diagram
            .entities()
            .iter()
            .find(|e| e.id().as_str() == name)
            .unwrap()
    };
    assert!(entity("ROOM").is_weak() && !entity("PERSON").is_weak());
    let all: Vec<_> = entity("PERSON")
        .attributes()
        .iter()
        .map(|a| (a.name(), a.is_many(), a.is_derived(), a.is_key()))
        .collect();
    assert_eq!(
        all,
        [
            ("phones", true, false, false),
            ("age", false, true, false),
            ("many", false, false, false),
            ("derived", false, false, true),
        ]
    );
    let ends = diagram.relations()[0].ends();
    assert_eq!(
        (ends[0].role(), ends[1].role()),
        (Some("boss"), Some("staff"))
    );
    let books = &diagram.relations()[1];
    let ends: Vec<_> = books
        .ends()
        .iter()
        .map(|e| (e.entity().as_str(), e.count()))
        .collect();
    assert_eq!(
        ends,
        [
            ("PERSON", Cardinality::One),
            ("ROOM", Cardinality::ZeroOrMore),
            ("DAY", Cardinality::OneOrMore),
        ]
    );
    assert_eq!(books.attributes()[0].name(), "since");
}

/// `DGT-041`: `notation` chooses between both ways of drawing; without it the feet of a crow are drawn.
#[test]
fn dgt041_the_notation_is_chosen() {
    let text = "A ||--o{ B : r";
    let plain = read::<EntityDiagram>(text);
    let crow = read::<EntityDiagram>(&format!("notation crow\n{text}"));
    let chen = read::<EntityDiagram>(&format!("notation chen\n{text}"));
    assert_eq!(draw(&plain).marks(), draw(&crow).marks());
    assert_eq!(
        draw(&chen).marks(),
        draw(&plain.clone().notation(EntityNotation::Chen)).marks()
    );
    assert_ne!(draw(&chen).marks(), draw(&crow).marks());
}

// --- Chains ---

/// `DGT-050`: each line is one step, in this order, with its look.
#[test]
fn dgt050_a_chain_has_one_step_on_each_line() {
    let chain = read::<Chain>(
        "course down\na \"Start\" round done\nb\nc \"End\" cylinder via \"ok\" series 2 detail \"d\"",
    );
    let ids: Vec<(&str, &str)> = chain
        .steps()
        .iter()
        .map(|s| (s.id().as_str(), s.name()))
        .collect();
    assert_eq!(ids, [("a", "Start"), ("b", "b"), ("c", "End")]);
    assert_eq!(chain.course(), Course::Line(Direction::Down));
    let built = Chain::new(
        Course::Line(Direction::Down),
        vec![
            ChainStep::new("a", "Start")
                .shape(StepShape::Round)
                .state(StepState::Done),
            ChainStep::new("b", "b"),
            ChainStep::new("c", "End")
                .shape(StepShape::Cylinder)
                .via("ok")
                .series(2)
                .detail("d"),
        ],
        Vec::new(),
    );
    assert_same(&chain, &built.unwrap(), "the builder");
    assert_eq!(read::<Chain>("a\nb").course(), Course::default());
    assert_eq!(
        read::<Chain>("course circle\na\nb").course(),
        Course::Circle
    );
    assert_eq!(
        read::<Chain>("course rows 2\na\nb").course(),
        Course::Rows(2)
    );
}

/// `DGT-050`: the steps below a line for a branch belong to it.
#[test]
fn dgt050_steps_below_a_branch_belong_to_it() {
    let chain = read::<Chain>("a\nb\nbranch a -> c opposite\n  x\n  y\nc\nbranch b\n  z");
    let step = |name: &str| ChainStep::new(name, name);
    let built = Chain::new(
        Course::default(),
        vec![step("a"), step("b"), step("c")],
        vec![
            ChainBranch::new("a", vec![step("x"), step("y")])
                .into("c")
                .other_side(),
            ChainBranch::new("b", vec![step("z")]),
        ],
    );
    assert_same(&chain, &built.unwrap(), "the builder");
}

// --- Proofs and commutative diagrams ---

/// `DGT-060`, DJ2: statements stand in any order; a circle is refused.
#[test]
fn dgt060_a_proof_has_statements_in_any_order() {
    let forward =
        read::<Proof>("a \"A\"\nb \"B\"\nc \"C\" from a, b by \"MP\" double\nd from c dashed");
    assert_eq!(forward.conclusion().unwrap().id().as_str(), "d");
    let built = Proof::new(vec![
        ProofStep::new("a", "A"),
        ProofStep::new("b", "B"),
        ProofStep::new("c", "C")
            .from(["a", "b"])
            .rule("MP")
            .line(ProofLine::Double),
        ProofStep::new("d", "d").from(["c"]).line(ProofLine::Dashed),
    ]);
    assert_same(&forward, &built.unwrap().formulas(), "the builder");
    let back =
        read::<Proof>("d from c dashed\nc \"C\" from a, b by \"MP\" double\nb \"B\"\na \"A\"");
    assert_eq!(draw(&back).marks().len(), draw(&forward).marks().len());
    assert_eq!(back.conclusion().unwrap().id().as_str(), "d");
    let circle = Proof::parse("a from c\nb from a\nc from b").unwrap_err();
    assert!(!circle.words.is_empty());
    assert!(Proof::parse("end from b\nb from c\nc from b").is_err());
}

/// `DGT-070`: objects, arrows and arrows between arrows stand on lines of their own.
#[test]
fn dgt070_a_diagram_has_objects_arrows_and_cells() {
    let diagram = read::<CommutativeDiagram>(
        "A \"X\" pullback at 0, 0\nB \"Y\" at 2, 1\nf: A -> B \"f\" mono epi bend 30 left\n\
         g: A -> B inclusion dashed bend -30 right\nh: B -> A maps over\ncell: f => g \"n\" on",
    );
    let objects = vec![
        DiagramObject::new("A", "X", 0.0, 0.0).pullback(),
        DiagramObject::new("B", "Y", 2.0, 1.0),
    ];
    let arrows = vec![
        DiagramArrow::new("f", "A", "B")
            .label("f")
            .mono()
            .epi()
            .bend(30.0)
            .side(LabelSide::Left),
        DiagramArrow::new("g", "A", "B")
            .inclusion()
            .dashed()
            .bend(-30.0)
            .side(LabelSide::Right),
        DiagramArrow::new("h", "B", "A").maps_to().over(),
    ];
    let cell = DiagramCell::new("cell", "f", "g")
        .label("n")
        .side(LabelSide::On);
    let built = CommutativeDiagram::new(objects, arrows)
        .unwrap()
        .cells(vec![cell])
        .unwrap();
    assert_same(&diagram, &built.formulas(), "the builder");
    let unnamed = read::<CommutativeDiagram>("A\nB\nA -> B\nA -> B equal");
    assert_eq!(unnamed.arrows().count(), 2);
    assert!(CommutativeDiagram::parse("A B").is_err());
}

/// `DGT-002`, `[refused]`: a bend beyond 1,000 degrees is refused.
#[test]
fn dgt002_a_bend_has_a_limit() {
    let bent = |degrees: i32| format!("A\nB\nA -> B bend {degrees}");
    for degrees in [1_000, -1_000] {
        read::<CommutativeDiagram>(&bent(degrees));
    }
    for degrees in [1_001, -1_001] {
        assert!(
            CommutativeDiagram::parse(&bent(degrees)).is_err(),
            "{degrees}"
        );
    }
}

/// `DGT-001`, `[notation]`: each word for an arrow means what its name says.
#[test]
fn dgt001_words_for_arrows_mean_what_they_say() {
    type Make = fn(DiagramArrow) -> DiagramArrow;
    let words: [(&str, Make); 8] = [
        ("mono", DiagramArrow::mono),
        ("inclusion", DiagramArrow::inclusion),
        ("maps", DiagramArrow::maps_to),
        ("equal", DiagramArrow::equal),
        ("epi", DiagramArrow::epi),
        ("iso", DiagramArrow::iso),
        ("dashed", DiagramArrow::dashed),
        ("over", DiagramArrow::over),
    ];
    for (word, make) in words {
        let objects = vec![
            DiagramObject::new("A", "A", 0.0, 0.0),
            DiagramObject::new("B", "B", 1.0, 0.0),
        ];
        let arrow = make(DiagramArrow::new("f", "A", "B").label("f"));
        let built = CommutativeDiagram::new(objects, vec![arrow])
            .unwrap()
            .formulas();
        let text = format!("A \"A\" at 0, 0\nB \"B\" at 1, 0\nf: A -> B \"f\" {word}");
        assert_same(&read::<CommutativeDiagram>(&text), &built, word);
    }
}
