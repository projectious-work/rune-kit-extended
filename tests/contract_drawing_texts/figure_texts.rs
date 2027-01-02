//! `figure-texts@v1`: circuits, logic, particles, quantum circuits, geometry and sets as text.

use rune_kit_extended::model::drawing::{
    Circuit, CircuitPart, DeviceKind, FeynmanDiagram, FeynmanLine, FeynmanVertex, Figure,
    FigureMark, FigurePoint, FigureTone, GateKind, Logic, LogicKind, LogicPart, Norm, PartKind,
    Particle, QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep, QuantumWire, SchoolAxes,
    SetItem, SetRegion, Sets, Signal, Tone, Turn, VertexLook,
};

use crate::common::*;

const CIRCUIT: &str = "symbols us\nR1 resistor 0, 0 -> 4, 0 \"R\" value \"1 k\" current \"i\" voltage \"u\" adjustable\n\
    T1 npn at 8, 4 \"T\" turned 90 good\ng ground at 0, 6\nwire 0, 0 -> 0, 6\nwire 4, 0 -> 8, 0 -> 8, 2";
const LOGIC: &str = "symbols iec\na input \"A\" 1\nb input 0\nn nand a, !b \"N\"\n\
    m block \"M\" D: n, >C: !a -> Q 1, P 0\nx output m:Q \"X\"";
const FEYNMAN: &str = "e in \"$e^-$\" at 0, 0\nv vertex dot at 1, 0\nw vertex blob \"w\" at 2, 0\nz out \"$\\mu$\" at 3, 0\n\
    e -> v fermion \"e\" momentum \"p\" as l1\nv -> w photon bend 20 strong color 2 as l2\nw -> z gluon momentum-back \"k\" as l3";
const QUANTUM: &str = "q qubit \"$|0\\rangle$\" end \"out\"\nr qubit many \"n\"\nc bit \"c\"\n\
    h gate \"H\" on q warning note \"start\"\nx not on r if q\nm measure on q into c\n\
    f frame \"first\" from h to x good\nbracket before q to r \"pair\"";
const FIGURE: &str = "A at 0, 0\nB at 4, 0 \"B\" dot\nC at 0, 3\nM between A, B 0.5\nsegment A, B \"c\" dashed\n\
    polygon A, B, C color 1 filled\nangle B, A, C\nequal A, M strokes 2\nlength A, C other-side";
const SETS: &str = "a set \"Birds\"\nb set \"Swimmers\"\nin a: Robin\nin b value 3 marked: Trout, Pike\n\
    in a, b: Duck\noutside: Fox\naround \"Animals\"";

/// Words, spaces and signs of the notations as identities and names.
const ODD: [&str; 9] = [
    "two words",
    "at",
    "->",
    "a \"quote\"",
    "back\\slash",
    "# no remark",
    "x: y, z",
    "!not",
    "größer 日本",
];

fn part_word(kind: PartKind) -> String {
    let circuit = Circuit::new(
        vec![CircuitPart::between("p", kind, [0, 0], [4, 0])],
        Vec::new(),
    );
    let text = circuit.unwrap().write();
    let line = text
        .lines()
        .find(|line| line.starts_with("p "))
        .unwrap_or_else(|| panic!("{text}"));
    line.split_whitespace().nth(1).unwrap().to_owned()
}

// --- All six ---

/// `FTX-001`: one part on each line; empty lines and what follows `#` outside of quotes say nothing.
#[test]
fn ftx001_empty_lines_and_remarks_say_nothing() {
    fn same<N: Notation>(text: &str) {
        let with: String = text
            .lines()
            .map(|line| format!("\n{line} # a remark\n   \n#more\n"))
            .collect();
        assert_same(&read::<N>(text), &read::<N>(&with), &with);
    }
    same::<Circuit>(CIRCUIT);
    same::<Logic>(LOGIC);
    same::<FeynmanDiagram>(FEYNMAN);
    same::<QuantumCircuit>(QUANTUM);
    same::<Figure>(FIGURE);
    same::<Sets>(SETS);
    let kept = read::<Circuit>("R1 resistor 0, 0 -> 4, 0 \"# 1\"");
    assert_eq!(kept.parts()[0].name(), "# 1");
    assert!(Circuit::parse("g ground at 0, 0 h ground at 4, 0").is_err());
    assert!(Sets::parse("a set b set").is_err());
}

fn resistors() -> Vec<CircuitPart> {
    let tones = [
        Tone::Series(3),
        Tone::Good,
        Tone::Warning,
        Tone::Bad,
        Tone::Quiet,
        Tone::Faint,
        Tone::Ground,
        Tone::Toward { series: 2, ink: 40 },
    ];
    let mut parts = Vec::new();
    let mut row = 0;
    for kind in PartKind::ALL {
        let part =
            CircuitPart::between(format!("p {row}"), kind, [-4, row], [0, row]).named("$U$ \"n\"");
        let at = usize::try_from(row / 4).unwrap();
        parts.push(
            part.tone(tones[at % tones.len()])
                .value("5 \\Omega")
                .current("i")
                .voltage("u"),
        );
        row += 4;
    }
    parts.push(CircuitPart::between("fl", PartKind::Diode, [0, row], [0, row + 4]).flipped());
    parts.push(CircuitPart::between("ad", PartKind::Resistor, [4, row], [8, row]).adjustable());
    row = 0;
    let turns = [Turn::None, Turn::Quarter, Turn::Half, Turn::ThreeQuarters];
    for (at, kind) in DeviceKind::ALL.into_iter().enumerate() {
        let device = CircuitPart::at(format!("d{at}"), kind, [20, row]).turned(turns[at % 4]);
        let device = device.named("").value("v").tone(tones[at % tones.len()]);
        parts.push(if at % 2 == 0 {
            device.flipped()
        } else {
            device
        });
        row += 12;
    }
    parts
}

/// `FTX-002`: every part and device of a circuit, with all that it can have, is read again.
#[test]
fn ftx002_circuits_are_read_again() {
    for norm in [Norm::Iec, Norm::Us] {
        let mut parts = resistors();
        for (at, name) in (0..).zip(ODD) {
            parts.push(CircuitPart::at(name, DeviceKind::Terminal, [40, at * 2]).named(name));
        }
        let wires = vec![vec![[0, 0], [2, 0], [2, 4], [0, 4]], vec![[40, 0], [50, 0]]];
        let circuit = Circuit::new(parts, wires).unwrap().norm(norm);
        let text = assert_written_again(&circuit);
        let again = read::<Circuit>(&text);
        assert_eq!(again.wires(), circuit.wires());
        assert_eq!(again.current_norm(), norm);
        for part in circuit.parts() {
            assert_eq!(
                again.part(part.id()).map(CircuitPart::name),
                Some(part.name())
            );
        }
    }
}

