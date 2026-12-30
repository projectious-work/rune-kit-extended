//! Circuit diagrams: wires, joints, names and symbols.

use super::{
    Circuit, CircuitPart, DeviceKind, FARTHEST_GRID_POINT, MOST_CIRCUIT_PARTS, MOST_CIRCUIT_POINTS,
    PartKind, Turn,
};
use crate::model::base::{Id, ModelError};
use crate::model::drawing::tests::{measure, number};
use crate::model::drawing::{Area, Drawing, Mark, Norm, Picture, Sketch, Spacing, Stroke, Tip};

fn drawn(circuit: &Circuit) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    circuit.sketch(&mut pen);
    pen.finish()
}

/// A source with two resistors beside each other, joined by wires.
fn divider() -> Circuit {
    let resistor = |id: &str, x: i32| {
        CircuitPart::between(id, PartKind::Resistor, [x, 0], [x, 4]).named(id.to_uppercase())
    };
    Circuit::new(
        vec![
            CircuitPart::between("u", PartKind::VoltageSource, [0, 0], [0, 4]),
            resistor("r1", 4).value("10 kΩ"),
            resistor("r2", 8),
            CircuitPart::at("g", DeviceKind::Ground, [4, 4]),
        ],
        vec![
            vec![[0, 0], [8, 0]],
            vec![[0, 4], [4, 4]],
            vec![[4, 4], [8, 4]],
        ],
    )
    .expect("a circuit")
}

#[test]
fn cir040_dots_show_where_three_lines_meet() {
    let circuit = divider();
    // The upper resistor end lies on the middle of a wire.
    assert_eq!(circuit.joints(), [[4, 0], [4, 4]]);
    let dots = |mark: &&Mark| {
        matches!(
            mark,
            Mark::Line {
                stroke: Stroke {
                    tips: [_, Tip::Dot],
                    ..
                },
                ..
            }
        )
    };
    assert_eq!(drawn(&circuit).marks().iter().filter(dots).count(), 2);
    // Two wires that cross stay apart, and a corner is no joint.
    let wires = vec![vec![[0, 2], [4, 2]], vec![[2, 0], [2, 4], [5, 4]]];
    let crossing = Circuit::new(Vec::new(), wires).expect("two wires");
    assert!(crossing.joints().is_empty());
}

#[test]
fn cir041_parts_know_what_they_are_connected_to() {
    let circuit = divider();
    let connected = |id: &str| -> Vec<String> {
        let ids = circuit.connected(&Id::new(id));
        ids.into_iter().map(ToString::to_string).collect()
    };
    assert_eq!(connected("u"), ["r1", "r2", "g"]);
    assert_eq!(connected("g"), ["u", "r1", "r2"]);
    assert!(connected("nobody").is_empty());
    // Wires that only cross connect nothing; one that ends on another does.
    for (end, there) in [([2, 4], false), ([2, 2], true)] {
        let part = |id: &str, from, to| CircuitPart::between(id, PartKind::Lamp, from, to);
        let parts = vec![part("a", [-2, 2], [0, 2]), part("b", [2, -2], [2, 0])];
        let wires = vec![vec![[0, 2], [4, 2]], vec![[2, 0], end]];
        let circuit = Circuit::new(parts, wires).expect("a circuit");
        assert_eq!(circuit.connected(&Id::new("a")).len(), usize::from(there));
    }
}

#[test]
fn cir042_what_does_not_fit_is_refused() {
    let part = |id: String, to| CircuitPart::between(id, PartKind::Fuse, [0, 0], to);
    let error = |parts, wires| Circuit::new(parts, wires).expect_err("refused");
    let twice = vec![part("a".into(), [2, 0]), part("a".into(), [0, 2])];
    let id = Id::new("a");
    assert_eq!(error(twice, vec![]), ModelError::DuplicateId { id });
    let short = vec![part("a".into(), [1, 1])];
    assert_eq!(error(short, vec![]), ModelError::InvalidDomain);
    let limit = |parts, wires| assert_eq!(error(parts, wires).code(), "limit_exceeded");
    let many = (0..=MOST_CIRCUIT_PARTS).map(|n| part(n.to_string(), [2, 0]));
    limit(many.collect(), vec![]);
    limit(vec![], vec![vec![[0, 0]; MOST_CIRCUIT_POINTS + 1]]);
    limit(vec![], vec![vec![[0, 0], [FARTHEST_GRID_POINT + 1, 0]]]);
    limit(vec![part("a".into(), [i32::MIN, i32::MAX])], vec![]);
    limit(
        vec![CircuitPart::at("a", DeviceKind::OpAmp, [i32::MAX; 2])],
        vec![],
    );
}

#[test]
fn cir043_terminals_turn_and_flip_with_their_part() {
    let amp = CircuitPart::at("a", DeviceKind::OpAmp, [10, 10]);
    assert_eq!(amp.terminals(), [[8, 9], [8, 11], [12, 10]]);
    assert_eq!(
        amp.clone().flipped().terminals(),
        [[8, 11], [8, 9], [12, 10]]
    );
    let quarter = amp.clone().turned(Turn::Quarter);
    assert_eq!(quarter.terminals(), [[11, 8], [9, 8], [10, 12]]);
    let half = amp.turned(Turn::Half);
    assert_eq!(half.terminals(), [[12, 11], [12, 9], [8, 10]]);
}

