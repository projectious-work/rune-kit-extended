//! `quantum-circuits@v1`: wires, steps, frames and brackets. The contract does not say whether a wire carries
//! in a column what it did before the step there or what it does after it, so the columns beside it are asked.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Carries, Drawing, MOST_QUANTUM_FRAMES, MOST_QUANTUM_LINKS, MOST_QUANTUM_STEPS,
    MOST_QUANTUM_WIRES, Mark, QuantumBracket, QuantumCircuit, QuantumFrame, QuantumStep,
    QuantumWire, Tip, Tone,
};

use crate::pen::{self, Point, Rect, area, code, drawn, id, said, texts};
use crate::support;
use crate::window;

fn qubits(count: usize) -> Vec<QuantumWire> {
    (0..count)
        .map(|n| QuantumWire::qubit(format!("q{n}"), format!("Q{n}")))
        .collect()
}

fn gate(name: &str, wires: &[&str]) -> QuantumStep {
    QuantumStep::gate(name, name.to_uppercase(), wires.iter().copied())
}

fn not(name: &str, wire: &str) -> QuantumStep {
    QuantumStep::not(name, [wire])
}

fn circuit(wires: Vec<QuantumWire>, steps: Vec<QuantumStep>) -> QuantumCircuit {
    QuantumCircuit::new(wires, steps).unwrap()
}

/// The state of Q0 is moved to Q2 with two results.
fn teleportation() -> QuantumCircuit {
    let steps = vec![
        gate("h1", &["q1"]),
        not("c1", "q2").controlled_by(["q1"]),
        not("c2", "q1").controlled_by(["q0"]),
        gate("h2", &["q0"]),
        QuantumStep::measure("m0", ["q0"]),
        QuantumStep::measure("m1", ["q1"]),
        gate("x", &["q2"]).controlled_by(["q1"]),
        gate("z", &["q2"]).controlled_by(["q0"]),
    ];
    let frames = vec![
        QuantumFrame::new("pair", "Shared pair", "h1", "c1"),
        QuantumFrame::new("result", "Measurement", "m0", "m1"),
    ];
    circuit(qubits(3), steps).framed(frames).unwrap()
}

fn column(circuit: &QuantumCircuit, step: &str) -> usize {
    circuit.column(&id(step)).expect("a column")
}

/// `QCI-010`: each step is as far to the left as its wires and those between its controls let it.
#[test]
fn qci010_steps_stand_in_the_first_free_column() {
    let circuit = circuit(
        qubits(4),
        vec![
            gate("a", &["q0"]),
            not("far", "q2").controlled_by(["q0"]),
            gate("between", &["q1"]),
            gate("after", &["q0"]),
            gate("free", &["q3"]),
            gate("next", &["q3"]),
            gate("wide", &["q1", "q3"]),
            gate("last", &["q2"]),
        ],
    );
    let first = column(&circuit, "a");
    let at = |step: &str| column(&circuit, step) - first;
    assert_eq!(at("far"), 1);
    assert_eq!(
        at("between"),
        2,
        "the line of the control runs over its wire"
    );
    assert_eq!(at("after"), 2);
    assert_eq!(at("free"), 0, "nothing stands on this wire");
    assert_eq!(at("next"), 1);
    assert_eq!(at("wide"), 3, "its first wire is free after two columns");
    assert_eq!(at("last"), 4, "it lies within the gate before it");
    assert_eq!(circuit.columns(), 5);
    assert!(circuit.column(&id("x")).is_none());
}

/// `QCI-011`: without a line or dots, both gates would share a column.
#[test]
fn qci011_no_step_moves_past_a_dividing_line_or_dots() {
    let of = |between: Option<QuantumStep>| {
        let mut steps = vec![gate("a", &["q0"])];
        steps.extend(between);
        steps.push(gate("b", &["q1"]));
        let circuit = circuit(qubits(2), steps);
        (column(&circuit, "a"), column(&circuit, "b"))
    };
    let (a, b) = of(None);
    assert_eq!(a, b);
    for between in [QuantumStep::slice("s", "S"), QuantumStep::omitted("s")] {
        let (a, b) = of(Some(between));
        assert!(a < b);
    }
    let drawing = drawn(&circuit(
        qubits(2),
        vec![
            gate("a", &["q0"]),
            QuantumStep::slice("s", "S"),
            gate("b", &["q1"]),
        ],
    ));
    let line = pen::middle(area(&drawing, "s"))[0];
    assert!(pen::right(area(&drawing, "a")) <= line && line <= area(&drawing, "b")[0]);
}

