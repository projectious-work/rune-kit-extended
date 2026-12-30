//! Tests of where the steps of a proof stand.

use super::super::tests::{measure, number};
use super::super::{Mark, Spacing};
use super::*;

/// A tree in which each step has `wide` premises, `deep` times.
fn tree(wide: usize, deep: usize) -> Proof {
    let mut steps = Vec::new();
    let mut left = vec![(String::from("r"), 0)];
    while let Some((id, depth)) = left.pop() {
        let above: Vec<_> = (0..if depth < deep { wide } else { 0 })
            .map(|n| format!("{id}{n}"))
            .collect();
        left.extend(above.iter().map(|id| (id.clone(), depth + 1)));
        // Texts of many widths.
        let words = "a".repeat(1 + (steps.len() * 7) % 23);
        steps.push(ProofStep::new(id, words).from(above).rule("rule"));
    }
    Proof::new(steps).unwrap()
}

/// `NDG-040`: nothing lies over anything else, and a conclusion stands in the middle of its line.
#[test]
fn ndg_040_steps_keep_clear_of_each_other() {
    for proof in [tree(1, 6), tree(2, 5), tree(3, 4), tree(9, 1)] {
        let mut pen = Sketch::new(&measure, &number, Spacing::default());
        proof.sketch(&mut pen);
        let drawing = pen.finish();
        let mut boxes = Vec::new();
        for mark in drawing.marks() {
            match mark {
                Mark::Text { rect, .. } => boxes.push(*rect),
                Mark::Line { points, .. } => {
                    let [a, b] = [points[0], points[1]];
                    boxes.push([a[0], a[1] - 0.5, b[0] - a[0], 1.0]);
                }
                other => panic!("{other:?}"),
            }
        }
        for (at, a) in boxes.iter().enumerate() {
            for b in &boxes[..at] {
                let apart = a[0] + a[2] <= b[0]
                    || b[0] + b[2] <= a[0]
                    || a[1] + a[3] <= b[1]
                    || b[1] + b[3] <= a[1];
                assert!(apart, "{a:?} {b:?}");
            }
        }
        for pair in drawing.marks().chunks(3) {
            let [Mark::Line { points, .. }, _, Mark::Text { rect, .. }] = pair else {
                panic!("a line, a rule and a statement");
            };
            let middle = f32::midpoint(points[0][0], points[1][0]);
            assert!((rect[0] + rect[2] / 2.0 - middle).abs() < 0.01);
        }
    }
}

#[test]
fn trees_grow_into_the_free_room_above_shorter_ones() {
    // The wide premise far above does not push the short proof beside it away.
    let steps = vec![
        ProofStep::new("wide", "a".repeat(40)),
        ProofStep::new("low", "b").from(["wide"]),
        ProofStep::new("short", "c"),
        ProofStep::new("end", "d").from(["short", "low"]),
    ];
    let proof = Proof::new(steps).unwrap();
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    proof.sketch(&mut pen);
    let drawing = pen.finish();
    let find = |id: &str| {
        let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
        part.unwrap().area.bounds()
    };
    // The line below the wide statement is as wide as it is, so the room is that of the line.
    assert!(find("short")[0] < find("wide")[0]);
    assert_eq!(
        drawing.size()[0],
        240.0 + 2.0 * BEYOND + 24.0 + 6.0 + BEYOND
    );
}
