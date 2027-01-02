//! `circuit-drawings@v1`: logic diagrams and circuits.

use rune_kit_extended::model::drawing::{
    Circuit, CircuitPart, DeviceKind, Drawing, FARTHEST_GRID_POINT, GateKind, GridPoint, Logic,
    LogicPart, MOST_CIRCUIT_PARTS, MOST_CIRCUIT_POINTS, MOST_LOGIC_LINKS, MOST_LOGIC_PARTS, Norm,
    PartKind, Signal, Turn,
};
use rune_kit_extended::rune::Key;

use crate::pen::{self, Point, area, code, drawn, id, part, said, texts};
use crate::support;
use crate::window;

const ON: Option<bool> = Some(true);
const OFF: Option<bool> = Some(false);

fn input(name: &str) -> LogicPart {
    LogicPart::input(name, name.to_uppercase())
}

fn output(name: &str, from: &str) -> LogicPart {
    LogicPart::output(name, name.to_uppercase(), from)
}

fn set(logic: &mut Logic, values: &[(&str, Option<bool>)]) {
    for (name, value) in values {
        assert!(logic.set(&id(name), &[*value]), "{name} is not set");
    }
}

/// The sum and the carry of two bits.
fn adder() -> Logic {
    Logic::new(vec![
        input("a"),
        input("b"),
        LogicPart::gate("sum", GateKind::Xor, ["a", "b"]),
        LogicPart::gate("both", GateKind::And, ["a", "b"]),
        output("s", "sum"),
        output("c", "both"),
    ])
    .unwrap()
}

/// `CIR-010`: what each gate gives for two known inputs, in the order 00, 01, 10, 11.
#[test]
fn cir010_gates_work_out_their_values() {
    let tables = [
        (GateKind::And, [false, false, false, true]),
        (GateKind::Nand, [true, true, true, false]),
        (GateKind::Or, [false, true, true, true]),
        (GateKind::Nor, [true, false, false, false]),
        (GateKind::Xor, [false, true, true, false]),
        (GateKind::Xnor, [true, false, false, true]),
    ];
    for (kind, values) in tables {
        for (n, value) in values.into_iter().enumerate() {
            let inputs = [Some(n & 2 != 0), Some(n & 1 != 0)];
            assert_eq!(kind.output(inputs), Some(value), "{kind:?} {inputs:?}");
        }
    }
    for value in [true, false] {
        assert_eq!(GateKind::Not.output([Some(value)]), Some(!value));
        assert_eq!(GateKind::Buffer.output([Some(value)]), Some(value));
    }
}

/// `CIR-010`: one known input decides an AND with 0 and an OR with 1, and never an XOR.
#[test]
fn cir010_a_gate_is_known_as_soon_as_its_inputs_decide() {
    let cases = [
        (GateKind::And, OFF, OFF),
        (GateKind::And, ON, None),
        (GateKind::Nand, OFF, ON),
        (GateKind::Nand, ON, None),
        (GateKind::Or, ON, ON),
        (GateKind::Or, OFF, None),
        (GateKind::Nor, ON, OFF),
        (GateKind::Nor, OFF, None),
        (GateKind::Xor, ON, None),
        (GateKind::Xnor, OFF, None),
    ];
    for (kind, known, wanted) in cases {
        assert_eq!(kind.output([known, None]), wanted, "{kind:?} {known:?}");
        assert_eq!(kind.output([None, known]), wanted, "{kind:?} {known:?}");
    }
    assert_eq!(GateKind::Not.output([None]), None);
    for kind in GateKind::ALL {
        // The contract does not say what the sign for it is at a NOT.
        if matches!(kind, GateKind::Not) {
            continue;
        }
        let negated = [GateKind::Nand, GateKind::Nor, GateKind::Xnor];
        assert_eq!(kind.is_negated(), negated.contains(&kind), "{kind:?}");
    }
}

/// `CIR-010`, CJ1: 1 and 1 are 10; `toggle` turns an input around.
#[test]
fn cir010_journey_1_an_adder_adds() {
    let mut logic = adder();
    for (a, b, sum, carry) in [
        (OFF, OFF, OFF, OFF),
        (ON, OFF, ON, OFF),
        (ON, ON, OFF, ON),
        (None, OFF, None, OFF),
    ] {
        set(&mut logic, &[("a", a), ("b", b)]);
        assert_eq!(logic.value(&id("s")), sum, "{a:?} and {b:?}");
        assert_eq!(logic.value(&id("c")), carry, "{a:?} and {b:?}");
    }
    set(&mut logic, &[("a", ON), ("b", OFF)]);
    assert!(logic.toggle(&id("b")));
    assert_eq!(logic.value(&id("b")), ON);
    assert_eq!(logic.value(&id("c")), ON);
    assert!(!logic.toggle(&id("nobody")));
    logic.set_norm(Norm::Us);
    assert!(matches!(logic.current_norm(), Norm::Us));
    assert_eq!(logic.value(&id("c")), ON, "the values stay (CJ1.2)");
}

