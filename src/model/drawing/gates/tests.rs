//! Logic diagrams: values, places and wires.

use super::arrange::{LogicPlaces, places};
use super::route::{Net, crossings};
use super::{
    GateKind, Logic, LogicKind, LogicPart, MOST_LOGIC_LINKS, MOST_LOGIC_PARTS, Norm, Signal,
};
use crate::model::base::{Id, ModelError};
use crate::model::drawing::tests::{measure, number};
use crate::model::drawing::{Drawing, Mark, Picture, Sketch, Spacing, Tone, Weight};

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

fn placed(logic: &Logic) -> LogicPlaces {
    places(logic, |text, style| measure(text, style)[0], 4.0)
}

fn drawn(logic: &Logic) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    logic.sketch(&mut pen);
    pen.finish()
}

pub(in crate::model::drawing) fn adder() -> Logic {
    Logic::new(vec![
        LogicPart::input("a", "A").holding([true]),
        LogicPart::input("b", "B").holding([true]),
        LogicPart::input("c", "C").holding([false]),
        LogicPart::gate("x1", GateKind::Xor, ["a", "b"]),
        LogicPart::gate("x2", GateKind::Xor, ["x1", "c"]),
        LogicPart::gate("a1", GateKind::And, ["x1", "c"]),
        LogicPart::gate("a2", GateKind::And, ["a", "b"]),
        LogicPart::gate("o", GateKind::Or, ["a1", "a2"]),
        LogicPart::output("sum", "Sum", "x2"),
        LogicPart::output("carry", "Carry", "o"),
    ])
    .expect("an adder")
}

fn latch() -> Logic {
    Logic::new(vec![
        LogicPart::input("r", "R"),
        LogicPart::input("s", "S"),
        LogicPart::gate("q", GateKind::Nor, ["r", "nq"]),
        LogicPart::gate("nq", GateKind::Nor, ["q", "s"]),
        LogicPart::output("out", "Q", "q"),
        LogicPart::output("not", "Q\u{305}", "nq"),
    ])
    .expect("a latch")
}

#[test]
fn cir010_values_follow_the_tables_of_the_gates() {
    let table = |kind: GateKind| {
        let of = |at: usize| kind.output([Some(at & 2 > 0), Some(at & 1 > 0)]);
        (0..4).map(|at| of(at).expect("known")).collect::<Vec<_>>()
    };
    let (n, y) = (false, true);
    assert_eq!(table(GateKind::And), [n, n, n, y]);
    assert_eq!(table(GateKind::Nand), [y, y, y, n]);
    assert_eq!(table(GateKind::Or), [n, y, y, y]);
    assert_eq!(table(GateKind::Nor), [y, n, n, n]);
    assert_eq!(table(GateKind::Xor), [n, y, y, n]);
    assert_eq!(table(GateKind::Xnor), [y, n, n, y]);
    assert_eq!(GateKind::Not.output([Some(y)]), Some(n));
    assert_eq!(GateKind::Buffer.output([Some(y)]), Some(y));
    // One known input can decide the output of these, but never that of the others.
    assert_eq!(GateKind::And.output([None, Some(n)]), Some(n));
    assert_eq!(GateKind::Or.output([Some(y), None]), Some(y));
    assert_eq!(GateKind::And.output([None, Some(y)]), None);
    assert_eq!(GateKind::Xor.output([None, Some(y)]), None);
    assert_eq!(GateKind::Not.output([]), None);
}

#[test]
fn cir010_an_adder_adds() {
    let mut logic = adder();
    for sum in 0..8_u8 {
        let mut ones = 0;
        for (bit, id) in ["a", "b", "c"].into_iter().enumerate() {
            let on = sum & (1 << bit) > 0;
            ones += u8::from(on);
            assert!(logic.set(&Id::new(id), &[Some(on)]));
        }
        assert_eq!(logic.value(&Id::new("sum")), Some(ones % 2 == 1));
        assert_eq!(logic.value(&Id::new("carry")), Some(ones > 1));
    }
}

#[test]
fn cir011_a_latch_keeps_its_value_and_a_ring_has_none() {
    let mut logic = latch();
    let (r, s, q) = (Id::new("r"), Id::new("s"), Id::new("q"));
    assert_eq!(logic.value(&q), None);
    for (r_on, s_on, expected) in [
        (false, true, true),
        (false, false, true),
        (true, false, false),
        (false, false, false),
    ] {
        logic.set(&r, &[Some(r_on)]);
        logic.set(&s, &[Some(s_on)]);
        assert_eq!(logic.value(&q), Some(expected), "R {r_on} S {s_on}");
        assert_eq!(logic.value(&Id::new("not")), Some(!expected));
    }
    // Three negations in a circle never come to rest once a value is in them.
    let mut ring = Logic::new(vec![
        LogicPart::input("on", "On").holding([false]),
        LogicPart::gate("1", GateKind::Nand, ["on", "3"]),
        LogicPart::gate("2", GateKind::Not, ["1"]),
        LogicPart::gate("3", GateKind::Not, ["2"]),
    ])
    .expect("a ring");
    assert_eq!(ring.value(&Id::new("3")), Some(true));
    assert!(ring.toggle(&Id::new("on")));
    assert_eq!(ring.value(&Id::new("3")), None);
}

