//! Tests of the places, the carried values and the checks of quantum circuits
//! (`quantum-circuits@v1`).

use super::super::tests::{measure, number};
use super::*;
use crate::model::drawing::{Area, Drawing, Mark, Picture, Sketch, Spacing};

/// The least room for a curly bracket.
const BRACKET_ROOM: f32 = 9.0;

fn wires(count: usize) -> Vec<QuantumWire> {
    let wires = (0..count).map(|n| QuantumWire::qubit(format!("q{n}"), format!("q{n}")));
    wires.collect()
}

fn h(id: &str, on: &str) -> QuantumStep {
    QuantumStep::gate(id, "H", [on])
}

fn cnot(id: &str, control: &str, on: &str) -> QuantumStep {
    QuantumStep::not(id, [on]).controlled_by([control])
}

fn made(wires: Vec<QuantumWire>, steps: Vec<QuantumStep>) -> QuantumCircuit {
    QuantumCircuit::new(wires, steps).unwrap()
}

fn columns(circuit: &QuantumCircuit) -> Vec<usize> {
    let steps = circuit.steps().iter();
    steps.map(|s| circuit.column(s.id()).unwrap()).collect()
}

fn drawn(circuit: &QuantumCircuit) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    circuit.sketch(&mut pen);
    let drawing = pen.finish();
    assert!(!drawing.is_cut());
    drawing
}

fn bounds(drawing: &Drawing, id: &str) -> [f32; 4] {
    let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
    part.unwrap().area.bounds()
}

fn detail<'d>(drawing: &'d Drawing, id: &str) -> &'d str {
    let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
    &part.unwrap().detail
}

/// Whether two boxes share an area.
fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    let apart = |i: usize| a[i] + a[i + 2] <= b[i] + 0.01 || b[i] + b[i + 2] <= a[i] + 0.01;
    !apart(0) && !apart(1)
}

#[test]
fn qci010_steps_move_left_as_far_as_their_wires_allow() {
    let steps = vec![
        h("a", "q0"),
        h("b", "q2"),
        cnot("c", "q0", "q2"),
        // Between the wires of c, so it cannot stand in the same column.
        h("d", "q1"),
        h("e", "q3"),
    ];
    let circuit = made(wires(4), steps);
    assert_eq!(columns(&circuit), [0, 0, 1, 2, 0]);
    assert_eq!(circuit.columns(), 3);
}

#[test]
fn qci011_nothing_moves_past_a_dividing_line() {
    let steps = vec![
        h("a", "q0"),
        QuantumStep::slice("s", "Then"),
        h("b", "q1"),
        QuantumStep::omitted("dots"),
        h("c", "q0"),
    ];
    assert_eq!(columns(&made(wires(2), steps)), [0, 1, 2, 3, 4]);
}

#[test]
fn qci012_a_frame_holds_only_its_own_steps() {
    let steps = vec![
        h("before", "q0"),
        h("a", "q1"),
        cnot("b", "q0", "q1"),
        h("after", "q0"),
        h("beside", "q2"),
    ];
    let circuit = made(wires(3), steps);
    let frame = || vec![QuantumFrame::new("f", "Pair", "a", "b")];
    let framed = circuit.framed(frame()).unwrap();
    // Without the frame, a would stand below the step before it.
    assert_eq!(columns(&framed), [0, 1, 2, 3, 0]);
    let drawing = drawn(&framed);
    let around = bounds(&drawing, "f");
    for (id, inside) in [
        ("a", true),
        ("b", true),
        ("before", false),
        ("after", false),
        ("beside", false),
    ] {
        assert_eq!(meet(around, bounds(&drawing, id)), inside, "{id}");
    }
}