/// Two NOR gates that hold a bit.
fn latch() -> Logic {
    Logic::new(vec![
        input("r"),
        input("s"),
        LogicPart::gate("one", GateKind::Nor, ["r", "two"]),
        LogicPart::gate("two", GateKind::Nor, ["s", "one"]),
        output("q", "one"),
    ])
    .unwrap()
}

/// `CIR-011`, CJ2.1: S sets, R resets, and with neither the value stays.
#[test]
fn cir011_journey_2_a_latch_keeps_its_value() {
    let mut logic = latch();
    set(&mut logic, &[("r", OFF), ("s", ON)]);
    assert_eq!(logic.value(&id("q")), ON);
    set(&mut logic, &[("s", OFF)]);
    assert_eq!(logic.value(&id("q")), ON, "it forgets");
    set(&mut logic, &[("r", ON)]);
    assert_eq!(logic.value(&id("q")), OFF);
    set(&mut logic, &[("r", OFF)]);
    assert_eq!(logic.value(&id("q")), OFF, "it forgets");
}

/// `CIR-011`: a gate that turns its own signal around never rests. Only what the inputs decide is known.
#[test]
fn cir011_values_that_never_rest_are_not_known() {
    let mut logic = Logic::new(vec![
        input("on"),
        LogicPart::gate("ring", GateKind::Nand, ["on", "ring"]),
        LogicPart::gate("with", GateKind::And, ["on", "ring"]),
        LogicPart::gate("either", GateKind::Or, ["on", "ring"]),
    ])
    .unwrap();
    set(&mut logic, &[("on", ON)]);
    assert_eq!(logic.value(&id("ring")), None);
    assert_eq!(logic.value(&id("with")), None);
    assert_eq!(logic.value(&id("either")), ON, "1 decides an OR");
    set(&mut logic, &[("on", OFF)]);
    assert_eq!(logic.value(&id("ring")), ON, "0 decides a NAND");
    assert_eq!(logic.value(&id("with")), OFF);
}

/// Small closed marks with an outline, as wide as high.
fn small_circles(drawing: &Drawing) -> usize {
    let shapes = pen::shapes(drawing).into_iter();
    shapes
        .filter(|(points, paint)| {
            let rect = pen::bounds(points);
            paint.outline.is_some() && rect[2] < 14.0 && (rect[2] - rect[3]).abs() < 0.5
        })
        .count()
}

/// `CIR-012`: an inverted input, and its small circle.
#[test]
fn cir012_an_input_turns_a_signal_around() {
    let logic = |signal: Signal| {
        let gate = LogicPart::gate("g", GateKind::And, [signal, "b".into()]);
        Logic::new(vec![input("a"), input("b"), gate, output("x", "g")]).unwrap()
    };
    let (mut plain, mut turned) = (logic("a".into()), logic(Signal::of("a").inverted()));
    for logic in [&mut plain, &mut turned] {
        set(logic, &[("a", OFF), ("b", ON)]);
    }
    assert_eq!(plain.value(&id("x")), OFF);
    assert_eq!(turned.value(&id("x")), ON);
    assert_eq!(
        small_circles(&drawn(&turned)),
        small_circles(&drawn(&plain)) + 1
    );
}

/// `CIR-012`: the application gives the values of a block, here a flip-flop with two outputs.
#[test]
fn cir012_a_block_has_the_values_of_the_application() {
    let block = LogicPart::block("ff", "FF", [("D", "d")], ["Q", "R"]).holding([true, false]);
    let mut logic = Logic::new(vec![
        input("d"),
        block,
        LogicPart::output("x", "X", Signal::of("ff").output("Q")),
        LogicPart::output("y", "Y", Signal::of("ff").output("R")),
    ])
    .unwrap();
    let values = |logic: &Logic| [logic.value(&id("x")), logic.value(&id("y"))];
    assert_eq!(values(&logic), [ON, OFF]);
    set(&mut logic, &[("d", OFF)]);
    assert_eq!(values(&logic), [ON, OFF], "a block does not calculate");
    assert!(logic.set(&id("ff"), &[OFF, None]));
    assert_eq!(values(&logic), [OFF, None]);
}