/// `QCI-012`, QJ1.1: one gate is on a wire beside the frame, others stand before and after it.
#[test]
fn qci012_journey_1_a_frame_encloses_its_steps_and_no_other() {
    let steps = vec![
        gate("before", &["q0"]),
        gate("first", &["q0"]),
        not("last", "q1").controlled_by(["q0"]),
        gate("after", &["q1"]),
        gate("beside", &["q2"]),
    ];
    let frame = vec![QuantumFrame::new("f", "Frame", "first", "last")];
    let framed = circuit(qubits(3), steps).framed(frame).unwrap();
    let all = [
        (
            framed,
            "f",
            vec!["first", "last"],
            vec!["before", "after", "beside"],
        ),
        (
            teleportation(),
            "pair",
            vec!["h1", "c1"],
            vec!["c2", "h2", "m0", "m1", "x", "z"],
        ),
        (
            teleportation(),
            "result",
            vec!["m0", "m1"],
            vec!["h1", "c1", "c2", "h2", "x", "z"],
        ),
    ];
    for (circuit, frame, own, others) in all {
        let drawing = drawn(&circuit);
        let rect = area(&drawing, frame);
        for step in own {
            assert!(
                pen::encloses(pen::grown(rect, 0.5), area(&drawing, step)),
                "{step}"
            );
        }
        for step in others {
            assert!(
                !pen::overlap(rect, area(&drawing, step)),
                "{step} is in {frame}"
            );
        }
    }
}

/// `QCI-013`.
#[test]
fn qci013_wrong_frames_are_refused_with_a_code() {
    let of = |frames: &[(&str, &str, &str)]| {
        let steps = vec![
            gate("a", &["q0"]),
            gate("b", &["q0"]),
            QuantumStep::slice("s", "S"),
            gate("c", &["q0"]),
        ];
        let frames = frames
            .iter()
            .map(|(id, from, to)| QuantumFrame::new(*id, "F", *from, *to));
        code(circuit(qubits(1), steps).framed(frames.collect()))
    };
    assert_eq!(of(&[("f", "a", "b"), ("g", "c", "c")]), "accepted");
    assert_eq!(
        of(&[("f", "s", "s")]),
        "invalid_domain",
        "no step on a wire"
    );
    assert_eq!(of(&[("f", "b", "a")]), "invalid_domain");
    assert_eq!(of(&[("f", "a", "b"), ("g", "b", "c")]), "invalid_domain");
    assert_eq!(of(&[("f", "a", "a"), ("f", "b", "b")]), "duplicate_id");
    assert_eq!(of(&[("a", "b", "b")]), "duplicate_id", "a step has it");
    assert_eq!(of(&[("q0", "b", "b")]), "duplicate_id", "a wire has it");
    assert_eq!(of(&[("f", "a", "x")]), "unknown_id");
}

/// How many lines a wire has at a place across the drawing.
fn lines_at(drawing: &Drawing, wire: &str, x: f32) -> usize {
    let y = pen::middle(area(drawing, wire))[1];
    let strokes = pen::strokes(drawing).into_iter();
    let level = strokes.flat_map(|(points, _)| points.windows(2).map(|p| [p[0], p[1]]));
    level
        .filter(|[a, b]| {
            (a[1] - b[1]).abs() < 0.1
                && (a[1] - y).abs() < 5.0
                && a[0].min(b[0]) < x
                && a[0].max(b[0]) > x
        })
        .count()
}