#[test]
fn qci013_frames_that_cannot_be_are_refused() {
    let steps = || {
        vec![
            h("a", "q0"),
            h("b", "q0"),
            h("c", "q0"),
            QuantumStep::slice("s", ""),
        ]
    };
    let framed = |frames: Vec<QuantumFrame>| made(wires(1), steps()).framed(frames);
    let frame = |id: &str, a: &str, b: &str| QuantumFrame::new(id, "", a, b);
    let invalid = Err(ModelError::InvalidDomain);
    assert_eq!(framed(vec![frame("f", "b", "a")]), invalid);
    assert_eq!(framed(vec![frame("f", "s", "s")]), invalid);
    let shared = vec![frame("f", "a", "b"), frame("g", "b", "c")];
    assert_eq!(framed(shared), invalid);
    for taken in ["a", "q0"] {
        let twice = framed(vec![frame(taken, "a", "b")]);
        assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    }
    let unknown = framed(vec![frame("f", "a", "z")]);
    assert!(matches!(unknown, Err(ModelError::UnknownId { .. })));
    let many = (0..=MOST_QUANTUM_FRAMES).map(|n| frame(&format!("f{n}"), "a", "a"));
    let many = framed(many.collect());
    assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
}

#[test]
fn qci020_a_measured_wire_carries_bits() {
    let mut wires = wires(2);
    wires.push(QuantumWire::bit("c", "c"));
    wires.push(QuantumWire::qubit("late", "").later());
    let steps = vec![
        QuantumStep::measure("m", ["q0"]),
        QuantumStep::measure("n", ["q1"]).into_bit("c"),
        QuantumStep::prepare("p", "|0⟩", "late"),
        QuantumStep::discard("d", "q1"),
    ];
    let circuit = made(wires, steps);
    let carries = |wire: &str| {
        let ends = [0, circuit.columns()];
        ends.map(|column| circuit.carries(&Id::new(wire), column).unwrap())
    };
    assert_eq!(carries("q0"), [Carries::Qubits, Carries::Bits]);
    assert_eq!(carries("q1"), [Carries::Qubits, Carries::Nothing]);
    assert_eq!(carries("c"), [Carries::Bits, Carries::Bits]);
    assert_eq!(carries("late"), [Carries::Nothing, Carries::Qubits]);
}

#[test]
fn qci021_steps_that_cannot_be_are_refused() {
    let mut own = wires(3);
    own.push(QuantumWire::bit("c", "c"));
    own.push(QuantumWire::omitted("more"));
    let refused = |steps: Vec<QuantumStep>| QuantumCircuit::new(own.clone(), steps).unwrap_err();
    let none: [&str; 0] = [];
    for steps in [
        vec![QuantumStep::gate("g", "G", none)],
        vec![QuantumStep::gate("g", "G", ["q0", "q0"])],
        vec![cnot("g", "q0", "q0")],
        vec![QuantumStep::swap("g", "q0", "q0")],
        vec![h("g", "more")],
        vec![h("g", "q0").into_bit("c")],
        vec![QuantumStep::measure("g", ["q0"]).into_bit("q1")],
        vec![QuantumStep::slice("g", "").controlled_by(["q0"])],
        vec![QuantumStep::prepare("g", "", "q0").controlled_by(["q1"])],
        vec![QuantumStep::discard("d", "q0"), h("g", "q0")],
        vec![QuantumStep::discard("d", "q0"), cnot("g", "q0", "q1")],
    ] {
        assert_eq!(
            refused(steps.clone()),
            ModelError::InvalidDomain,
            "{steps:?}"
        );
    }
    let unknown = refused(vec![h("g", "q9")]);
    assert!(matches!(unknown, ModelError::UnknownId { .. }));
    for twice in [vec![h("g", "q0"), h("g", "q1")], vec![h("q0", "q0")]] {
        assert!(matches!(refused(twice), ModelError::DuplicateId { .. }));
    }
    let empty = QuantumCircuit::new(Vec::new(), vec![QuantumStep::slice("s", "")]);
    assert_eq!(empty, Err(ModelError::InvalidDomain));
}