#[test]
fn cir012_inputs_can_be_inverted_and_blocks_hold_their_values() {
    let block = LogicPart::block("ff", "D", [("D", "d"), (">C", "clock")], ["Q", "N"]);
    let inverted = Signal::of("ff").output("N").inverted();
    let mut logic = Logic::new(vec![
        LogicPart::input("d", "D").holding([true]),
        LogicPart::input("clock", "C"),
        block.holding([Some(true), Some(false)]),
        LogicPart::gate("g", GateKind::And, [inverted, Signal::of("d")]),
    ])
    .expect("a circuit");
    assert_eq!(logic.value(&Id::new("g")), Some(true));
    assert!(logic.set(&Id::new("ff"), &[None, None]));
    assert_eq!(logic.value(&Id::new("g")), None);
    assert!(!logic.set(&Id::new("g"), &[Some(true)]));
    assert!(!logic.toggle(&Id::new("ff")));
    assert!(!logic.toggle(&Id::new("nobody")));
}

#[test]
fn cir013_what_does_not_fit_together_is_refused() {
    let input = || LogicPart::input("a", "A");
    let error = |parts: Vec<LogicPart>| Logic::new(parts).expect_err("refused");
    let id = Id::new("a");
    assert_eq!(
        error(vec![input(), input()]),
        ModelError::DuplicateId { id }
    );
    for (signal, id) in [
        (Signal::of("b"), "b"),
        (Signal::of("o"), "o"),
        (Signal::of("a").output("Q"), "a"),
    ] {
        let parts = vec![input(), LogicPart::output("o", "", signal)];
        assert_eq!(error(parts), ModelError::UnknownId { id: Id::new(id) });
    }
    let many = (0..=MOST_LOGIC_PARTS).map(|at| LogicPart::input(at.to_string(), ""));
    assert_eq!(error(many.collect()).code(), "limit_exceeded");
    let wide = LogicPart::gate("g", GateKind::Or, vec!["a"; MOST_LOGIC_LINKS]);
    assert_eq!(error(vec![input(), wide]).code(), "limit_exceeded");
    let empty = Logic::new(Vec::new()).expect("nothing is fine");
    assert!(drawn(&empty).marks().is_empty());
}

type Piece = ([f32; 2], [f32; 2]);

fn pieces(places: &LogicPlaces, signal: usize) -> Vec<Piece> {
    let lines = places.wires[signal].lines.iter();
    lines
        .flat_map(|line| line.windows(2).map(|w| (w[0], w[1])))
        .collect()
}

fn on(point: [f32; 2], (a, b): Piece) -> bool {
    (0..2).all(|axis| {
        point[axis] > a[axis].min(b[axis]) - 0.1 && point[axis] < a[axis].max(b[axis]) + 0.1
    })
}

/// How far two pieces of the same direction run on or right beside each other.
fn shared((a, b): Piece, (c, d): Piece) -> f32 {
    for axis in 0..2 {
        let across = 1 - axis;
        let flat = |p: [f32; 2], q: [f32; 2]| (p[across] - q[across]).abs() < 0.1;
        if flat(a, b) && flat(c, d) && (a[across] - c[across]).abs() < 5.0 {
            let end = a[axis].max(b[axis]).min(c[axis].max(d[axis]));
            return end - a[axis].min(b[axis]).max(c[axis].min(d[axis]));
        }
    }
    0.0
}

/// Whether two pieces have a point in common.
fn meet(a: Piece, b: Piece) -> bool {
    (0..2).all(|axis| {
        let low = a.0[axis].min(a.1[axis]).max(b.0[axis].min(b.1[axis]));
        let high = a.0[axis].max(a.1[axis]).min(b.0[axis].max(b.1[axis]));
        low < high + 0.1
    })
}

/// Whether a signal hangs together from where it starts.
fn whole(own: &[Piece], start: [f32; 2]) -> bool {
    let mut reached: Vec<bool> = own.iter().map(|piece| on(start, *piece)).collect();
    loop {
        let before = reached.clone();
        for (a, piece) in own.iter().enumerate() {
            reached[a] |= own
                .iter()
                .enumerate()
                .any(|(b, other)| before[b] && meet(*piece, *other));
        }
        if before == reached {
            return reached.iter().all(|r| *r);
        }
    }
}