/// `CIR-013`, CJ4.1. The contract gives no code for two outputs with one name.
#[test]
fn cir013_wrong_diagrams_are_refused_with_a_code() {
    assert_eq!(
        code(Logic::new(vec![input("a"), input("a")])),
        "duplicate_id"
    );
    let lost = vec![input("a"), output("x", "nobody")];
    assert_eq!(code(Logic::new(lost)), "unknown_id");
    let block = |names: [&str; 2]| LogicPart::block("b", "B", [("D", "a")], names);
    let no_output = LogicPart::output("x", "X", Signal::of("b").output("Z"));
    let lost = vec![input("a"), block(["Q", "R"]), no_output];
    assert_eq!(code(Logic::new(lost)), "unknown_id");
    let twice = code(Logic::new(vec![input("a"), block(["Q", "Q"])]));
    assert!(
        ["duplicate_id", "invalid_domain"].contains(&twice),
        "{twice}"
    );
}

fn gates(count: usize, inputs: usize) -> Vec<LogicPart> {
    let mut all = vec![input("a")];
    all.extend((1..count).map(|n| {
        let from = (0..inputs).map(|k| {
            let from = (n * 7 + k * 13) % n;
            if from == 0 {
                "a".to_owned()
            } else {
                format!("g{from}")
            }
        });
        let from = from.map(Signal::of);
        LogicPart::gate(format!("g{n}"), GateKind::Nand, from)
    }));
    all
}

/// `CIR-022` and `CIR-013`: 400 parts are arranged and drawn, 401 refused; 2,000 links as well.
#[test]
fn cir022_every_diagram_within_the_limits_is_arranged() {
    assert_eq!((MOST_LOGIC_PARTS, MOST_LOGIC_LINKS), (400, 2_000));
    pen::assert_whole(&drawn(&Logic::new(gates(400, 2)).unwrap()), 400);
    assert_eq!(code(Logic::new(gates(401, 2))), "limit_exceeded");
    // 40 gates with 50 inputs each.
    let full = gates(41, 50);
    pen::assert_whole(&drawn(&Logic::new(full.clone()).unwrap()), 41);
    let mut over = full;
    over.push(output("x", "a"));
    assert_eq!(code(Logic::new(over)), "limit_exceeded");
}

/// Lines that are wires: not wholly within a part, as the signs of gates are.
fn wires(drawing: &Drawing) -> Vec<Vec<Point>> {
    let lines = pen::strokes(drawing).into_iter();
    lines
        .filter(|(points, _)| {
            let rect = pen::bounds(points);
            !drawing
                .parts()
                .iter()
                .any(|p| pen::encloses(pen::grown(p.area.bounds(), 1.0), rect))
        })
        .map(|(points, _)| points.to_vec())
        .collect()
}

/// Every signal is used once, so each wire is a signal of its own.
fn tree() -> Logic {
    let mut all: Vec<_> = ["a", "b", "c", "d", "e"].map(input).to_vec();
    all.push(LogicPart::gate("g", GateKind::And, ["a", "d"]));
    all.push(LogicPart::gate("h", GateKind::Or, ["b", "e"]));
    all.push(LogicPart::gate("i", GateKind::Xor, ["g", "c", "h"]));
    all.push(output("x", "i"));
    Logic::new(all).unwrap()
}

/// `CIR-020`: no wire runs through a part that it does not join.
#[test]
fn cir020_no_wire_runs_through_a_part() {
    for logic in [tree(), adder(), latch()] {
        let drawing = drawn(&logic);
        for wire in wires(&drawing) {
            for part in drawing.parts() {
                let rect = part.area.bounds();
                let (first, last) = (wire[0], wire[wire.len() - 1]);
                let wide = pen::grown(rect, 2.0);
                if pen::holds(wide, first) || pen::holds(wide, last) {
                    continue;
                }
                assert!(!pen::enters(&wire, rect), "through {}", part.name);
            }
        }
    }
}

/// `CIR-020`: every part of the tree has a wire at each of its signals: inputs one at the right, the
/// gates one at the left for each signal and one at the right, the output one at the left.
#[test]
fn cir020_every_input_and_output_is_joined() {
    let logic = tree();
    let drawing = drawn(&logic);
    let wires = wires(&drawing);
    for part in logic.parts() {
        let rect = pen::grown(area(&drawing, part.id().as_str()), 2.0);
        let middle = pen::middle(rect)[0];
        let ends = wires.iter().flat_map(|w| [w[0], w[w.len() - 1]]);
        let at: Vec<_> = ends.filter(|end| pen::holds(rect, *end)).collect();
        let left = at.iter().filter(|end| end[0] < middle).count();
        let right = at.len() - left;
        assert!(left >= part.inputs().len(), "{} misses an input", part.id());
        let gives = usize::from(part.id().as_str() != "x");
        assert!(right >= gives, "{} misses its output", part.id());
    }
}