/// The place in the middle between two steps.
fn between(drawing: &Drawing, left: &str, right: &str) -> f32 {
    f32::midpoint(pen::right(area(drawing, left)), area(drawing, right)[0])
}

/// `QCI-020`, QJ1.2: Q0 is measured and then controls a gate; C has bits from the start; L is prepared
/// after the first gates and ends before the last one.
fn lives() -> QuantumCircuit {
    let mut wires = qubits(1);
    wires.push(QuantumWire::bit("c", "C"));
    wires.push(QuantumWire::qubit("l", "L").later());
    wires.push(QuantumWire::qubit("r", "R"));
    let slice = |n: u8| QuantumStep::slice(format!("s{n}"), format!("{n}"));
    let steps = vec![
        gate("a", &["q0"]),
        gate("b", &["q0"]),
        slice(1),
        QuantumStep::measure("m", ["q0"]),
        QuantumStep::prepare("p", "0", "l"),
        slice(2),
        gate("g", &["l"]),
        not("x", "r").controlled_by(["q0"]),
        slice(3),
        QuantumStep::discard("d", "l"),
        slice(4),
        gate("y", &["r"]),
        gate("z", &["r"]),
    ];
    circuit(wires, steps)
}

/// `QCI-020`: the model tells it for each column.
#[test]
fn qci020_a_wire_knows_what_it_carries() {
    let circuit = lives();
    let carries = |wire: &str, step: &str| circuit.carries(&id(wire), column(&circuit, step));
    assert_eq!(carries("q0", "a"), Some(Carries::Qubits));
    assert_eq!(carries("q0", "x"), Some(Carries::Bits));
    assert_eq!(carries("q0", "z"), Some(Carries::Bits));
    assert_eq!(carries("c", "a"), Some(Carries::Bits));
    assert_eq!(carries("l", "a"), Some(Carries::Nothing));
    assert_eq!(carries("l", "g"), Some(Carries::Qubits));
    assert_eq!(carries("l", "z"), Some(Carries::Nothing));
    assert_eq!(circuit.carries(&id("none"), 0), None);
}

/// `QCI-020`: a result that goes to another wire makes no bits of the measured one.
#[test]
fn qci020_a_result_that_goes_elsewhere_leaves_no_bits_on_the_wire() {
    let carries = |measure: QuantumStep| {
        let wires = vec![
            QuantumWire::qubit("q", "Q"),
            QuantumWire::bit("c", "C"),
            QuantumWire::qubit("r", "R"),
        ];
        let steps = vec![
            measure,
            QuantumStep::slice("s", "1"),
            gate("y", &["r"]),
            gate("z", &["r"]),
        ];
        let circuit = circuit(wires, steps);
        circuit.carries(&id("q"), column(&circuit, "z"))
    };
    let measure = || QuantumStep::measure("m", ["q"]);
    assert_eq!(carries(measure()), Some(Carries::Bits));
    assert_ne!(carries(measure().into_bit("c")), Some(Carries::Bits));
}

/// `QCI-020`: one line, two lines and none.
#[test]
fn qci020_journey_1_wires_have_as_many_lines_as_they_need() {
    let drawing = drawn(&lives());
    let (early, late) = (between(&drawing, "a", "b"), between(&drawing, "y", "z"));
    assert_eq!(lines_at(&drawing, "q0", early), 1);
    assert_eq!(lines_at(&drawing, "q0", late), 2);
    assert_eq!(lines_at(&drawing, "c", early), 2);
    assert_eq!(lines_at(&drawing, "c", late), 2);
    assert_eq!(lines_at(&drawing, "l", early), 0);
    assert_eq!(lines_at(&drawing, "l", late), 0);
    assert_eq!(lines_at(&drawing, "r", early), 1);
    let middle = pen::right(area(&drawing, "g")) + 2.0;
    assert_eq!(lines_at(&drawing, "l", middle), 1);
}