#[test]
fn qci022_too_much_is_refused() {
    let limited = |wires, steps| {
        let made = QuantumCircuit::new(wires, steps);
        assert!(matches!(made, Err(ModelError::LimitExceeded { .. })));
    };
    limited(wires(MOST_QUANTUM_WIRES + 1), Vec::new());
    let steps = (0..=MOST_QUANTUM_STEPS).map(|n| h(&n.to_string(), "q0"));
    limited(wires(1), steps.collect());
    // Few wires are named, but many run through the boxes.
    let tall = (0..200).map(|n| QuantumStep::gate(n.to_string(), "U", ["q0", "q99"]));
    limited(wires(100), tall.collect());
    let results = (0..200).map(|n| QuantumStep::measure(n.to_string(), ["q0", "q99"]));
    limited(wires(100), results.collect());
    let dots = (0..200).map(|n| QuantumStep::omitted(n.to_string()));
    limited(wires(100), dots.collect());
    let endless = std::iter::repeat("q0");
    limited(wires(1), vec![QuantumStep::gate("g", "U", endless)]);
}

#[test]
fn qci023_the_largest_circuits_are_drawn_whole() {
    let turn = |n: usize| {
        let [a, b] = [n % 100, (n * 7 + 1) % 100].map(|q| format!("q{q}"));
        if a == b {
            h(&n.to_string(), &a)
        } else {
            cnot(&n.to_string(), &a, &b)
        }
    };
    let steps = (0..MOST_QUANTUM_STEPS).map(turn).collect();
    drawn(&made(wires(100), steps));
    let tall = (0..80).map(|n| QuantumStep::gate(n.to_string(), "U", ["q0", "q99"]));
    drawn(&made(wires(100), tall.collect()));
    let results = (0..80).map(|n| QuantumStep::measure(n.to_string(), ["q0", "q99"]));
    drawn(&made(wires(100), results.collect()));
    let dots = (0..80).map(|n| QuantumStep::omitted(n.to_string()));
    drawn(&made(wires(100), dots.collect()));
}

#[test]
fn qci030_nothing_lies_on_something_else() {
    let steps = vec![
        QuantumStep::gate("long", "A gate with a long name", ["q0"]).noted("a note above it"),
        QuantumStep::phase("p", "a wide angle", "q0"),
        cnot("c", "q0", "q3"),
        QuantumStep::gate("g", "U", ["q0", "q2"]).ports(["x", "y"], ["x", "y and f(x)"]),
        h("h", "q1"),
        QuantumStep::measure("m", ["q3"]),
        QuantumStep::swap("s", "q1", "q2").noted("swap"),
    ];
    let circuit = made(wires(4), steps);
    let frames = vec![QuantumFrame::new(
        "f",
        "A name that is wider than it",
        "s",
        "s",
    )];
    let drawing = drawn(&circuit.framed(frames).unwrap());
    let steps = ["long", "p", "c", "g", "h", "m", "s"];
    for (n, a) in steps.iter().enumerate() {
        for b in &steps[n + 1..] {
            let [a, b] = [a, b].map(|id| bounds(&drawing, id));
            assert!(!meet(a, b), "{a:?} {b:?}");
        }
    }
    let texts = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { rect, words, .. } => Some((*rect, words)),
        _ => None,
    });
    let texts: Vec<_> = texts.collect();
    for (n, (a, first)) in texts.iter().enumerate() {
        for (b, second) in &texts[n + 1..] {
            assert!(!meet(*a, *b), "{first} and {second}");
        }
    }
}

#[test]
fn qci031_names_of_dividing_lines_stay_apart() {
    let slices = ["The first long name", "The second long name", "Third"];
    let steps = slices.map(|name| QuantumStep::slice(name, name));
    let drawing = drawn(&made(wires(2), steps.into()));
    let texts = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { rect, words, .. } if slices.contains(&words.as_str()) => Some(*rect),
        _ => None,
    });
    let texts: Vec<_> = texts.collect();
    assert_eq!(texts.len(), 3);
    assert!(texts.windows(2).all(|pair| !meet(pair[0], pair[1])));
}