/// Whether two level or two upright pieces lie on each other.
fn share(a: [Point; 2], b: [Point; 2]) -> bool {
    [0, 1].into_iter().any(|axis: usize| {
        let across = 1 - axis;
        let flat = [a[0], a[1], b[0], b[1]]
            .iter()
            .all(|p| (p[across] - a[0][across]).abs() < 0.5);
        let low = a[0][axis].min(a[1][axis]).max(b[0][axis].min(b[1][axis]));
        let high = a[0][axis].max(a[1][axis]).min(b[0][axis].max(b[1][axis]));
        flat && high - low > 1.0
    })
}

fn assert_no_piece_in_common(one: &[Point], other: &[Point]) {
    for a in one.windows(2) {
        for b in other.windows(2) {
            let (a, b) = ([a[0], a[1]], [b[0], b[1]]);
            assert!(!share(a, b), "{a:?} and {b:?} lie on each other");
        }
    }
}

/// `CIR-020`: two wires of the tree are two signals, so they have no piece in common.
#[test]
fn cir020_two_signals_share_no_piece_of_a_line() {
    let wires = wires(&drawn(&tree()));
    assert!(wires.len() >= 8, "five inputs and three gates");
    for (n, one) in wires.iter().enumerate() {
        for other in &wires[n + 1..] {
            assert_no_piece_in_common(one, other);
        }
    }
}

/// The part that each wire gets its signal from: the one at whose right side it ends (a small circle there may
/// stand outside of its area), or that of the wire that it branches off from.
fn sources(drawing: &Drawing, wires: &[Vec<Point>]) -> Vec<Option<usize>> {
    let ends = |wire: &[Point]| [wire[0], wire[wire.len() - 1]];
    let at_part = |end: Point, by: f32| {
        let holds = |rect| pen::holds(pen::grown(rect, by), end);
        drawing.parts().iter().position(|p| holds(p.area.bounds()))
    };
    let gives = |end: Point| {
        let right = |n: &usize| end[0] > pen::middle(drawing.parts()[*n].area.bounds())[0];
        at_part(end, 12.0).filter(right)
    };
    let mut all: Vec<_> = wires
        .iter()
        .map(|wire| ends(wire).into_iter().find_map(gives))
        .collect();
    for _ in wires {
        for (n, wire) in wires.iter().enumerate() {
            if all[n].is_none() {
                let free = ends(wire)
                    .into_iter()
                    .filter(|end| at_part(*end, 2.0).is_none());
                all[n] = free
                    .flat_map(|end| (0..wires.len()).map(move |other| (end, other)))
                    .filter(|(end, other)| *other != n && pen::away(*end, &wires[*other]) < 0.5)
                    .find_map(|(_, other)| all[other]);
            }
        }
    }
    all
}

/// `CIR-020`: signals with several goals, and two that feed back into each other.
#[test]
fn cir020_signals_that_branch_or_feed_back_share_no_piece() {
    for (logic, signals) in [(adder(), 4), (latch(), 4)] {
        let drawing = drawn(&logic);
        let wires = wires(&drawing);
        let sources = sources(&drawing, &wires);
        let mut known: Vec<_> = sources.iter().flatten().collect();
        known.sort_unstable();
        known.dedup();
        assert_eq!(known.len(), signals, "not every signal has a wire");
        for (n, one) in wires.iter().enumerate() {
            for (other, points) in wires.iter().enumerate().skip(n + 1) {
                if let (Some(a), Some(b)) = (sources[n], sources[other])
                    && a != b
                {
                    assert_no_piece_in_common(one, points);
                }
            }
        }
    }
}

/// `CIR-021`: a part stands to the right of the parts whose signals it takes, and the inputs stand in
/// the order of the application. Two drawings are the same.
#[test]
fn cir021_signals_run_to_the_right_and_places_repeat() {
    for logic in [tree(), adder(), Logic::new(gates(60, 2)).unwrap()] {
        let drawing = drawn(&logic);
        for part in logic.parts() {
            let to = area(&drawing, part.id().as_str());
            for signal in part.inputs() {
                let from = area(&drawing, signal.part().as_str());
                assert!(
                    pen::right(from) <= to[0],
                    "{} to {} runs back",
                    signal.part(),
                    part.id()
                );
            }
        }
        let again = drawn(&logic.clone());
        assert_eq!(
            format!("{:?}", drawing.marks()),
            format!("{:?}", again.marks())
        );
    }
    let drawing = drawn(&tree());
    let levels = ["a", "b", "c", "d", "e"].map(|n| pen::middle(area(&drawing, n))[1]);
    assert!(
        levels.windows(2).all(|pair| pair[1] > pair[0]),
        "{levels:?}"
    );
}