/// `QCI-021`, QJ3.1: each fault by itself.
#[test]
fn qci021_journey_3_steps_that_cannot_be_are_refused() {
    let wires = || {
        let mut all = qubits(2);
        all.push(QuantumWire::bit("c", "C"));
        all.push(QuantumWire::qubit("l", "L").later());
        all
    };
    let of = |steps: Vec<QuantumStep>| code(QuantumCircuit::new(wires(), steps));
    let none: [&str; 0] = [];
    for (name, steps) in [
        ("no wire", vec![gate("a", &[])]),
        ("no wire", vec![QuantumStep::not("a", none)]),
        ("not prepared", vec![gate("a", &["l"])]),
        (
            "ended",
            vec![QuantumStep::discard("d", "q0"), gate("a", &["q0"])],
        ),
        (
            "a control that ended",
            vec![
                QuantumStep::discard("d", "q0"),
                gate("a", &["q1"]).controlled_by(["q0"]),
            ],
        ),
        (
            "a dividing line",
            vec![QuantumStep::slice("s", "S").controlled_by(["q0"])],
        ),
        (
            "an end",
            vec![QuantumStep::discard("d", "q0").controlled_by(["q1"])],
        ),
        (
            "no bits",
            vec![QuantumStep::measure("m", ["q0"]).into_bit("q1")],
        ),
    ] {
        assert_eq!(of(steps), "invalid_domain", "{name}");
    }
    for steps in [
        vec![gate("a", &["q0", "q0"])],
        vec![gate("a", &["q0"]).controlled_by(["q0"])],
        vec![QuantumStep::swap("a", "q0", "q0")],
    ] {
        // Both codes of the contract fit a wire that is named twice.
        assert!(["invalid_domain", "duplicate_id"].contains(&of(steps)));
    }
    assert_eq!(
        of(vec![gate("a", &["q0"]), gate("a", &["q1"])]),
        "duplicate_id"
    );
    assert_eq!(
        of(vec![gate("q1", &["q0"])]),
        "duplicate_id",
        "a wire has it"
    );
    assert_eq!(of(vec![gate("a", &["x"])]), "unknown_id");
    assert_eq!(
        of(vec![gate("a", &["q0"]).controlled_by(["x"])]),
        "unknown_id"
    );
    assert_eq!(
        of(vec![QuantumStep::measure("m", ["q0"]).into_bit("x")]),
        "unknown_id"
    );
    let twice = vec![QuantumWire::qubit("a", "A"), QuantumWire::bit("a", "B")];
    assert_eq!(code(QuantumCircuit::new(twice, vec![])), "duplicate_id");
    let good = vec![QuantumStep::measure("m", ["q0"]).into_bit("c")];
    assert_eq!(of(good), "accepted");
    let brackets = vec![QuantumBracket::before("B", "q0", "x")];
    assert_eq!(
        code(circuit(wires(), vec![]).bracketed(brackets)),
        "unknown_id"
    );
}

/// A controlled gate for each number, from wire to wire.
fn many(wires: usize, steps: usize) -> Result<QuantumCircuit, ModelError> {
    let steps = (0..steps).map(|n| {
        let wire = n % (wires - 1);
        gate(&format!("g{n}"), &[&format!("q{wire}")]).controlled_by([format!("q{}", wire + 1)])
    });
    QuantumCircuit::new(qubits(wires), steps.collect())
}