/// Lines straight down or up, by their place, within the box of a step.
fn upright(drawing: &Drawing, id: &str) -> usize {
    let own = bounds(drawing, id);
    let lines = drawing.marks().iter().filter(|mark| match mark {
        Mark::Line { points, .. } => {
            let [a, b] = [points[0], points[points.len() - 1]];
            let long = (a[1] - b[1]).abs() > 25.0;
            a[0] == b[0] && long && a[0] > own[0] && a[0] < own[0] + own[2]
        }
        _ => false,
    });
    lines.count()
}

#[test]
fn qci032_a_control_with_bits_has_two_lines() {
    let mut wires = wires(1);
    wires.push(QuantumWire::bit("c", "c"));
    wires.push(QuantumWire::qubit("t", "t"));
    let steps = vec![cnot("one", "q0", "t"), cnot("two", "c", "t")];
    let drawing = drawn(&made(wires, steps));
    assert_eq!(upright(&drawing, "one"), 1);
    assert_eq!(upright(&drawing, "two"), 2);
}

#[test]
fn qci033_a_wire_that_a_gate_leaves_alone_runs_through_it() {
    let on = |wires: &[&str]| QuantumStep::gate("g", "U", wires.iter().copied());
    let through = |step: QuantumStep| {
        let drawing = drawn(&made(wires(3), vec![step]));
        let boxed = drawing
            .marks()
            .iter()
            .position(|m| matches!(m, Mark::Box { .. }));
        let above = &drawing.marks()[boxed.unwrap()..];
        let name = above.iter().find_map(|mark| match mark {
            Mark::Text { rect, .. } => Some(*rect),
            _ => None,
        });
        let [_, top, _, high] = name.unwrap();
        let lines = above.iter().filter_map(|mark| match mark {
            Mark::Line { points, .. } => Some(points[0][1]),
            _ => None,
        });
        let lines: Vec<f32> = lines.collect();
        assert!(lines.iter().all(|y| *y < top || *y > top + high));
        lines.len()
    };
    assert_eq!(through(on(&["q0", "q2"])), 1);
    assert_eq!(through(on(&["q0", "q1", "q2"])), 0);
}

#[test]
fn qci033_a_wire_that_a_measurement_leaves_alone_runs_through_it() {
    let lines = |on: &[&str]| {
        let step = QuantumStep::measure("m", on.iter().copied());
        let drawing = drawn(&made(wires(3), vec![step]));
        let marks = drawing.marks();
        let at = marks.iter().position(|m| matches!(m, Mark::Box { .. }));
        let [Mark::Box { rect, .. }, inside @ ..] = &marks[at.unwrap()..] else {
            unreachable!()
        };
        let [left, _, wide, _] = *rect;
        let flat = |points: &[[f32; 2]]| {
            points.len() == 2 && points[0] == [left, points[1][1]] && points[1][0] == left + wide
        };
        let wire = inside.iter().find_map(|mark| match mark {
            Mark::Line { points, .. } if flat(points) => Some(points[0][1]),
            _ => None,
        });
        // The sign of the measurement keeps off that wire.
        for mark in inside {
            if let (Mark::Line { points, .. }, Some(y)) = (mark, wire)
                && points[0][0] > left
                && points.iter().all(|p| p[0] < left + wide)
            {
                let above = points.iter().all(|p| p[1] < y);
                assert!(above || points.iter().all(|p| p[1] > y));
            }
        }
        wire
    };
    assert!(lines(&["q0", "q2"]).is_some());
    assert!(lines(&["q0", "q1", "q2"]).is_none());
}