/// `CIR-023`, CJ1.1: with a = 1 and b = 0, the wires differ in color and strength and digits stand
/// beside inputs and outputs.
#[test]
fn cir023_what_is_1_differs_in_color_strength_and_digit() {
    let gate = LogicPart::gate("g", GateKind::Buffer, ["a"]);
    let other = LogicPart::gate("h", GateKind::Buffer, ["b"]);
    let all = vec![
        input("a"),
        input("b"),
        gate,
        other,
        output("x", "g"),
        output("y", "h"),
    ];
    let mut logic = Logic::new(all).unwrap();
    set(&mut logic, &[("a", ON), ("b", OFF)]);
    let drawing = drawn(&logic);
    let stroke = |name: &str| {
        let rect = pen::grown(area(&drawing, name), 2.0);
        let lines = pen::strokes(&drawing).into_iter();
        let found = lines.filter(|(points, _)| {
            let ends = [points[0], points[points.len() - 1]];
            ends.iter().any(|end| pen::holds(rect, *end))
                && !pen::encloses(rect, pen::bounds(points))
        });
        let stroke = found.map(|(_, s)| *s).next().expect("a wire");
        (format!("{:?}", stroke.tone), format!("{:?}", stroke.weight))
    };
    let (one, zero) = (stroke("a"), stroke("b"));
    assert!(one.0 != zero.0 && one.1 != zero.1, "{one:?} and {zero:?}");
    assert_eq!(one, stroke("x"));
    assert_eq!(zero, stroke("y"));
    for (name, digit, wrong) in [
        ("a", "1", "0"),
        ("b", "0", "1"),
        ("x", "1", "0"),
        ("y", "0", "1"),
    ] {
        let rect = pen::grown(area(&drawing, name), 30.0);
        let beside = |digit: &str| {
            texts(&drawing).iter().any(|(words, place)| {
                words == digit
                    && pen::overlap(rect, *place)
                    && (pen::middle(*place)[1] - pen::middle(rect)[1]).abs() < 20.0
            })
        };
        assert!(beside(digit), "no {digit} beside {name}");
        assert!(!beside(wrong), "a {wrong} beside {name}");
    }
}

/// `CIR-030`: name or kind, value and where the signals come from.
#[test]
fn cir030_each_part_is_read_out() {
    let mut logic = adder();
    set(&mut logic, &[("a", ON), ("b", ON)]);
    pen::assert_german(&logic);
    let drawing = drawn(&logic);
    let both = said(part(&drawing, "both"));
    assert!(both.contains('1'), "{both:?}");
    assert_ne!(both, said(part(&drawing, "sum")));
    assert!(said(part(&drawing, "a")).contains('A'));
    // Names that no kind of a gate contains.
    let all = vec![
        LogicPart::input("a", "Xaver"),
        LogicPart::input("b", "Yvonne"),
        LogicPart::gate("g", GateKind::And, ["a", "b"]),
    ];
    let drawing = drawn(&Logic::new(all).unwrap());
    let words = said(part(&drawing, "g"));
    assert!(
        words.contains("Xaver") && words.contains("Yvonne"),
        "{words:?}"
    );
    assert!(said(part(&drawing, "a")).contains("Xaver"));
    let mut kinds = Vec::new();
    for kind in GateKind::ALL {
        let gate = LogicPart::gate("g", kind, ["in"]);
        let logic = Logic::new(vec![LogicPart::input("in", "In"), gate]).unwrap();
        let name = part(&drawn(&logic), "g").name.clone();
        assert!(
            !name.is_empty() && !kinds.contains(&name),
            "{kind:?}: {name}"
        );
        kinds.push(name);
    }
    let named = LogicPart::gate("g", GateKind::And, ["in"]).named("Carry");
    let logic = Logic::new(vec![LogicPart::input("in", "Xaver"), named]).unwrap();
    let words = said(part(&drawn(&logic), "g"));
    assert!(
        words.contains("Carry") && words.contains("Xaver"),
        "{words:?}"
    );
}

fn resistor(name: &str, from: GridPoint, to: GridPoint) -> CircuitPart {
    CircuitPart::between(name, PartKind::Resistor, from, to).named(name)
}

fn circuit(parts: Vec<CircuitPart>, wires: Vec<Vec<GridPoint>>) -> Circuit {
    Circuit::new(parts, wires).unwrap()
}

/// `CIR-040`: a wire that ends on another one gives three lines at a place, a crossing none.
#[test]
fn cir040_a_dot_shows_where_three_lines_join() {
    let far = || vec![resistor("R", [20, 20], [24, 20])];
    let level = vec![[0, 0], [10, 0]];
    let ends = circuit(far(), vec![level.clone(), vec![[5, 0], [5, 5]]]);
    let crosses = circuit(far(), vec![level.clone(), vec![[5, -5], [5, 5]]]);
    let corner = circuit(far(), vec![level, vec![[10, 0], [10, 5]]]);
    assert_eq!(ends.joints(), [[5, 0]]);
    assert!(crosses.joints().is_empty(), "two wires only cross");
    assert!(corner.joints().is_empty(), "two lines are a corner");
    let dots = |circuit: &Circuit| {
        let drawing = drawn(circuit);
        let shapes = pen::shapes(&drawing).into_iter();
        let dots = shapes.filter(|(points, paint)| {
            let rect = pen::bounds(points);
            paint.fill.is_some() && rect[2] < 12.0 && (rect[2] - rect[3]).abs() < 0.5
        });
        dots.count()
    };
    assert_eq!(dots(&ends), dots(&crosses) + 1);
    assert_eq!(dots(&corner), dots(&crosses));
}