/// `QCI-022`: each limit exactly, and one more. A gate on all of 100 wires has 100 links.
#[test]
fn qci022_more_than_a_limit_is_refused() {
    assert_eq!((MOST_QUANTUM_WIRES, MOST_QUANTUM_STEPS), (100, 2_000));
    assert_eq!((MOST_QUANTUM_LINKS, MOST_QUANTUM_FRAMES), (8_000, 200));
    assert_eq!(code(many(100, 2_000)), "accepted");
    assert_eq!(code(many(101, 0)), "limit_exceeded");
    assert_eq!(code(many(100, 2_001)), "limit_exceeded");
    let all: Vec<_> = (0..100).map(|n| format!("q{n}")).collect();
    let links = |more: usize| {
        let mut steps: Vec<_> = (0..80)
            .map(|n| QuantumStep::gate(format!("g{n}"), "U", all.clone()))
            .collect();
        steps.extend((0..more).map(|n| gate(&format!("h{n}"), &["q0"])));
        code(QuantumCircuit::new(qubits(100), steps))
    };
    assert_eq!((links(0), links(1)), ("accepted", "limit_exceeded"));
    // The 98 wires within a gate from the first to the last one count as well: 81 times 100 is too much.
    let across = (0..81).map(|n| gate(&format!("g{n}"), &["q0", "q99"]));
    assert_eq!(
        code(QuantumCircuit::new(qubits(100), across.collect())),
        "limit_exceeded"
    );
    let frames = |count: usize| {
        let frames = (0..count)
            .map(|n| QuantumFrame::new(format!("f{n}"), "F", format!("g{n}"), format!("g{n}")));
        code(many(10, 300).unwrap().framed(frames.collect()))
    };
    assert_eq!((frames(200), frames(201)), ("accepted", "limit_exceeded"));
    let brackets = |count: usize| {
        let brackets = vec![QuantumBracket::after("B", "q0", "q1"); count];
        code(many(10, 1).unwrap().bracketed(brackets))
    };
    assert_eq!(
        (brackets(200), brackets(201)),
        ("accepted", "limit_exceeded")
    );
}

/// `QCI-023`: 100 wires, 2,000 steps, 200 frames and 200 brackets.
#[test]
fn qci023_the_largest_circuit_is_drawn_whole() {
    let frames =
        (0..200).map(|n| QuantumFrame::new(format!("f{n}"), "F", format!("g{n}"), format!("g{n}")));
    let bracket = |n: usize| {
        let (from, to) = (format!("q{}", n % 99), format!("q{}", n % 99 + 1));
        if n < 100 {
            QuantumBracket::before("B", from, to)
        } else {
            QuantumBracket::after("B", from, to)
        }
    };
    let circuit = many(100, 2_000).unwrap().framed(frames.collect()).unwrap();
    let circuit = circuit.bracketed((0..200).map(bracket).collect()).unwrap();
    pen::assert_whole(&drawn(&circuit), 100 + 2_000 + 200);
}

/// `QCI-030`: names of many letters, notes and controls.
#[test]
fn qci030_steps_and_texts_keep_apart() {
    let steps = vec![
        gate("a long name", &["q0"]),
        gate("b", &["q1"]).noted("a note that is longer than its gate"),
        gate("another long name", &["q0", "q1"]).controlled_by(["q2"]),
        QuantumStep::phase("p", "3/4", "q2").controlled_by(["q0"]),
        QuantumStep::swap("s", "q0", "q2"),
        QuantumStep::measure("m", ["q1"]).noted("result"),
    ];
    let names: Vec<_> = steps.iter().map(|s| s.id().as_str().to_owned()).collect();
    let brackets = vec![
        QuantumBracket::before("Input", "q0", "q1"),
        QuantumBracket::after("Output", "q0", "q2"),
    ];
    let circuit = circuit(qubits(3), steps).bracketed(brackets).unwrap();
    for (circuit, names) in [
        (circuit, names),
        (
            teleportation(),
            ["h1", "c1", "c2", "h2", "m0", "m1", "x", "z"]
                .map(str::to_owned)
                .to_vec(),
        ),
    ] {
        let drawing = drawn(&circuit);
        let areas: Vec<(String, Rect)> = names
            .iter()
            .map(|name| (name.clone(), area(&drawing, name)))
            .collect();
        pen::assert_apart(&areas);
        pen::assert_apart(&texts(&drawing));
    }
}

/// `QCI-031`: three dividing lines close to each other with long names.
#[test]
fn qci031_names_of_dividing_lines_stand_on_one_line_and_apart() {
    let names = ["the first state", "the second state", "the third state"];
    let mut steps = Vec::new();
    for (n, name) in names.iter().enumerate() {
        steps.push(gate(&format!("g{n}"), &["q0"]));
        steps.push(QuantumStep::slice(format!("s{n}"), *name));
    }
    let drawing = drawn(&circuit(qubits(2), steps));
    let rects = names.map(|name| ((*name).to_owned(), pen::text(&drawing, name)));
    for (_, rect) in &rects {
        assert!((rect[1] - rects[0].1[1]).abs() < 0.5);
    }
    pen::assert_apart(&rects);
}