fn check(logic: &Logic, places: &LogicPlaces) {
    let signals: Vec<Vec<Piece>> = (0..logic.source.len())
        .map(|signal| pieces(places, signal))
        .collect();
    for (signal, own) in signals.iter().enumerate() {
        for &(a, b) in own {
            let flat = (a[0] - b[0]).abs() < 0.1 || (a[1] - b[1]).abs() < 0.1;
            assert!(flat && a.iter().chain(&b).all(|v| v.is_finite()));
        }
        for (a, b) in signals[signal + 1..]
            .iter()
            .flatten()
            .flat_map(|b| own.iter().map(move |a| (a, b)))
        {
            assert!(shared(*a, *b) < 0.1, "two signals share {a:?} {b:?}");
        }
        let source = logic.source[signal];
        let (from, out) = (places.parts[source], &places.shapes[source]);
        let pin = out.outputs[signal - logic.first[source]];
        let start = [from[0] + out.size[0], from[1] + pin];
        assert!(whole(own, start), "{start:?} {own:?}");
    }
    for (at, part) in logic.parts.iter().enumerate() {
        let ([x, y], shape) = (places.parts[at], &places.shapes[at]);
        for (pin, signal) in shape.inputs.iter().zip(&logic.links[at]) {
            let end = [x, y + pin];
            assert!(signals[*signal].iter().any(|piece| on(end, *piece)));
        }
        let ([w, h], deep) = (shape.size, shape.depths.iter().fold(0.5, |a, b| b.max(a)));
        for (a, b) in signals.iter().flatten() {
            let apart = a[0].max(b[0]) < x + deep + 0.1
                || a[0].min(b[0]) > x + w - 0.5
                || a[1].max(b[1]) < y - h / 2.0 + 0.5
                || a[1].min(b[1]) > y + h / 2.0 - 0.5;
            assert!(apart, "a wire runs through {:?}", part.id);
        }
        for (other, b) in places.parts.iter().enumerate().skip(at + 1) {
            let [bw, bh] = places.shapes[other].size;
            let across = (y - b[1]).abs() >= (h + bh) / 2.0 + 8.0;
            assert!(across || x + w < b[0] || b[0] + bw < x, "two parts touch");
        }
    }
}

fn random(seed: &mut u64, gates: usize, loops: bool) -> Logic {
    let mut parts: Vec<LogicPart> = (0..3)
        .map(|at| LogicPart::input(at.to_string(), "Input"))
        .collect();
    let count = gates + 3;
    for at in 3..count {
        let below = if loops { count } else { at };
        let inputs = 1 + next(seed) % 4;
        let signals: Vec<Signal> = (0..inputs)
            .map(|_| Signal::of((next(seed) % below).to_string()))
            .collect();
        if next(seed).is_multiple_of(7) {
            let named = signals.into_iter().map(|signal| ("D", signal));
            let block = LogicPart::block(at.to_string(), "Block", named, ["Q", "N", "C"]);
            parts.push(block);
        } else {
            let kind = GateKind::ALL[next(seed) % 8];
            parts.push(LogicPart::gate(at.to_string(), kind, signals));
        }
    }
    let last = Signal::of((count - 1).to_string());
    parts.push(LogicPart::output("out", "Out", last));
    Logic::new(parts).expect("a circuit")
}

#[test]
fn cir020_wires_reach_every_pin_and_never_share_a_line_or_cross_a_part() {
    for logic in [adder(), latch()] {
        check(&logic, &placed(&logic));
        let logic = logic.norm(Norm::Us);
        check(&logic, &placed(&logic));
    }
    let mut seed = 11;
    for round in 0..240 {
        let norm = if round % 2 == 0 { Norm::Iec } else { Norm::Us };
        let logic = random(&mut seed, round % 24, round % 3 == 0).norm(norm);
        check(&logic, &placed(&logic));
    }
}

#[test]
fn cir021_signals_run_from_left_to_right_and_inputs_keep_their_order() {
    let logic = adder();
    let places = placed(&logic);
    assert_eq!(places, placed(&logic));
    for (at, part) in logic.parts.iter().enumerate() {
        for signal in &logic.links[at] {
            assert!(places.parts[logic.source[*signal]][0] < places.parts[at][0]);
        }
        if part.kind == LogicKind::Input && at > 0 {
            assert!(places.parts[at][1] > places.parts[at - 1][1]);
        }
    }
    // The two gates of a latch stand one above the other.
    let latch = placed(&latch());
    assert!((latch.parts[2][0] - latch.parts[3][0]).abs() < 0.1);
}