fn joined(circuit: &Circuit, name: &str) -> Vec<String> {
    let all = circuit.connected(&id(name)).into_iter();
    let mut all: Vec<_> = all.map(|id| id.as_str().to_owned()).collect();
    all.sort();
    all
}

/// `CIR-041`: through a wire, at a wire that ends on another one, and at a terminal that a wire passes.
#[test]
fn cir041_the_model_says_which_parts_share_a_wire() {
    let circuit = circuit(
        vec![
            resistor("one", [0, 0], [4, 0]),
            resistor("two", [10, 0], [14, 0]),
            resistor("below", [7, 4], [7, 8]),
            resistor("passed", [6, 0], [6, -4]),
            resistor("cross", [8, -6], [12, -6]),
        ],
        vec![
            vec![[4, 0], [10, 0]],
            vec![[7, 4], [7, 0]],
            // Runs over the first wire from above to below.
            vec![[8, -6], [8, 6]],
        ],
    );
    assert_eq!(joined(&circuit, "one"), ["below", "passed", "two"]);
    assert_eq!(joined(&circuit, "below"), ["one", "passed", "two"]);
    assert!(joined(&circuit, "cross").is_empty());
}

/// `CIR-042`, CJ4.1: the kinds of faults and the limits.
#[test]
fn cir042_wrong_circuits_are_refused_with_a_code() {
    let of = |parts| code(Circuit::new(parts, vec![]));
    let twice = vec![resistor("R", [0, 0], [4, 0]), resistor("R", [0, 2], [4, 2])];
    assert_eq!(of(twice), "duplicate_id");
    assert_eq!(of(vec![resistor("R", [0, 0], [2, 0])]), "accepted");
    for short in [[0, 0], [1, 0], [0, -1]] {
        assert_eq!(of(vec![resistor("R", [0, 0], short)]), "invalid_domain");
    }
}

/// `CIR-042` and the capacity: 500 parts, 2,000 points of wires, places up to 1,000 steps away.
#[test]
fn cir042_the_limits_of_circuits() {
    assert_eq!((MOST_CIRCUIT_PARTS, MOST_CIRCUIT_POINTS), (500, 2_000));
    assert_eq!(FARTHEST_GRID_POINT, 1_000);
    let parts = |count: i32| {
        let one = |n: i32| {
            let (x, y) = (n % 25 * 6, n / 25 * 4);
            resistor(&format!("R{n}"), [x, y], [x + 4, y])
        };
        (0..count).map(one).collect::<Vec<_>>()
    };
    pen::assert_whole(&drawn(&circuit(parts(500), vec![])), 500);
    assert_eq!(code(Circuit::new(parts(501), vec![])), "limit_exceeded");
    let wires = |points: i32| {
        // Ten points for each wire.
        let wire = |n: i32| {
            let all = (0..10).map(move |k| [k, n]);
            all.take(usize::try_from((points - n * 10).min(10)).unwrap())
                .collect::<Vec<_>>()
        };
        (0..(points + 9) / 10).map(wire).collect::<Vec<_>>()
    };
    assert!(Circuit::new(parts(1), wires(2_000)).is_ok());
    let mut over = wires(2_000);
    over[0].push([10, 0]);
    assert_eq!(code(Circuit::new(parts(1), over)), "limit_exceeded");
    let far = |x: i32| Circuit::new(vec![resistor("R", [0, 0], [x, 0])], vec![]);
    assert!(far(1_000).is_ok() && far(-1_000).is_ok());
    for x in [1_001, -1_001, i32::MIN, i32::MAX] {
        let code = code(far(x));
        assert!(
            ["limit_exceeded", "invalid_domain"].contains(&code),
            "{code}"
        );
    }
}

fn offsets(part: &CircuitPart) -> Vec<GridPoint> {
    let all = part.terminals().into_iter();
    all.map(|[x, y]| [x - 50, y - 50]).collect()
}