/// Whether the dot at a place is full, if there is one: drawn as a shape or as the end of a line.
fn dot(drawing: &Drawing, at: Point) -> Option<bool> {
    for (points, paint) in pen::shapes(drawing) {
        if pen::inside(at, &points) && pen::bounds(&points)[2] < 16.0 {
            return Some(paint.fill.is_some_and(|ink| ink.tone != Tone::Ground));
        }
    }
    for (points, stroke) in pen::strokes(drawing) {
        let ends = [
            (points[0], stroke.tips[0]),
            (points[points.len() - 1], stroke.tips[1]),
        ];
        for (end, tip) in ends {
            if pen::distance(end, at) < 6.0 && matches!(tip, Tip::Dot | Tip::Ring) {
                return Some(matches!(tip, Tip::Dot));
            }
        }
    }
    None
}

/// The upright lines between two wires at a step.
fn upright(drawing: &Drawing, step: &str, wires: [&str; 2]) -> usize {
    let x = pen::middle(area(drawing, step))[0];
    let [a, b] = wires.map(|wire| pen::middle(area(drawing, wire))[1]);
    let y = f32::midpoint(a, b);
    let strokes = pen::strokes(drawing).into_iter();
    let pieces = strokes.flat_map(|(points, _)| points.windows(2).map(|p| [p[0], p[1]]));
    pieces
        .filter(|[a, b]| {
            (a[0] - b[0]).abs() < 0.1
                && (a[0] - x).abs() < 6.0
                && a[1].min(b[1]) < y
                && a[1].max(b[1]) > y
        })
        .count()
}

/// `QCI-032`, QJ1.2: two lines for bits, one for qubits; a full dot for 1 and an open one for 0.
#[test]
fn qci032_journey_1_controls_tell_bits_and_their_value() {
    for (wire, lines) in [
        (QuantumWire::qubit("c", "C"), 1),
        (QuantumWire::bit("c", "C"), 2),
    ] {
        for one in [true, false] {
            let step = gate("g", &["q0"]);
            let step = if one {
                step.controlled_by(["c"])
            } else {
                step.controlled_by_zero(["c"])
            };
            let drawing = drawn(&circuit(
                vec![wire.clone(), qubits(1).remove(0)],
                vec![step],
            ));
            assert_eq!(upright(&drawing, "g", ["c", "q0"]), lines);
            let at = [
                pen::middle(area(&drawing, "g"))[0],
                pen::middle(area(&drawing, "c"))[1],
            ];
            assert_eq!(dot(&drawing, at), Some(one), "{lines} lines");
        }
    }
}

/// `QCI-033`: a gate and a measurement on the outer two of three wires.
#[test]
fn qci033_a_wire_runs_through_a_box_that_does_not_act_on_it() {
    for step in [
        gate("u", &["q0", "q2"]),
        QuantumStep::measure("u", ["q0", "q2"]),
    ] {
        let drawing = drawn(&circuit(qubits(3), vec![step]));
        let room = area(&drawing, "u");
        let y = pen::middle(area(&drawing, "q1"))[1];
        for part in [0.25, 0.75] {
            let at = [room[0] + room[2] * part, y];
            let drawn = drawing.marks().iter().rposition(
                |mark| matches!(mark, Mark::Line { points, .. } if pen::away(at, points) < 0.6),
            );
            let wire = drawn.expect("the wire ends at the box");
            let hides = |mark: &Mark| match mark {
                Mark::Box { rect, paint, .. } => {
                    pen::holds(*rect, at) && paint.fill.is_some_and(|ink| !ink.clear)
                }
                Mark::Outline { points, paint } => {
                    pen::inside(at, points) && paint.fill.is_some_and(|ink| !ink.clear)
                }
                _ => false,
            };
            assert!(
                !drawing.marks()[wire..].iter().any(hides),
                "the box hides the wire"
            );
        }
        for (words, rect) in texts(&drawing) {
            let in_box = pen::encloses(room, rect);
            assert!(
                !in_box || rect[1] >= y || pen::bottom(rect) <= y,
                "{words} on the wire"
            );
        }
    }
}