#[test]
fn qci034_a_tall_gate_keeps_off_the_wires_of_its_controls() {
    // As high as a matrix with several rows.
    let tall = |words: &str, style| match words {
        "tall" => [40.0, 120.0],
        _ => measure(words, style),
    };
    for control in ["q0", "q2"] {
        let gate = QuantumStep::gate("g", "tall", ["q1"]).controlled_by([control]);
        let circuit = made(wires(3), vec![gate]);
        let mut pen = Sketch::new(&tall, &number, Spacing::default());
        circuit.sketch(&mut pen);
        let drawing = pen.finish();
        let boxed = drawing.marks().iter().find_map(|mark| match mark {
            Mark::Box { rect, .. } => Some(*rect),
            _ => None,
        });
        let [_, top, _, high] = boxed.unwrap();
        for id in ["q0", "q2"] {
            let [_, y, _, h] = bounds(&drawing, id);
            assert!(y + h < top || y > top + high, "{control}, {id}");
        }
    }
}

#[test]
fn qci035_brackets_on_the_same_wires_stand_side_by_side() {
    let brackets = vec![
        QuantumBracket::before("long", "q0", "q2"),
        QuantumBracket::before("short", "q0", "q1"),
        QuantumBracket::after("other", "q0", "q2"),
    ];
    let circuit = made(wires(3), vec![h("a", "q0")]);
    let drawing = drawn(&circuit.bracketed(brackets).unwrap());
    let place = |name: &str| {
        let texts = drawing.marks().iter().find_map(|mark| match mark {
            Mark::Text { rect, words, .. } if words == name => Some(*rect),
            _ => None,
        });
        texts.unwrap()
    };
    let (long, short) = (place("long"), place("short"));
    assert!(long[0] + long[2] + BRACKET_ROOM < short[0]);
}

#[test]
fn qci040_every_part_says_what_it_does() {
    let mut own = vec![
        QuantumWire::qubit("a", "|0⟩").ending("|1⟩"),
        QuantumWire::qubit("b", "|0⟩"),
        QuantumWire::qubit("t", "").many("n"),
        QuantumWire::bit("c", "c"),
    ];
    own.push(QuantumWire::omitted("more"));
    let steps = vec![
        cnot("x", "a", "t").controlled_by_zero(["b"]),
        QuantumStep::measure("m", ["b"])
            .into_bit("c")
            .noted("Z basis"),
    ];
    let circuit = made(own, steps);
    let circuit = circuit.framed(vec![QuantumFrame::new("f", "All", "x", "m")]);
    let drawing = drawn(&circuit.unwrap());
    assert_eq!(drawing.summary(), "Qubits: 3, bits: 1, steps: 2");
    let said = [
        ("a", "carries a qubit; runs through NOT gate; ends as |1⟩"),
        ("t", "carries a qubit; n wires; runs through NOT gate"),
        ("more", ""),
        ("f", "frames 2 steps"),
        (
            "x",
            "acts on Wire 3; where |0⟩ on wire 1 is 1; where |0⟩ on wire 2 is 0; column 1",
        ),
        (
            "m",
            "acts on |0⟩ on wire 2; result goes to c; Z basis; column 2",
        ),
    ];
    for (id, words) in said {
        assert_eq!(detail(&drawing, id), words);
    }
    let order: Vec<_> = drawing
        .parts()
        .iter()
        .map(|part| part.id.as_str())
        .collect();
    assert_eq!(order, ["a", "b", "t", "c", "more", "f", "x", "m"]);
}

#[test]
fn qci041_a_wire_is_hit_only_beside_the_steps() {
    let drawing = drawn(&made(wires(1), vec![h("h", "q0")]));
    let hit = |at| drawing.hit(at, 3.0).map(|n| drawing.parts()[n].id.as_str());
    let [x, y, w, h] = bounds(&drawing, "h");
    assert_eq!(hit([x + w / 2.0, y + h / 2.0]), Some("h"));
    assert_eq!(hit([x - 8.0, y + h / 2.0]), Some("q0"));
    assert!(matches!(drawing.parts()[0].area, Area::Along(_)));
}

#[test]
fn qci042_an_empty_circuit_is_an_empty_drawing() {
    let drawing = drawn(&made(Vec::new(), Vec::new()));
    assert_eq!(drawing.summary(), "Qubits: 0, bits: 0, steps: 0");
}