/// `FTX-002`: a logic diagram with every gate, blocks, values and places is read again.
#[test]
fn ftx002_logic_is_read_again() {
    let mut parts: Vec<LogicPart> = ODD
        .iter()
        .enumerate()
        .map(|(at, n)| LogicPart::input(*n, format!("I {n}")).holding([at % 2 == 0]))
        .collect();
    parts.push(LogicPart::input("open", ""));
    for (at, kind) in GateKind::ALL.into_iter().enumerate() {
        let name = format!("g{at}");
        let signals = [Signal::of("at"), Signal::of("->").inverted()];
        let count = if matches!(kind, GateKind::Not | GateKind::Buffer) {
            1
        } else {
            2
        };
        let gate = LogicPart::gate(name, kind, signals.into_iter().take(count));
        parts.push(if at % 2 == 0 {
            gate.named("G \"1\"").at(at, -3.0)
        } else {
            gate
        });
    }
    let block = LogicPart::block(
        "a block",
        "D",
        [("D", Signal::of("g0")), (">C", Signal::of("open"))],
        ["Q", "Q\u{305}", "two words"],
    );
    parts.push(block.holding([Some(true), None, Some(false)]));
    parts.push(LogicPart::output(
        "o1",
        "",
        Signal::of("a block").output("two words").inverted(),
    ));
    parts.push(LogicPart::output("o2", "out", "g5"));
    for norm in [Norm::Iec, Norm::Us] {
        let logic = Logic::new(parts.clone()).unwrap().norm(norm);
        let again = read::<Logic>(&assert_written_again(&logic));
        for part in logic.parts() {
            assert_eq!(again.value(part.id()), logic.value(part.id()), "{part:?}");
            assert_eq!(
                again.part(part.id()).map(LogicPart::inputs),
                Some(part.inputs())
            );
        }
    }
}

/// `FTX-002`: particles of every kind, points of every look and every addition are read again.
#[test]
fn ftx002_particles_are_read_again() {
    let looks = [
        VertexLook::Dot,
        VertexLook::Bare,
        VertexLook::Square,
        VertexLook::Crossed,
        VertexLook::Blob,
    ];
    for placed in [false, true] {
        let mut points = vec![
            FeynmanVertex::incoming("in", "$e^-$"),
            FeynmanVertex::outgoing("out", ""),
        ];
        points.extend((0..13).map(|at| {
            FeynmanVertex::new(format!("v{at}"))
                .look(looks[at % 5])
                .named("n")
        }));
        points.extend(ODD.map(FeynmanVertex::new));
        if placed {
            points = (0_u8..)
                .zip(points)
                .map(|(at, p)| p.at(f32::from(at) / 2.0, -1.5))
                .collect();
        }
        let mut lines = vec![
            FeynmanLine::new("first", Particle::Fermion, "in", "v0"),
            FeynmanLine::new("last", Particle::Plain, "v0", "out").bend(-45.0),
        ];
        for (at, kind) in Particle::ALL.into_iter().enumerate() {
            let line = FeynmanLine::new(format!("line {at}"), kind, "v0", format!("v{at}"));
            let line = line.named("$\\gamma$").tone(Tone::Series(at));
            lines.push(if at % 2 == 0 {
                line.momentum("$p_1$").strong()
            } else {
                line.momentum_back("k").bend(30.0)
            });
        }
        lines.extend(
            ODD.iter()
                .map(|n| FeynmanLine::new(format!("l {n}"), Particle::Photon, "v1", *n)),
        );
        assert_written_again(&FeynmanDiagram::new(points, lines).unwrap().formulas(true));
    }
}

/// `FTX-002`: wires, steps, frames and brackets of a quantum circuit are read again.
#[test]
fn ftx002_quantum_circuits_are_read_again() {
    let mut wires = vec![
        QuantumWire::qubit("q", "$|0\\rangle$").ending("$|1\\rangle$"),
        QuantumWire::qubit("r", "").many("n"),
        QuantumWire::qubit("s", "s").later(),
        QuantumWire::omitted("dots"),
        QuantumWire::bit("c", "c"),
    ];
    wires.extend(ODD.map(|name| QuantumWire::qubit(name, name)));
    let steps = vec![
        QuantumStep::prepare("p", "$|+\\rangle$", "s"),
        QuantumStep::gate("u", "$U$", ["q", "r"])
            .ports(["a", "b"], ["c", "d"])
            .noted("a \"note\""),
        QuantumStep::gate("h 1", "H", ["at"]).tone(Tone::Bad),
        QuantumStep::not("x", ["r"])
            .controlled_by(["q", "->"])
            .controlled_by_zero(["s"]),
        QuantumStep::slice("cut", "here"),
        QuantumStep::phase("z", "$\\pi/2$", "q").controlled_by(["two words"]),
        QuantumStep::swap("sw", "q", "r"),
        QuantumStep::omitted("more"),
        QuantumStep::measure("m", ["q"]).into_bit("c"),
        QuantumStep::discard("d", "s"),
    ];
    let circuit = QuantumCircuit::new(wires, steps).unwrap();
    let circuit = circuit
        .framed(vec![
            QuantumFrame::new("fr", "$F$", "u", "x").tone(Tone::Good),
        ])
        .unwrap();
    let brackets = vec![
        QuantumBracket::before("$\\psi$", "q", "r"),
        QuantumBracket::after("end", "r", "s"),
    ];
    assert_written_again(&circuit.bracketed(brackets).unwrap().formulas());
}

/// `FTX-002`: points of each construction, each mark and the axes are read again.
#[test]
fn ftx002_figures_are_read_again() {
    let mut points: Vec<FigurePoint> = (0_u8..)
        .zip(ODD)
        .map(|(at, name)| FigurePoint::at(name, [f64::from(at) * 0.1, 2.0]).name(name))
        .collect();
    points.extend([
        FigurePoint::at("A", [0.0, 0.0]),
        FigurePoint::at("B", [4.0, 0.0]).dot(),
        FigurePoint::at("C", [1.0, 2.5]).name(""),
        FigurePoint::between("M", ["A", "B"], 0.25),
        FigurePoint::turned("T", "B", "A", -37.5),
        FigurePoint::foot("F", "C", ["A", "B"]),
        FigurePoint::crossing("X", ["A", "C"], ["F", "T"]),
        FigurePoint::on_circle("O", ["A", "B"], ["A", "C"]),
        FigurePoint::circles("S", ["A", "B"], ["B", "A"]),
    ]);
    let marks = vec![
        FigureMark::segment(["A", "B"])
            .text("c \"1\"")
            .tone(FigureTone::Series(3))
            .dashed(),
        FigureMark::line(["A", "C"]).tone(FigureTone::Help),
        FigureMark::arrow(["at", "->"]),
        FigureMark::polygon(&["A", "B", "C"]).filled(),
        FigureMark::circle("A", "B").dashed(),
        FigureMark::arc("A", "B", "T").other_side(),
        FigureMark::angle(["B", "A", "C"]).text("$\\alpha$"),
        FigureMark::equal(["A", "M"], 3),
        FigureMark::length(["A", "C"]).other_side(),
        FigureMark::brace(["A", "B"], "all"),
    ];
    let figure = Figure::new(points.clone(), marks)
        .unwrap()
        .units([50.0, 50.0])
        .unwrap()
        .unit_name("cm");
    let text = assert_written_again(&figure);
    let again = read::<Figure>(&text);
    for point in figure.points() {
        assert_eq!(again.place(point.id()), figure.place(point.id()));
        assert_eq!(
            again
                .points()
                .iter()
                .find(|p| p.id() == point.id())
                .map(FigurePoint::shown_name),
            Some(point.shown_name())
        );
    }
    let curve =
        FigureMark::curve(vec![[0.0, 1.0], [1.0, f64::NAN], [2.0, 0.5], [3.0, -1.0]]).text("f");
    let plane = Figure::new(points, vec![curve])
        .unwrap()
        .units([40.0, 20.0])
        .unwrap();
    let axes = SchoolAxes::new([-1.0, 4.0], [-2.0, 3.0])
        .grid()
        .names("$x$", "y");
    assert_written_again(&plane.axes(axes).unwrap());
}