/// `CIR-043`: a quarter clockwise leads from the right to below: (x, y) becomes (-y, x) with y down.
#[test]
fn cir043_terminals_move_with_a_turned_or_mirrored_part() {
    for kind in DeviceKind::ALL {
        let part = || CircuitPart::at("p", kind, [50, 50]);
        let plain = offsets(&part());
        assert!(!plain.is_empty());
        let turned = |turn: Turn| offsets(&part().turned(turn));
        let quarter = |all: &[GridPoint]| all.iter().map(|[x, y]| [-y, *x]).collect::<Vec<_>>();
        let once = quarter(&plain);
        let twice = quarter(&once);
        assert_eq!(turned(Turn::None), plain, "{kind:?}");
        assert_eq!(turned(Turn::Quarter), once, "{kind:?}");
        assert_eq!(turned(Turn::Half), twice, "{kind:?}");
        assert_eq!(turned(Turn::ThreeQuarters), quarter(&twice), "{kind:?}");
        let mirrored = offsets(&part().flipped());
        let across: Vec<_> = plain.iter().map(|[x, y]| [-x, *y]).collect();
        let down: Vec<_> = plain.iter().map(|[x, y]| [*x, -y]).collect();
        assert!(
            mirrored == across || mirrored == down,
            "{kind:?}: {plain:?} and {mirrored:?}"
        );
    }
    let ends = resistor("R", [3, 4], [3, 9]).terminals();
    assert_eq!(ends, [[3, 4], [3, 9]]);
}

/// The circuit with a wire far away from it: its first point in the drawing gives the places of all
/// other points, 24 for each step.
fn drawn_with_scale(part: CircuitPart, norm: Norm) -> (Drawing, impl Fn(GridPoint) -> Point) {
    let wire = vec![[50, 90], [61, 90]];
    let drawing = drawn(&circuit(vec![part], vec![wire]).norm(norm));
    let long = 11.0 * 24.0;
    let found = pen::strokes(&drawing).into_iter().find_map(|(points, _)| {
        let rect = pen::bounds(points);
        (rect[3] < 0.1 && (rect[2] - long).abs() < 0.1).then_some([rect[0], rect[1]])
    });
    let origin = found.expect("the wire of eleven steps");
    let to = move |[x, y]: GridPoint| {
        let step = |v: i32| 24.0 * f32::from(i16::try_from(v).unwrap());
        [origin[0] + step(x - 50), origin[1] + step(y - 90)]
    };
    (drawing, to)
}

fn assert_reaches(part: CircuitPart, norm: Norm) {
    let what = format!("{part:?} {norm:?}");
    let terminals = part.terminals();
    let (drawing, place) = drawn_with_scale(part, norm);
    let wire = place([50, 90])[1];
    for terminal in terminals {
        let at = place(terminal);
        let lines = pen::strokes(&drawing).into_iter();
        let lines = lines.map(|(points, _)| points.to_vec());
        let shapes = pen::shapes(&drawing).into_iter();
        let all = lines.chain(shapes.map(|(points, _)| pen::closed(&points)));
        let near = all
            .filter(|points| (points[0][1] - wire).abs() > 1.0)
            .map(|points| {
                // A terminal of its own is a small circle around the place.
                if pen::bounds(&points)[2] < 12.0 && pen::inside(at, &points) {
                    0.0
                } else {
                    pen::away(at, &points)
                }
            })
            .fold(f32::MAX, f32::min);
        assert!(near < 1.5, "{near} from {terminal:?} of {what}");
    }
}

/// `CIR-044`: all 23 parts with two ends and all nine others, in four directions and both norms.
#[test]
fn cir044_every_symbol_reaches_its_terminals() {
    for norm in [Norm::Iec, Norm::Us] {
        for kind in PartKind::ALL {
            for to in [[56, 50], [50, 56], [44, 50], [50, 44], [52, 50]] {
                assert_reaches(CircuitPart::between("p", kind, [50, 50], to), norm);
            }
        }
        for kind in DeviceKind::ALL {
            for turn in [Turn::None, Turn::Quarter, Turn::Half, Turn::ThreeQuarters] {
                let part = || CircuitPart::at("p", kind, [50, 50]).turned(turn);
                assert_reaches(part(), norm);
                assert_reaches(part().flipped(), norm);
            }
        }
    }
}