/// Whether a line of the drawing has an end near a point.
fn reaches(drawing: &Drawing, [x, y]: [f32; 2]) -> bool {
    drawing.marks().iter().any(|mark| match mark {
        Mark::Line { points, .. } => points.iter().any(|p| (p[0] - x).hypot(p[1] - y) < 0.2),
        Mark::Box {
            rect: [l, t, w, h], ..
        } => (l + w / 2.0 - x).hypot(t + h / 2.0 - y) < 0.2,
        _ => false,
    })
}

#[test]
fn cir044_every_symbol_reaches_its_terminals_however_it_stands() {
    // A wire in the corner fixes where the drawing begins.
    let corner = vec![vec![[-9, -9], [-8, -9]]];
    let check = |part: CircuitPart, norm| {
        let terminals = part.terminals();
        let circuit = Circuit::new(vec![part.clone()], corner.clone()).expect("one part");
        let drawing = drawn(&circuit.norm(norm));
        for [x, y] in terminals {
            let place = [x + 9, y + 9].map(|v| v as f32 * 24.0);
            assert!(reaches(&drawing, place), "{part:?} at {x} {y}");
        }
        let Area::Rect([_, _, w, h]) = Area::Rect(drawing.parts()[0].area.bounds()) else {
            return;
        };
        assert!(w > 5.0 && h > 5.0, "{part:?} is hard to hit");
        assert!(!drawing.parts()[0].name.is_empty());
    };
    for norm in [Norm::Iec, Norm::Us] {
        for kind in PartKind::ALL {
            for to in [[2, 0], [0, 4], [-3, 0], [0, -2], [2, 2]] {
                check(CircuitPart::between("a", kind, [0, 0], to), norm);
            }
        }
        for kind in DeviceKind::ALL {
            for turn in [Turn::None, Turn::Quarter, Turn::Half, Turn::ThreeQuarters] {
                let part = CircuitPart::at("a", kind, [0, 0]).turned(turn);
                check(part.clone(), norm);
                check(part.flipped(), norm);
            }
        }
    }
}

#[test]
fn cir045_texts_of_a_part_never_lie_on_it_or_on_each_other() {
    for kind in PartKind::ALL {
        for to in [[6, 0], [0, 6], [-6, 0], [0, -6]] {
            for (flipped, voltage) in [(false, ""), (true, ""), (false, "U1"), (true, "U1")] {
                let part = CircuitPart::between("a", kind, [0, 0], to);
                let part = part
                    .named("R1")
                    .value("10 kΩ")
                    .current("I1")
                    .voltage(voltage);
                let part = if flipped { part.flipped() } else { part };
                let drawing = drawn(&Circuit::new(vec![part], vec![]).expect("one part"));
                let texts: Vec<[f32; 4]> = drawing
                    .marks()
                    .iter()
                    .filter_map(|mark| match mark {
                        // Letters within a symbol belong to it.
                        Mark::Text { rect, words, .. } if words.chars().count() > 1 => Some(*rect),
                        _ => None,
                    })
                    .collect();
                assert_eq!(texts.len(), if voltage.is_empty() { 3 } else { 4 });
                let [px, py, pw, ph] = drawing.parts()[0].area.bounds();
                for (at, [x, y, w, h]) in texts.iter().enumerate() {
                    let apart = |[bx, by, bw, bh]: [f32; 4]| {
                        x + w <= bx + 0.1
                            || bx + bw <= x + 0.1
                            || y + h <= by + 0.1
                            || by + bh <= y + 0.1
                    };
                    assert!(
                        apart([px, py, pw, ph]),
                        "{kind:?} to {to:?}: a text on the symbol"
                    );
                    for other in &texts[at + 1..] {
                        assert!(apart(*other), "{kind:?} to {to:?} {voltage}: two texts");
                    }
                }
            }
        }
    }
}

#[test]
fn cir046_parts_are_named_with_kind_value_and_neighbors() {
    let drawing = drawn(&divider());
    let part = &drawing.parts()[1];
    assert_eq!(part.name, "R1");
    assert_eq!(
        part.detail,
        "Resistor; 10 kΩ; connected to Voltage source, R2, Ground"
    );
    assert_eq!(drawing.parts()[0].name, "Voltage source");
    assert_eq!(drawing.parts()[0].detail, "connected to R1, R2, Ground");
    assert_eq!(drawing.summary(), "Parts: 4");
}

#[test]
fn cir040_a_point_that_repeats_the_one_before_is_no_line() {
    let wires = |more: Vec<[i32; 2]>| {
        let wires = vec![vec![[0, 0], [2, 0]], vec![[2, 0], [2, 0], [4, 0]], more];
        Circuit::new(Vec::new(), wires).expect("a circuit")
    };
    let circuit = wires(vec![[2, 0], [2, 0]]);
    assert!(circuit.joints().is_empty());
    assert_eq!(circuit.wires().len(), 2);
    assert_eq!(wires(vec![[2, 0], [2, 3]]).joints(), [[2, 0]]);
}

#[test]
fn cir046_of_many_neighbors_only_the_first_are_named() {
    let parts = (0..500).map(|n| {
        let (x, name) = (n * 2 - 500, format!("R{n}"));
        CircuitPart::between(name.clone(), PartKind::Resistor, [x, 0], [x, 4]).named(name)
    });
    let rail = vec![vec![[-500, 0], [498, 0]]];
    let circuit = Circuit::new(parts.collect(), rail).expect("a circuit");
    let drawing = drawn(&circuit);
    assert_eq!(
        drawing.parts()[0].detail,
        "Resistor; connected to R1, R2, R3, R4, R5, R6, R7, R8, R9, R10 and 489 more"
    );
}