/// `FTX-002`: sets with entries, values, marks and a frame are read again, also in proportion.
#[test]
fn ftx002_sets_are_read_again() {
    let items = vec![
        SetItem::new("a b", "A \"1\""),
        SetItem::new("in", ""),
        SetItem::new("c", "C"),
    ];
    let regions = vec![
        SetRegion::new(&["a b"]).entries(&ODD),
        SetRegion::new(&["a b", "in"]).value(2.5).marked(),
        SetRegion::new(&["a b", "in", "c"]).entries(&["x", "x"]),
        SetRegion::new(&[]).entries(&["outside"]).value(7.0),
    ];
    assert_written_again(&Sets::new(items, regions).unwrap().around("$U$ all"));
    let items = vec![SetItem::new("a", "A"), SetItem::new("b", "B")];
    let regions = vec![
        SetRegion::new(&["a"]).value(10.0),
        SetRegion::new(&["b"]).value(6.0),
        SetRegion::new(&["a", "b"]).value(4.0),
    ];
    let text = assert_written_again(&Sets::in_proportion(items, regions).unwrap());
    assert!(text.contains("in-proportion"), "{text}");
}

/// `FTX-003`, FJ1.2: a text that cannot be read is refused with its place and the cause.
#[test]
fn ftx003_a_mistake_has_a_place_and_words() {
    assert_refused_at::<Circuit>("R1 resistor 0, 0 -> 4, 0\nL1 koil 0, 4 -> 4, 4", "koil");
    assert_refused_at::<Circuit>("R1 resistor 0, 0 -> 4, 0 \"R\" loud", "loud");
    assert_refused_at::<Logic>("a input\ng and a, missing", "missing");
    assert_refused_at::<Logic>("a input\ng nandor a", "nandor");
    assert_refused_at::<FeynmanDiagram>("v vertex\nv -> nowhere photon", "nowhere");
    assert_refused_at::<FeynmanDiagram>("v vertex\nw vertex\nv -> w tachyon", "tachyon");
    assert_refused_at::<QuantumCircuit>("q qubit\nh gate \"H\" on other", "other");
    assert_refused_at::<Figure>("A at 0, 0\nsegment A, Z", "Z");
    assert_refused_at::<Figure>(
        "axes -1 to 1, -1 to 1\ncurve sin(x) + foo(x) from 0 to 1",
        "foo",
    );
    assert_refused_at::<Sets>("a set\nin zoo: Lion", "zoo");
}

/// `FTX-003`, `Reliability`: 0 broken texts stop the application.
#[test]
fn ftx003_no_broken_text_stops_the_program() {
    assert_survives::<Circuit>(CIRCUIT);
    assert_survives::<Logic>(LOGIC);
    assert_survives::<FeynmanDiagram>(FEYNMAN);
    assert_survives::<QuantumCircuit>(QUANTUM);
    assert_survives::<Figure>(FIGURE);
    assert_survives::<Sets>(SETS);
    for deep in ["(", "-", "sin(", "2^"] {
        let text = format!(
            "axes -1 to 1, -1 to 1\ncurve {}x from 0 to 1",
            deep.repeat(50_000)
        );
        assert!(Figure::parse(&text).is_err());
    }
}

/// `FTX-004`: a part without a name shows its identity where such parts usually have one, `""` shows none.
#[test]
fn ftx004_the_identity_is_shown_without_a_name() {
    let circuit = read::<Circuit>("R1 resistor 0, 0 -> 4, 0\nR2 resistor 0, 4 -> 4, 4 \"\"");
    let drawn = draw(&circuit);
    let words = texts(&drawn);
    assert!(words.contains(&"R1") && !words.contains(&"R2"), "{words:?}");
    let drawn = draw(&read::<Logic>("a input\nb input \"\"\ng and a, b"));
    let words = texts(&drawn);
    assert!(words.contains(&"a") && !words.contains(&"b"), "{words:?}");
    let figure = read::<Figure>("A at 0, 0\nB at 3, 0 \"\"\nsegment A, B");
    assert_eq!(figure.points()[0].shown_name(), "A");
    assert_eq!(figure.points()[1].shown_name(), "");
    let sets = read::<Sets>("a set\nb set \"\"");
    assert_eq!((sets.items()[0].name(), sets.items()[1].name()), ("a", ""));
}

fn lines(count: usize, line: impl Fn(usize) -> String) -> String {
    (0..count).map(|at| line(at) + "\n").collect()
}

fn assert_most<N: Notation>(most: usize, text: impl Fn(usize) -> String) {
    read::<N>(&text(most));
    assert!(N::read(&text(most + 1)).is_err(), "{} is read", most + 1);
}

/// `FTX-005`: a text above 200,000 bytes is refused in each notation.
#[test]
fn ftx005_a_text_has_a_longest_length() {
    assert_length_ends::<Circuit>(CIRCUIT);
    assert_length_ends::<Logic>(LOGIC);
    assert_length_ends::<FeynmanDiagram>(FEYNMAN);
    assert_length_ends::<QuantumCircuit>(QUANTUM);
    assert_length_ends::<Figure>(FIGURE);
    assert_length_ends::<Sets>(SETS);
}