#[test]
fn cir022_the_largest_circuit_is_arranged_too() {
    let mut seed = 3;
    let logic = random(&mut seed, MOST_LOGIC_PARTS - 4, true);
    let places = placed(&logic);
    assert!(places.parts.iter().flatten().all(|v| v.is_finite()));
}

#[test]
fn cir030_every_part_is_named_with_its_kind_value_and_sources() {
    let drawing = drawn(&adder());
    let told = |id: &str, drawing: &Drawing| {
        let part = drawing.parts().iter().find(|part| part.id == Id::new(id));
        part.map(|part| (part.name.clone(), part.detail.clone()))
            .expect("the part")
    };
    assert_eq!(told("a", &drawing).1, "Input; value 1");
    let (name, detail) = told("x2", &drawing);
    assert_eq!(
        (name.as_str(), detail.as_str()),
        ("XOR gate", "value 0; takes XOR gate, C")
    );
    let latch = drawn(&latch());
    let (name, detail) = told("not", &latch);
    assert_eq!(name, "not Q");
    assert_eq!(detail, "Output; value not known; takes NOR gate");
    let turned = Logic::new(vec![
        LogicPart::input("a", "A"),
        LogicPart::input("b", "B"),
        LogicPart::gate("g", GateKind::And, [Signal::of("a").inverted(), "b".into()]),
    ]);
    let (_, detail) = told("g", &drawn(&turned.expect("a circuit")));
    assert_eq!(detail, "value not known; takes not A, B");
    // The line over a negated name is drawn, not written.
    let over = |mark: &Mark| matches!(mark, Mark::Text { words, .. } if words.contains('\u{305}'));
    assert!(!latch.marks().iter().any(over));
}

#[test]
fn cir023_what_is_1_differs_in_color_strength_and_digit() {
    let one = Logic::new(vec![
        LogicPart::input("a", "A").holding([true]),
        LogicPart::output("b", "B", "a"),
        LogicPart::output("c", "C", Signal::of("a").inverted()),
        LogicPart::input("d", "D").holding([false]),
        LogicPart::output("e", "E", "d"),
    ])
    .expect("a circuit");
    let drawing = drawn(&one);
    let looks = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Line { stroke, .. } => Some((stroke.tone, stroke.weight)),
        _ => None,
    });
    let looks: Vec<_> = looks.collect();
    assert!(looks.contains(&(Tone::Series(0), Weight::Data)));
    assert!(looks.contains(&(Tone::Ink, Weight::Outline)));
    let digits = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { words, .. } if words == "0" || words == "1" => Some(words.as_str()),
        _ => None,
    });
    assert_eq!(digits.collect::<Vec<_>>(), ["1", "1", "0", "0", "0"]);
}

#[test]
fn cir010_a_gate_without_inputs_has_no_value() {
    for kind in GateKind::ALL {
        assert_eq!(kind.output([]), None, "{kind:?}");
    }
}

#[test]
fn cir013_two_outputs_of_a_block_need_two_names() {
    let block = |outputs: [&str; 2]| {
        let inputs: [(&str, &str); 0] = [];
        Logic::new(vec![LogicPart::block("b", "B", inputs, outputs)])
    };
    assert!(block(["Q", "P"]).is_ok());
    let twice = block(["Q", "Q"]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { id }) if id == Id::new("Q")));
}

#[test]
fn crossings_are_those_of_all_pairs() {
    let mut seed = 5;
    for _ in 0..300 {
        let count = 2 + next(&mut seed) % 12;
        let mut ends = || -> Vec<f32> {
            let count = next(&mut seed) % 4;
            (0..count).map(|_| (next(&mut seed) % 20) as f32).collect()
        };
        let all: Vec<[Vec<f32>; 2]> = (0..count).map(|_| [ends(), ends()]).collect();
        let nets = all.iter().map(|[left, right]| Net::new(left, right));
        let nets: Vec<_> = nets.filter(|n| n.left.len() + n.right.len() > 1).collect();
        let within = |ends: &[f32], [low, high]: [f32; 2]| {
            ends.iter().filter(|y| **y > low && **y < high).count()
        };
        let cost = |a: usize, b: usize| {
            within(nets[b].left, nets[a].span) + within(nets[a].right, nets[b].span)
        };
        let pairs = (0..nets.len()).flat_map(|a| (0..a).map(move |b| (a, b)));
        let alone: usize = pairs.map(|(a, b)| cost(a, b).min(cost(b, a))).sum();
        assert_eq!(crossings(&nets), alone);
        let turned: Vec<_> = nets.iter().rev().copied().collect();
        assert_eq!(crossings(&turned), alone);
    }
}