/// `CIR-045`: name, value, current and voltage of every part in four directions lie neither on each other
/// nor on a line or outline. Letters that belong to a symbol, such as the M of a motor, are left
/// out. A text is as wide as its letters, so it stands upright.
#[test]
fn cir045_texts_lie_neither_on_the_symbol_nor_on_each_other() {
    let own = ["Name1", "10 units", "Cur", "Vol"];
    for kind in PartKind::ALL {
        for to in [[56, 50], [50, 56], [44, 50], [50, 44]] {
            let part = CircuitPart::between("p", kind, [50, 50], to)
                .named(own[0])
                .value(own[1])
                .current(own[2])
                .voltage(own[3])
                .adjustable();
            let drawing = drawn(&circuit(vec![part], vec![]));
            let shown: Vec<_> = own
                .iter()
                .map(|words| ((*words).to_owned(), pen::text(&drawing, words)))
                .collect();
            pen::assert_apart(&shown);
            for (words, rect) in &shown {
                let level = [6.0, 7.0, 7.5, 8.0].iter().any(|letter| {
                    let count = f32::from(u8::try_from(words.len()).unwrap());
                    (rect[2] - letter * count).abs() < 0.1
                });
                assert!(level && rect[3] < 20.0, "{words} does not stand upright");
                for (points, _) in pen::strokes(&drawing) {
                    assert!(
                        !pen::enters(points, *rect),
                        "a line of {kind:?} to {to:?} runs through {words}"
                    );
                }
                for (points, _) in pen::shapes(&drawing) {
                    assert!(
                        !pen::enters(&pen::closed(&points), *rect),
                        "a shape of {kind:?} to {to:?} runs through {words}"
                    );
                }
            }
        }
    }
}

/// `CIR-046`: name or kind, value and the parts that share a wire.
#[test]
fn cir046_each_part_of_a_circuit_is_read_out() {
    let circuit = circuit(
        vec![
            CircuitPart::between("b", PartKind::Battery, [0, 0], [0, 6]).named("Bat"),
            resistor("r", [0, 0], [6, 0]).named("Res").value("47 ohms"),
            CircuitPart::between("l", PartKind::Lamp, [6, 0], [6, 6]),
        ],
        vec![vec![[0, 6], [6, 6]]],
    );
    pen::assert_german(&circuit);
    let drawing = drawn(&circuit);
    let words = said(part(&drawing, "r"));
    for wanted in ["Res", "47 ohms", "Bat"] {
        assert!(words.contains(wanted), "{wanted} is not in {words:?}");
    }
    let mut names = Vec::new();
    for kind in PartKind::ALL {
        let drawing = drawn(&self::circuit(
            vec![CircuitPart::between("p", kind, [0, 0], [6, 0])],
            vec![],
        ));
        let name = part(&drawing, "p").name.clone();
        assert!(
            !name.is_empty() && !names.contains(&name),
            "{kind:?}: {name}"
        );
        names.push(name);
    }
}

/// `CIR-046`: a part with twelve neighbours names ten and counts two.
#[test]
fn cir046_of_more_than_ten_neighbors_ten_are_named() {
    let names: Vec<_> = ('A'..='L').map(|c| format!("Neighbor{c}")).collect();
    let words = |count: usize| {
        let mut parts = vec![resistor("first", [0, 0], [0, 4])];
        let rest = (1..).zip(&names[..count]);
        parts.extend(rest.map(|(n, name)| resistor(name, [3 * n, 0], [3 * n, 4])));
        let wire = vec![vec![[0, 0], [3 * 12, 0]]];
        said(part(&drawn(&circuit(parts, wire)), "first"))
    };
    let named = |words: &str| names.iter().filter(|n| words.contains(*n)).count();
    assert_eq!(named(&words(10)), 10);
    let many = words(12);
    assert_eq!(named(&many), 10, "{many:?}");
    assert!(
        many.contains('2'),
        "the two others are not counted: {many:?}"
    );
}

/// CJ1 and CJ2 in a window: a press selects an input, the application turns it, and the value is heard.
#[test]
fn cir012_journey_1_the_inputs_change_the_values() {
    let mut logic = adder();
    set(&mut logic, &[("a", OFF), ("b", ON)]);
    let mut rt = window::open(logic.clone(), (900.0, 600.0));
    support::click(&mut rt, &window::key("c"));
    let before = window::line_below(&rt);
    assert!(logic.toggle(&id("a")));
    rt.state.state.set_picture(logic.clone());
    support::settle(&mut rt);
    let after = window::line_below(&rt);
    assert_ne!(before, after, "the carry became 1");
    logic.set_norm(Norm::Us);
    rt.state.state.set_picture(logic);
    support::settle(&mut rt);
    assert_eq!(window::line_below(&rt), after);
}

/// CJ3.1: the arrow keys reach every part of a circuit and each one is said.
#[test]
fn cir046_journey_3_the_keys_walk_from_part_to_part() {
    let parts = vec![
        resistor("Ra", [0, 0], [6, 0]),
        resistor("Rb", [6, 0], [6, 6]),
        resistor("Rc", [6, 6], [0, 6]),
    ];
    let names = ["Ra", "Rb", "Rc"].map(str::to_owned);
    let mut rt = window::open(circuit(parts, vec![vec![[0, 0], [0, 6]]]), (900.0, 700.0));
    window::assert_all_reached(&mut rt, &names);
    rt.state.state.select(Some(&id("Ra")));
    support::settle(&mut rt);
    support::press(&mut rt, Key::End);
    let now = window::selected(&rt).expect("a part");
    assert!(window::line_below(&rt).contains(&now));
}