/// `FTX-005`: drawings above the limits of their kind are refused. The numbers stand in the contracts of the kinds.
#[test]
fn ftx005_drawings_have_most_parts() {
    assert_most::<Circuit>(500, |n| {
        lines(n, |at| {
            format!("g{at} ground at {}, {}", at % 25 * 4, at / 25 * 4)
        })
    });
    assert_most::<Logic>(400, |n| lines(n, |at| format!("i{at} input")));
    assert_most::<FeynmanDiagram>(200, |n| {
        lines(n, |at| format!("v{at} vertex")) + &lines(n - 1, |at| format!("v{at} -> v{}", at + 1))
    });
    assert_most::<FeynmanDiagram>(400, |n| {
        "a vertex\nb vertex\n".to_owned() + &lines(n, |_| "a -> b".to_owned())
    });
    assert_most::<QuantumCircuit>(100, |n| lines(n, |at| format!("q{at} qubit")));
    assert_most::<QuantumCircuit>(2_000, |n| {
        "q qubit\n".to_owned() + &lines(n, |at| format!("s{at} gate \"H\" on q"))
    });
    assert_most::<Figure>(500, |n| lines(n, |at| format!("P{at} at {at}, 0")));
    assert_most::<Figure>(500, |n| {
        "A at 0, 0\nB at 1, 0\n".to_owned() + &lines(n, |_| "segment A, B".to_owned())
    });
    assert_most::<Sets>(4, |n| lines(n, |at| format!("s{at} set")));
    assert_most::<Sets>(20, |n| {
        let all: Vec<String> = (0..n).map(|at| format!("e{at}")).collect();
        format!("a set\nin a: {}", all.join(", "))
    });
}

/// `FTX-005`, `[limits]`: one formula has up to 200 bytes, all of a figure 4,000.
#[test]
fn ftx005_formulas_have_a_longest_length() {
    let axes = "axes -1 to 1, -1 to 1\n";
    let formula = |bytes: usize| format!("x{}", "+1".repeat((bytes - 1) / 2));
    let one = |bytes: usize| format!("{axes}curve {} from 0 to 1", formula(bytes));
    // Each formula has an odd length: 199 bytes are below the limit, 201 above it.
    read::<Figure>(&one(199));
    assert!(Figure::parse(&one(201)).is_err());
    let many = |count: usize| {
        axes.to_owned() + &lines(count, |_| format!("curve {} from 0 to 1", formula(199)))
    };
    // 20 × 199 = 3,980 and 21 × 199 = 4,179.
    read::<Figure>(&many(20));
    assert!(Figure::parse(&many(21)).is_err());
}

/// `FTX-005`, `[limits]`: a scale is above 0 and up to 20,000; places have farthest ones.
#[test]
fn ftx005_scales_and_places_have_ends() {
    for (scale, good) in [
        ("20000", true),
        ("0.5", true),
        ("20001", false),
        ("0", false),
        ("-1", false),
    ] {
        let text = format!("A at 0, 0\nB at 1, 0\nscale {scale}");
        assert_eq!(Figure::parse(&text).is_ok(), good, "{text}");
    }
    for (place, good) in [
        ("1000, -1000", true),
        ("1001, 0", false),
        ("0, -1001", false),
        ("0.5, 0", false),
    ] {
        assert_eq!(
            Circuit::parse(&format!("g terminal at {place}")).is_ok(),
            good,
            "{place}"
        );
    }
    for (place, good) in [("100, -100", true), ("101, 0", false), ("0, -101", false)] {
        assert_eq!(
            FeynmanDiagram::parse(&format!("v vertex at {place}")).is_ok(),
            good,
            "{place}"
        );
    }
    for (place, good) in [
        ("1000000000, 0", true),
        ("1000000001, 0", false),
        ("0, -2000000000", false),
    ] {
        assert_eq!(
            Figure::parse(&format!("A at {place}")).is_ok(),
            good,
            "{place}"
        );
    }
}