/// `QCI-034`: the box lies on Q1 only; Q0 controls it and Q2 is beside it. A fraction makes it high.
#[test]
fn qci034_a_box_keeps_off_other_wires() {
    const HIGH: &str = "$\\frac{a}{b}$";
    let step = QuantumStep::gate("u", HIGH, ["q1"]).controlled_by(["q0"]);
    let plain = gate("v", &["q1"]).controlled_by_zero(["q2"]);
    let drawing = pen::drawn_with_formulas(&circuit(qubits(3), vec![step, plain]).formulas());
    for name in [HIGH, "V"] {
        let middle = pen::middle(pen::text(&drawing, name));
        let shape = pen::bounds(&pen::shape_around(&drawing, middle));
        for wire in ["q0", "q2"] {
            let y = pen::middle(area(&drawing, wire))[1];
            assert!(
                y < shape[1] - 1.0 || y > pen::bottom(shape) + 1.0,
                "{name} on {wire}"
            );
        }
    }
}

/// `QCI-035`: brackets over four and over two wires at each side.
#[test]
fn qci035_the_shorter_bracket_stands_next_to_the_wires() {
    let brackets = vec![
        QuantumBracket::before("All", "q0", "q3"),
        QuantumBracket::before("Two", "q0", "q1"),
        QuantumBracket::after("Every", "q0", "q3"),
        QuantumBracket::after("Pair", "q2", "q3"),
    ];
    let circuit = circuit(qubits(4), vec![gate("a", &["q0"])])
        .bracketed(brackets)
        .unwrap();
    let drawing = drawn(&circuit);
    let rect = |words: &str| pen::text(&drawing, words);
    assert!(pen::right(rect("All")) <= rect("Two")[0]);
    assert!(pen::right(rect("Two")) <= area(&drawing, "a")[0]);
    assert!(pen::right(rect("Pair")) <= rect("Every")[0]);
    assert!(pen::right(area(&drawing, "a")) <= rect("Pair")[0]);
}

/// `QCI-040`, QJ2.1.
#[test]
fn qci040_journey_2_wires_and_steps_say_what_they_are() {
    let wires = vec![
        QuantumWire::qubit("q0", "Alice"),
        QuantumWire::bit("c", "Carol"),
        QuantumWire::qubit("q1", "Bob"),
    ];
    let steps = vec![
        gate("first", &["q0"]),
        gate("second", &["q1"]).controlled_by(["q0"]),
        gate("third", &["q1"]).controlled_by_zero(["q0"]),
        QuantumStep::measure("m", ["q0"]).into_bit("c"),
    ];
    let drawing = drawn(&circuit(wires, steps));
    let words = |name: &str| said(pen::part(&drawing, name));
    let alice = words("q0");
    for step in ["Alice", "FIRST", "SECOND", "THIRD"] {
        assert!(alice.contains(step), "{step} is not in {alice}");
    }
    assert!(!words("q1").contains("FIRST"));
    for name in ["SECOND", "Bob", "Alice"] {
        assert!(words("second").contains(name), "{}", words("second"));
    }
    let (one, zero) = (words("second"), words("third"));
    assert_ne!(one.replace("SECOND", ""), zero.replace("THIRD", ""));
    assert!(words("m").contains("Alice") && words("m").contains("Carol"));

    let of = |wire| said(pen::part(&drawn(&circuit(vec![wire], vec![])), "w"));
    assert_ne!(
        of(QuantumWire::qubit("w", "W")),
        of(QuantumWire::bit("w", "W"))
    );
    let plain = vec![
        QuantumStep::gate("a", "H", ["q0"]),
        QuantumStep::gate("b", "H", ["q0"]),
    ];
    let drawing = drawn(&circuit(qubits(1), plain));
    let words = |name: &str| said(pen::part(&drawing, name));
    assert_ne!(words("a"), words("b"), "the columns are not told");
}

/// `QCI-040`: two wires that are both called Q, each with the same gate in the same column. The contract does
/// not say whether the numbers begin at 0 or at 1.
#[test]
fn qci040_wires_with_the_same_name_are_told_by_their_number() {
    let wires = vec![QuantumWire::qubit("a", "Q"), QuantumWire::qubit("b", "Q")];
    let steps = vec![
        QuantumStep::gate("g", "H", ["a"]),
        QuantumStep::gate("h", "H", ["b"]),
    ];
    let drawing = drawn(&circuit(wires, steps));
    let words = |name: &str| said(pen::part(&drawing, name));
    assert_ne!(words("a"), words("b"));
    assert_ne!(words("g"), words("h"));
    for name in ["a", "b"] {
        let words = words(name);
        assert!(words.contains(|c: char| c.is_ascii_digit()), "{words}");
    }
}

/// `QCI-041`: in the middle of a gate, then on the wire halfway to the next one.
#[test]
fn qci041_a_press_selects_the_step_or_the_wire() {
    let circuit = circuit(qubits(1), vec![gate("a", &["q0"]), gate("b", &["q0"])]);
    let mut rt = window::open(circuit, (900.0, 400.0));
    let spot = |[x, y]: Point| [x - 1.0, y - 1.0, 2.0, 2.0];
    let (a, b) = (window::place(&rt, "a"), window::place(&rt, "b"));
    support::tap(&mut rt, spot(pen::middle(a)), 1.0);
    support::settle(&mut rt);
    assert_eq!(window::selected(&rt).as_deref(), Some("a"));
    let beside = [f32::midpoint(pen::right(a), b[0]), pen::middle(a)[1]];
    support::tap(&mut rt, spot(beside), 5.0);
    support::settle(&mut rt);
    assert_eq!(window::selected(&rt).as_deref(), Some("q0"));
}

/// `QCI-042`.
#[test]
fn qci042_a_circuit_without_wires_is_an_empty_drawing() {
    let circuit = circuit(vec![], vec![]);
    let drawing = drawn(&circuit);
    assert!(drawing.parts().is_empty() && drawing.marks().is_empty());
    assert_eq!(circuit.columns(), 0);
}

/// `QCI-043`, QJ2.1: three wires, two frames and eight steps.
#[test]
fn qci043_journey_2_every_part_is_reached_by_keyboard() {
    let parts: Vec<_> = [
        "q0", "q1", "q2", "pair", "result", "h1", "c1", "c2", "h2", "m0", "m1", "x", "z",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut rt = window::open(teleportation(), (1_000.0, 600.0));
    window::assert_all_reached(&mut rt, &parts);
}

/// `QCI-044`: all kinds of steps, wires, frames and brackets.
#[test]
fn qci044_texts_are_there_in_german() {
    let mut wires = qubits(3);
    wires.extend([
        QuantumWire::bit("c", "C"),
        QuantumWire::qubit("l", "L").later(),
        QuantumWire::omitted("o"),
    ]);
    let steps = vec![
        gate("a", &["q0", "q2"]).controlled_by(["q1"]),
        QuantumStep::phase("p", "x", "q0").controlled_by_zero(["q1"]),
        QuantumStep::swap("s", "q0", "q1"),
        QuantumStep::slice("line", "S"),
        QuantumStep::omitted("dots"),
        QuantumStep::prepare("new", "0", "l"),
        QuantumStep::measure("m", ["q0"]).into_bit("c"),
        QuantumStep::discard("d", "q2"),
        not("n", "q1"),
    ];
    let circuit = circuit(wires, steps);
    let circuit = circuit
        .framed(vec![QuantumFrame::new("f", "F", "s", "s")])
        .unwrap();
    pen::assert_german(&circuit);
    pen::assert_german(&teleportation());
}