/// `FTX-006`: a formula in quotes keeps its backslashes.
#[test]
fn ftx006_formulas_keep_their_backslashes() {
    let circuit = read::<Circuit>(r#"R1 resistor 0, 0 -> 4, 0 "$R_\text{in}$ \\ \"x\"""#);
    assert_eq!(circuit.parts()[0].name(), r#"$R_\text{in}$ \ "x""#);
    let particles =
        read::<FeynmanDiagram>("a vertex \"$\\bar{\\nu}_\\mu$\"\nb vertex\na -> b \"$\\gamma$\"");
    assert_eq!(particles.vertices()[0].name(), r"$\bar{\nu}_\mu$");
    assert_eq!(particles.lines()[0].name(), r"$\gamma$");
    let quantum = read::<QuantumCircuit>("q qubit \"$\\ket{0}$\"\nu gate \"$\\sqrt{X}$\" on q");
    assert_eq!(quantum.wires()[0].name(), r"$\ket{0}$");
    assert_eq!(quantum.steps()[0].name(), r"$\sqrt{X}$");
    let logic = read::<Logic>("a input \"$\\overline{A}$\"");
    assert_eq!(logic.parts()[0].name(), r"$\overline{A}$");
    assert_eq!(
        read::<Figure>("A at 0, 0 \"$\\alpha$\"").points()[0].shown_name(),
        r"$\alpha$"
    );
    assert_eq!(
        read::<Sets>("a set \"$\\mathbb{N}$\"").items()[0].name(),
        r"$\mathbb{N}$"
    );
}

// --- Aid ---

/// `FTX-020`: the words, identities and numbers for a place are offered.
#[test]
fn ftx020_what_can_stand_is_offered() {
    let all: Vec<String> = PartKind::ALL.into_iter().map(part_word).collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    assert_offers::<Circuit>("X1 ", &all, &[]);
    assert_offers::<Circuit>("X1 ", &["npn", "ground"], &["value"]);
    assert_offers::<Circuit>(
        "R resistor 0, 0 -> 4, 0 ",
        &["value", "current", "voltage"],
        &["npn"],
    );
    assert_offers::<Circuit>("T npn at 0, 0 turned ", &["90", "180", "270"], &["value"]);
    assert_offers::<Circuit>("symbols ", &["iec", "us"], &[]);
    let gates = [
        "input", "and", "nand", "or", "nor", "xor", "xnor", "not", "buffer", "block", "output",
    ];
    assert_offers::<Logic>("a input\ng ", &gates, &[]);
    assert_offers::<Logic>("a input\nb input\ng and ", &["a", "b"], &["nand"]);
    let text = "a input\nm block D: a -> Q\nx output ";
    assert!(
        offered::<Logic>(text)
            .iter()
            .any(|o| o.insert.contains("m:Q")),
        "{:#?}",
        offered::<Logic>(text)
    );
    assert_offers::<FeynmanDiagram>("v vertex\nw vertex\nv -> ", &["v", "w"], &["photon"]);
    assert_offers::<FeynmanDiagram>(
        "v vertex\nw vertex\nv -> w ",
        &["photon", "gluon", "momentum", "bend"],
        &["vertex"],
    );
    assert_offers::<FeynmanDiagram>(
        "v vertex ",
        &["dot", "bare", "square", "crossed", "blob", "at"],
        &["photon"],
    );
    let steps = [
        "qubit", "bit", "gate", "not", "phase", "swap", "measure", "prepare", "discard", "slice",
        "frame",
    ];
    assert_offers::<QuantumCircuit>("q qubit\ns ", &steps, &[]);
    assert_offers::<QuantumCircuit>("q qubit\nr qubit\nh gate \"H\" on ", &["q", "r"], &["if"]);
    assert_offers::<QuantumCircuit>(
        "q qubit\nr qubit\nh gate \"H\" on q ",
        &["if", "if-not", "note"],
        &["qubit"],
    );
    let ways = [
        "at",
        "between",
        "turned",
        "foot",
        "crossing",
        "on-circle",
        "circles",
    ];
    assert_offers::<Figure>("A at 0, 0\nB ", &ways, &[]);
    assert_offers::<Figure>("A at 0, 0\nB at 1, 0\nsegment ", &["A", "B"], &["at"]);
    assert_offers::<Figure>(
        "A at 0, 0\nB at 1, 0\nsegment A, B ",
        &["color", "dashed"],
        &["at"],
    );
    assert_offers::<Sets>("a set\nb set\nin ", &["a", "b"], &["set"]);
    assert_offers::<Sets>("a set\nin a ", &["value", "marked"], &["set"]);
}

/// `FTX-020`, FJ1.1: a text in which an option was taken has no mistake in the word of the option.
#[test]
fn ftx020_no_option_is_a_mistake() {
    assert_options_can_stand::<Circuit>(CIRCUIT);
    assert_options_can_stand::<Logic>(LOGIC);
    assert_options_can_stand::<FeynmanDiagram>(FEYNMAN);
    assert_options_can_stand::<QuantumCircuit>(QUANTUM);
    assert_options_can_stand::<Figure>(FIGURE);
    assert_options_can_stand::<Figure>(
        "axes -2 to 2, -1 to 1 grid\ncurve sin(x) from -1 to 1 dashed",
    );
    assert_options_can_stand::<Sets>(SETS);
}

/// `FTX-021`: on a new line an identity is offered that no part has yet.
#[test]
fn ftx021_a_new_line_has_a_new_identity() {
    fn check<N: Notation>(text: &str, begins: &[&str]) {
        let text = format!("{text}\n");
        let used: Vec<&str> = text
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        // What is neither a word with which lines of the notation begin nor an identity that is there.
        let new = offered::<N>(&text).into_iter().find(|option| {
            let word = option.insert.split_whitespace().next().unwrap_or("");
            !word.is_empty() && !begins.contains(&word) && !used.contains(&word)
        });
        assert!(new.is_some(), "{:#?}", offered::<N>(&text));
    }
    check::<Circuit>(CIRCUIT, &["wire", "symbols"]);
    check::<Logic>(LOGIC, &["symbols"]);
    check::<FeynmanDiagram>(FEYNMAN, &[]);
    check::<QuantumCircuit>(QUANTUM, &["bracket"]);
    let marks = [
        "segment", "line", "arrow", "polygon", "circle", "arc", "angle", "equal", "length",
        "brace", "curve", "path", "axes", "scale", "unit",
    ];
    check::<Figure>(FIGURE, &marks);
    check::<Sets>(
        "a set\nin a: x",
        &["in", "outside", "around", "in-proportion"],
    );
}

/// `FTX-022`, quality (learnability): each form stands in the help, with a meaning and an example that is read.
#[test]
fn ftx022_the_help_shows_each_form() {
    assert_help_is_readable::<Circuit>(3, &[], &[]);
    assert_help_is_readable::<Logic>(4, &["@ input", "@ block D: zz -> Q\nzz input"], &[]);
    let point = ["@ vertex"];
    assert_help_is_readable::<FeynmanDiagram>(
        2,
        &point,
        &["zz vertex\n@ -> zz", "zz vertex\nzz -> @"],
    );
    let wires = ["@ qubit", "@ bit", "@ gate \"H\" on zz\nzz qubit"];
    assert_help_is_readable::<QuantumCircuit>(5, &wires, &["zz qubit"]);
    let figure = ["@ at 0, 0", "@ at 4, 0", "@ at 1, 3", "@ at 5, 2"];
    assert_help_is_readable::<Figure>(
        8,
        &figure,
        &["axes -4 to 4, -4 to 4", "A at 0, 0\nB at 1, 1"],
    );
    assert_help_is_readable::<Sets>(
        3,
        &["@ set"],
        &[
            "a set\nb set\nin a value 5\nin b value 5\nin a, b value 2",
            "a set",
        ],
    );

    fn shows<N: Notation>(words: &[&str]) {
        for word in words {
            assert!(help_shows::<N>(word), "{word} in {:#?}", N::help(&english));
        }
    }
    shows::<Circuit>(&["wire", "symbols", "value", "turned"]);
    shows::<Logic>(&["input", "block", "output", "symbols", "!"]);
    shows::<FeynmanDiagram>(&["in", "out", "vertex", "->", "momentum"]);
    shows::<QuantumCircuit>(&[
        "qubit",
        "bit",
        "wires-left-out",
        "gate",
        "slice",
        "steps-left-out",
        "frame",
        "bracket",
    ]);
    shows::<Figure>(&[
        "at",
        "between",
        "turned",
        "foot",
        "crossing",
        "on-circle",
        "circles",
        "segment",
        "polygon",
        "circle",
        "angle",
        "equal",
        "length",
        "curve",
        "path",
        "axes",
        "scale",
        "unit",
    ]);
    for function in ["sin", "sqrt"] {
        let help = Figure::hints(&english);
        assert!(
            help.iter()
                .any(|h| h.write.contains(function) || h.means.contains(function)),
            "{function}"
        );
    }
    shows::<Sets>(&[
        "set",
        "in",
        "outside",
        "around",
        "in-proportion",
        "marked",
        "value",
    ]);
}

/// `FTX-023`: every option, help and mistake is there in German.
#[test]
fn ftx023_every_word_is_there_in_german() {
    assert_all_german::<Circuit>(
        CIRCUIT,
        &[
            "",
            "x",
            "x y",
            "R resistor",
            "R resistor 0, 0 -> 1, 0",
            "g ground at 2000, 0",
            "g ground at 0, 0\ng ground at 4, 0",
            "wire 0, 0",
            "symbols xy",
            "T npn at 0, 0 turned 45",
            "g ground at 0, 0 \"a",
        ],
    );
    assert_all_german::<Logic>(
        LOGIC,
        &[
            "",
            "a",
            "a what",
            "a input 2",
            "g and",
            "g and b",
            "a input\na input",
            "a input\nx output a:Q",
            "m block D a",
            "a input at 99, 0",
            "a input at 0, 900",
        ],
    );
    assert_all_german::<FeynmanDiagram>(
        FEYNMAN,
        &[
            "",
            "a",
            "a -> b",
            "a in",
            "a vertex\na vertex",
            "a vertex at 200, 0",
            "a vertex\na -> a what",
            "a vertex\na -> a bend 500",
        ],
    );
    assert_all_german::<QuantumCircuit>(
        QUANTUM,
        &[
            "",
            "q",
            "q qubit\nq qubit",
            "h gate on q",
            "q qubit\nh gate on q, q",
            "q qubit\nf frame from a to b",
            "q qubit\nm measure on q into q",
            "bracket before a to b \"x\"",
            "q qubit\nh gate",
        ],
    );
    assert_all_german::<Figure>(
        FIGURE,
        &[
            "",
            "A",
            "A at 1",
            "A at 0, 0\nA at 1, 1",
            "segment A, B",
            "scale 0",
            "axes 1 to 0, 0 to 1",
            "curve x( from 0 to 1",
            "curve y from 0 to 1",
            "A at 0, 0\nF foot A on A, A",
            "unit",
        ],
    );
    assert_all_german::<Sets>(
        SETS,
        &[
            "",
            "a",
            "a set\na set",
            "in b: x",
            "a set\nin a\nin a: y",
            "a set\nin a value x",
            "a set\nb set\nc set\nd set\ne set",
            "around",
        ],
    );
}

// --- The notations ---

/// `FTX-030`: parts between two points and at one, wires and the norm.
#[test]
fn ftx030_a_circuit_has_parts_wires_and_a_norm() {
    let circuit = read::<Circuit>(
        "symbols us\nR1 resistor 0, 0 -> 4, 0 \"R\" value \"1 k\" current \"i\" voltage \"u\" adjustable good\n\
        D1 diode 4, 0 -> 4, 4 flipped\nG ground at 0, 6 \"\" turned 180 flipped\nwire 0, 0 -> 0, 3 -> 0, 6",
    );
    let parts = vec![
        CircuitPart::between("R1", PartKind::Resistor, [0, 0], [4, 0])
            .named("R")
            .value("1 k")
            .current("i")
            .voltage("u")
            .adjustable()
            .tone(Tone::Good),
        CircuitPart::between("D1", PartKind::Diode, [4, 0], [4, 4])
            .named("D1")
            .flipped(),
        CircuitPart::at("G", DeviceKind::Ground, [0, 6])
            .turned(Turn::Half)
            .flipped(),
    ];
    let built = Circuit::new(parts, vec![vec![[0, 0], [0, 3], [0, 6]]])
        .unwrap()
        .norm(Norm::Us);
    assert_same(&circuit, &built, "the builder");
    assert_eq!(circuit.connected(&id("R1")), [&id("D1"), &id("G")]);
    assert_eq!(
        read::<Circuit>("g ground at 0, 0").current_norm(),
        Norm::Iec
    );
    let words: std::collections::BTreeSet<String> =
        PartKind::ALL.into_iter().map(part_word).collect();
    assert_eq!(words.len(), PartKind::ALL.len());
}

/// `FTX-031`: inputs with values, gates, blocks with names, outputs, and `!` turns a signal around.
#[test]
fn ftx031_a_logic_diagram_has_gates_and_blocks() {
    let logic = read::<Logic>(
        "a input \"A\" 1\nb input 0\nc input\ng1 and a, !b\ng2 nand a, !b\ng3 or b, c\n\
        m block \"Memory\" D: !a, >C: b -> Q 1, P 0, R\nx output m:P\ny output !m:P \"Y\"",
    );
    let value = |name: &str| logic.value(&id(name));
    // a = 1, b = 0: a and not b = 1, nand = 0; 0 or not known is not known.
    assert_eq!(
        (value("g1"), value("g2"), value("g3")),
        (Some(true), Some(false), None)
    );
    assert_eq!((value("x"), value("y")), (Some(false), Some(true)));
    let block = logic.part(&id("m")).unwrap();
    assert_eq!(block.kind(), LogicKind::Block);
    assert_eq!(
        (block.input_names(), block.output_names()),
        (
            &["D".to_owned(), ">C".to_owned()][..],
            &["Q".to_owned(), "P".to_owned(), "R".to_owned()][..]
        )
    );
    assert!(block.inputs()[0].is_inverted() && !block.inputs()[1].is_inverted());
    assert_eq!(block.inputs()[0].part(), &id("a"));
    let gates = [
        ("and", GateKind::And),
        ("nand", GateKind::Nand),
        ("or", GateKind::Or),
        ("nor", GateKind::Nor),
        ("xor", GateKind::Xor),
        ("xnor", GateKind::Xnor),
        ("not", GateKind::Not),
        ("buffer", GateKind::Buffer),
    ];
    for (word, kind) in gates {
        let logic = read::<Logic>(&format!("a input\ng {word} a"));
        assert_eq!(logic.part(&id("g")).unwrap().kind(), LogicKind::Gate(kind));
    }
}

/// `FTX-032`: points and the particles between them.
#[test]
fn ftx032_a_feynman_diagram_has_points_and_particles() {
    let text = "e in \"e\" at 0, 0\nv vertex square at 1, 1\nz out at 2, -0.5\n\
        e -> v fermion \"p\" momentum \"k\" bend 15 strong bad as first\nv -> z photon momentum-back \"q\"";
    let diagram = read::<FeynmanDiagram>(text);
    let points = vec![
        FeynmanVertex::incoming("e", "e").at(0.0, 0.0),
        FeynmanVertex::new("v")
            .look(VertexLook::Square)
            .at(1.0, 1.0),
        FeynmanVertex::outgoing("z", "z").at(2.0, -0.5),
    ];
    assert_eq!(diagram.place(&id("z")), Some([2.0, -0.5]));
    assert_eq!(diagram.lines()[0].id(), &id("first"));
    let second = diagram.lines()[1].id().as_str().to_owned();
    let lines = vec![
        FeynmanLine::new("first", Particle::Fermion, "e", "v")
            .named("p")
            .momentum("k")
            .bend(15.0)
            .strong()
            .tone(Tone::Bad),
        FeynmanLine::new(second, Particle::Photon, "v", "z").momentum_back("q"),
    ];
    assert_same(
        &diagram,
        &FeynmanDiagram::new(points, lines).unwrap().formulas(true),
        "the builder",
    );
    let plain = read::<FeynmanDiagram>("a vertex\nb vertex\na -> b");
    assert_eq!(plain.lines()[0].particle(), Particle::default());
}

/// `FTX-033`: wires, steps in their order, frames and brackets.
#[test]
fn ftx033_a_quantum_circuit_has_wires_and_steps() {
    let circuit = read::<QuantumCircuit>(
        "q qubit \"0\" end \"1\"\nr qubit many \"n\"\nd wires-left-out\nc bit\n\
        h gate \"H\" on q good note \"n\"\nx not on r if q\ny not on q if-not r\ns slice \"cut\"\nk steps-left-out\n\
        w swap on q, r\nm measure on q into c\nf frame \"F\" from h to x\nbracket after q to r \"B\"",
    );
    let wires = vec![
        QuantumWire::qubit("q", "0").ending("1"),
        QuantumWire::qubit("r", circuit.wires()[1].name()).many("n"),
        QuantumWire::omitted("d"),
        QuantumWire::bit("c", circuit.wires()[3].name()),
    ];
    let steps = vec![
        QuantumStep::gate("h", "H", ["q"])
            .tone(Tone::Good)
            .noted("n"),
        QuantumStep::not("x", ["r"]).controlled_by(["q"]),
        QuantumStep::not("y", ["q"]).controlled_by_zero(["r"]),
        QuantumStep::slice("s", "cut"),
        QuantumStep::omitted("k"),
        QuantumStep::swap("w", "q", "r"),
        QuantumStep::measure("m", ["q"]).into_bit("c"),
    ];
    let built = QuantumCircuit::new(wires, steps).unwrap();
    let built = built
        .framed(vec![QuantumFrame::new("f", "F", "h", "x")])
        .unwrap();
    let built = built
        .bracketed(vec![QuantumBracket::after("B", "q", "r")])
        .unwrap()
        .formulas();
    assert_same(&circuit, &built, "the builder");
    let ids: Vec<&str> = circuit.steps().iter().map(|s| s.id().as_str()).collect();
    assert_eq!(ids, ["h", "x", "y", "s", "k", "w", "m"]);
}

fn place(figure: &Figure, name: &str) -> [f64; 2] {
    figure.place(&id(name)).unwrap_or_else(|| panic!("{name}"))
}

#[track_caller]
fn assert_at(figure: &Figure, name: &str, [x, y]: [f64; 2]) {
    let at = place(figure, name);
    assert!(
        (at[0] - x).abs() < 1e-6 && (at[1] - y).abs() < 1e-6,
        "{name}: {at:?}, not {x}, {y}"
    );
}

/// `FTX-034`: points that follow from others stand where the construction says.
#[test]
fn ftx034_points_follow_from_others() {
    let figure = read::<Figure>(
        "A at 0, 0\nB at 4, 0\nC at 1, 3\nD at 1, -3\nM between A, B 0.25\n\
        T turned B about A 90 degrees\nF foot C on A, B\nX crossing A, B and C, D\nE at 0, 1\n\
        O on-circle A, B and A, E\nS circles A, B and B, A",
    );
    assert_at(&figure, "M", [1.0, 0.0]); // a quarter of 4
    let turned = place(&figure, "T"); // a quarter turn about A, whose direction `geometry-figures` leaves open
    assert!(
        turned[0].abs() < 1e-6 && (turned[1].abs() - 4.0).abs() < 1e-6,
        "{turned:?}"
    );
    assert_at(&figure, "F", [1.0, 0.0]);
    assert_at(&figure, "X", [1.0, 0.0]);
    let on = place(&figure, "O"); // on the vertical through A, 4 away from it
    assert!(
        on[0].abs() < 1e-6 && (on[1].abs() - 4.0).abs() < 1e-6,
        "{on:?}"
    );
    let both = place(&figure, "S"); // 4 away from A and from B: x = 2, y = ±√12
    assert!(
        (both[0] - 2.0).abs() < 1e-6 && (both[1].abs() - 12.0_f64.sqrt()).abs() < 1e-6,
        "{both:?}"
    );
    assert!(figure.points()[0].is_free() && !figure.points()[4].is_free());
}

/// `FTX-034`: lines, measures and axes are those of the builder.
#[test]
fn ftx034_lines_measures_and_axes_are_written() {
    let figure = read::<Figure>(
        "A at 0, 0\nB at 4, 0\nC at 0, 3 \"\"\nsegment A, B \"c\" color 2 dashed\n\
        line A, C color help\narrow B, C\npolygon A, B, C filled\ncircle A, C\narc A, B, C\nangle B, A, C \"a\"\n\
        equal A, B strokes 2\nlength A, C other-side\nbrace A, B \"all\"\nscale 30\nunit \"cm\"",
    );
    let points = vec![
        FigurePoint::at("A", [0.0, 0.0]).name("A"),
        FigurePoint::at("B", [4.0, 0.0]).name("B"),
        FigurePoint::at("C", [0.0, 3.0]).name(""),
    ];
    // Words behind the points are `"name"`, and a color has its number from the text.
    let marks = |series: u8| {
        vec![
            FigureMark::segment(["A", "B"])
                .text("c")
                .tone(FigureTone::Series(series))
                .dashed(),
            FigureMark::line(["A", "C"]).tone(FigureTone::Help),
            FigureMark::arrow(["B", "C"]),
            FigureMark::polygon(&["A", "B", "C"]).filled(),
            FigureMark::circle("A", "C"),
            FigureMark::arc("A", "B", "C"),
            FigureMark::angle(["B", "A", "C"]).text("a"),
            FigureMark::equal(["A", "B"], 2),
            FigureMark::length(["A", "C"]).other_side(),
            FigureMark::brace(["A", "B"], "all"),
        ]
    };
    // The contract does not say whether `color 2` is the series 2 or the second one.
    let same = [2, 1].into_iter().any(|series| {
        let built = Figure::new(points.clone(), marks(series)).unwrap();
        let built = built.units([30.0, 30.0]).unwrap().unit_name("cm");
        draw(&built).marks() == draw(&figure).marks()
    });
    assert!(same, "not the drawing of the builder");
    let plane =
        read::<Figure>("axes -2 to 3, -1 to 4 grid names \"t\", \"v\"\nscale 40 upwards 20");
    let built = Figure::new(Vec::new(), Vec::new())
        .unwrap()
        .units([40.0, 20.0])
        .unwrap();
    let built = built
        .axes(
            SchoolAxes::new([-2.0, 3.0], [-1.0, 4.0])
                .grid()
                .names("t", "v"),
        )
        .unwrap();
    assert_eq!(draw(&plane).marks(), draw(&built).marks());
}

/// `FTX-034`, FJ3.1: a curve is a formula in `x`, written as in a school book.
#[test]
fn ftx034_a_curve_is_a_formula() {
    use rune_kit_extended::model::drawing::{Drawing, Mark};
    fn ends(drawing: &Drawing) -> Vec<Vec<[f32; 2]>> {
        let all = drawing.marks().iter();
        all.filter_map(|m| match m {
            Mark::Line { points, .. } if points.len() > 8 => Some(points.clone()),
            _ => None,
        })
        .collect()
    }
    type Curve = (&'static str, fn(f64) -> f64);
    let curves: [Curve; 9] = [
        ("0.5(x - 1)^2", |x| 0.5 * (x - 1.0).powi(2)),
        ("sin(x)", f64::sin),
        ("2x + 1", |x| 2.0 * x + 1.0),
        ("-x^2", |x| -(x * x)),
        ("sqrt(x + 2) / 2", |x| (x + 2.0).sqrt() / 2.0),
        ("2 - 3 * x", |x| 2.0 - 3.0 * x),
        ("pi x / e", |x| {
            std::f64::consts::PI * x / std::f64::consts::E
        }),
        ("2^x", f64::exp2),
        ("2x(x - 1)", |x| 2.0 * x * (x - 1.0)),
    ];
    for (formula, f) in curves {
        let text = format!("axes -2 to 2, -4 to 4\nscale 40\ncurve {formula} from -1 to 1.5");
        let figure = draw(&read::<Figure>(&text));
        let built = Figure::new(Vec::new(), vec![FigureMark::function([-1.0, 1.5], f)]).unwrap();
        let built = built.units([40.0, 40.0]).unwrap();
        let built = draw(
            &built
                .axes(SchoolAxes::new([-2.0, 2.0], [-4.0, 4.0]))
                .unwrap(),
        );
        let (one, other) = (ends(&figure), ends(&built));
        assert_eq!((one.len(), other.len()), (1, 1), "{formula}");
        for (a, b) in [
            (one[0].first(), other[0].first()),
            (one[0].last(), other[0].last()),
        ] {
            let (a, b) = (a.unwrap(), b.unwrap());
            assert!(
                near(a[0], b[0]) && near(a[1], b[1]),
                "{formula}: {a:?} {b:?}"
            );
        }
        // The highest and the lowest place of both are the same, too.
        let span = |line: &[[f32; 2]]| {
            line.iter().fold([f32::MAX, f32::MIN], |[low, high], p| {
                [low.min(p[1]), high.max(p[1])]
            })
        };
        let (a, b) = (span(&one[0]), span(&other[0]));
        assert!(
            near(a[0], b[0]) && near(a[1], b[1]),
            "{formula}: {a:?} {b:?}"
        );
    }
    read::<Figure>("axes -1 to 3, -1 to 1\npath 0, 0 -> 1, 1 -> gap -> 2, 0 -> 3, 1");
}

/// `FTX-035`: sets, and what is in one, in several at once or outside.
#[test]
fn ftx035_sets_have_entries_and_values() {
    let sets = read::<Sets>(
        "a set \"Birds\"\nb set\nin a: Robin, \"Red, kite\"\nin b, a value 2.5 marked: Duck\n\
        outside value 4: Fox\naround \"Animals\"",
    );
    let names: Vec<(&str, &str)> = sets
        .items()
        .iter()
        .map(|i| (i.id().as_str(), i.name()))
        .collect();
    assert_eq!(names, [("a", "Birds"), ("b", "b")]);
    assert_eq!(
        sets.region(&["a"]).unwrap().shown_entries(),
        ["Robin", "Red, kite"]
    );
    let both = sets.region(&["a", "b"]).unwrap();
    assert_eq!((both.amount(), both.is_marked()), (Some(2.5), true));
    assert_eq!(both.shown_entries(), ["Duck"]);
    let out = sets.region(&[]).unwrap();
    assert_eq!((out.amount(), out.is_marked()), (Some(4.0), false));
    assert!(texts(&draw(&sets)).contains(&"Animals"));
    let values = "a set\nb set\nin a value 30\nin b value 5\nin a, b value 5";
    let plain = draw(&read::<Sets>(values));
    let drawn = draw(&read::<Sets>(&format!("{values}\nin-proportion")));
    assert_ne!(plain.marks(), drawn.marks());
}

/// `FTX-036`, FJ2.1: only the place that says the value or the norm changes.
#[test]
fn ftx036_a_value_and_the_norm_change_only_their_place() {
    let text =
        "# 0 and 1\nsymbols iec # norm\na input \"1 0\" 0 # first\nb input \"B\"\ng and a, b";
    let on = changed(text, &Logic::with_value(text, &id("a"), true).unwrap());
    assert_eq!(on, text.replace("\"1 0\" 0", "\"1 0\" 1"));
    assert_eq!(
        changed(&on, &Logic::with_value(&on, &id("a"), false).unwrap()),
        text
    );
    let new = changed(text, &Logic::with_value(text, &id("b"), true).unwrap());
    assert_eq!(read::<Logic>(&new).value(&id("b")), Some(true));
    assert_eq!(other_lines(text, &new)[0], ["b input \"B\""]);
    assert!(Logic::with_value(text, &id("missing"), true).is_none());

    let us = changed(text, &Logic::with_symbols(text, Norm::Us).unwrap());
    assert_eq!(us, text.replace("symbols iec", "symbols us"));
    let circuit = "# a lamp\nL lamp 0, 0 -> 4, 0 # iec";
    let us = changed(circuit, &Circuit::with_symbols(circuit, Norm::Us).unwrap());
    assert_eq!(read::<Circuit>(&us).current_norm(), Norm::Us);
    assert!(other_lines(circuit, &us)[0].is_empty(), "{us}");
    let back = changed(&us, &Circuit::with_symbols(&us, Norm::Iec).unwrap());
    assert_eq!(read::<Circuit>(&back).current_norm(), Norm::Iec);
}

/// `FTX-002`, `[notation]`: the words for vertices and steps mean what their names say.
#[test]
fn ftx002_words_for_vertices_and_steps_mean_what_they_say() {
    for (word, look) in [
        ("dot", VertexLook::Dot),
        ("bare", VertexLook::Bare),
        ("square", VertexLook::Square),
        ("crossed", VertexLook::Crossed),
        ("blob", VertexLook::Blob),
    ] {
        let points = vec![
            FeynmanVertex::incoming("a", "a").at(0.0, 0.0),
            FeynmanVertex::new("v").named("v").look(look).at(1.0, 0.0),
        ];
        let line = FeynmanLine::new("l", Particle::Fermion, "a", "v");
        let built = FeynmanDiagram::new(points, vec![line])
            .unwrap()
            .formulas(true);
        let text =
            format!("a in \"a\" at 0, 0\nv vertex \"v\" {word} at 1, 0\na -> v fermion as l");
        assert_same(&read::<FeynmanDiagram>(&text), &built, word);
    }
    for (word, step) in [
        ("phase", QuantumStep::phase("s", "x", "q")),
        ("prepare", QuantumStep::prepare("s", "x", "q")),
        ("gate", QuantumStep::gate("s", "x", ["q"])),
    ] {
        let built = QuantumCircuit::new(vec![QuantumWire::qubit("q", "q")], vec![step])
            .unwrap()
            .formulas();
        let text = format!("q qubit \"q\"\ns {word} \"x\" on q");
        assert_same(&read::<QuantumCircuit>(&text), &built, word);
    }
    for (word, step) in [
        ("not", QuantumStep::not("s", ["q"])),
        ("measure", QuantumStep::measure("s", ["q"])),
        ("discard", QuantumStep::discard("s", "q")),
    ] {
        let built = QuantumCircuit::new(vec![QuantumWire::qubit("q", "q")], vec![step])
            .unwrap()
            .formulas();
        let text = format!("q qubit \"q\"\ns {word} on q");
        assert_same(&read::<QuantumCircuit>(&text), &built, word);
    }
}
