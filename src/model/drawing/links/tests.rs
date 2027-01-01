//! Tests of the ways of arrows between nodes and of the places of their names.

use super::super::tests::{measure, number};
use super::super::{Mark, Sketch, Spacing};
use super::*;

/// Points along a line that lie close together.
fn dense(line: &[[f32; 2]]) -> impl Iterator<Item = [f32; 2]> {
    line.windows(2).flat_map(|pair| {
        let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
        let steps = ((bx - ax).hypot(by - ay) / 6.0).ceil().clamp(1.0, 1_000.0);
        let at = move |n: u16| {
            let share = f32::from(n) / steps;
            [ax + (bx - ax) * share, ay + (by - ay) * share]
        };
        (0..=steps as u16).map(at)
    })
}

const R: f32 = 20.0;

fn disc(x: f32, y: f32) -> Node {
    Node {
        at: [x, y],
        form: Form::Disc(R),
    }
}

fn link(from: usize, to: usize, words: &str) -> Link {
    Link {
        ends: [from, to],
        words: words.into(),
        stroke: Stroke::default(),
        tone: Tone::Ink,
    }
}

#[test]
fn drw_031_an_arrow_goes_around_a_node_in_its_way() {
    let nodes = [disc(0.0, 0.0), disc(80.0, 0.0), disc(160.0, 0.0)];
    let lines = Ways::new(&nodes).lead(&[link(0, 2, ""), link(0, 1, "")]);
    let near = |line: &[[f32; 2]]| {
        let far = dense(line).map(|[x, y]| (x - 80.0).hypot(y));
        far.fold(f32::MAX, f32::min)
    };
    assert!(near(&lines[0]) > R + CLEAR, "{}", near(&lines[0]));
    // The other one is straight, from outline to outline.
    assert!(lines[1].len() == 2 && middle(&lines[1]).0[1].abs() < 0.01);
}

#[test]
fn drw_031_to_and_fro_are_two_bends() {
    let nodes = [disc(0.0, 0.0), disc(100.0, 0.0)];
    let lines = Ways::new(&nodes).lead(&[link(0, 1, ""), link(1, 0, "")]);
    let [a, b] = [&lines[0], &lines[1]].map(|line| middle(line).0[1]);
    assert!(a < -3.0 && b > 3.0, "{a} {b}");
}

#[test]
fn a_loop_stands_where_nothing_else_is() {
    let nodes = [disc(0.0, 0.0), disc(0.0, -100.0)];
    let lines = Ways::new(&nodes).lead(&[link(0, 0, ""), link(0, 1, "")]);
    // The other node is above, so the loop is below.
    assert!(middle(&lines[0]).0[1] > R, "{:?}", lines[0]);
}

#[test]
fn drw_033_names_keep_clear_of_nodes_and_lines() {
    let nodes = [
        disc(0.0, 0.0),
        disc(200.0, 0.0),
        disc(100.0, -60.0),
        disc(100.0, 80.0),
    ];
    let links = [link(0, 1, "abc"), link(2, 3, "xyz"), link(0, 3, "down")];
    let lines = Ways::new(&nodes).lead(&links);
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    // Without the shift of `finish`, so that both have the same origin.
    pen.circle([0.0, 0.0], 1_000.0, super::super::Paint::default());
    draw(&links, &lines, &nodes, &mut pen);
    let drawing = pen.finish();
    let rects = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { rect, .. } => Some(*rect),
        _ => None,
    });
    let rects: Vec<_> = rects.collect();
    assert_eq!(rects.len(), 3);
    let shift = drawing.size()[0] / 2.0;
    for (own, rect) in rects.iter().enumerate() {
        let rect = [rect[0] - shift, rect[1] - shift, rect[2], rect[3]];
        assert!(nodes.iter().all(|n| !over(rect, n.form.bounds(n.at))));
        for (_, line) in lines.iter().enumerate().filter(|(at, _)| *at != own) {
            assert!(dense(line).all(|[x, y]| !over(rect, [x, y, 0.1, 0.1])));
        }
    }
}

/// Where no place is free, a name rather touches a line than another name.
#[test]
fn drw_033_names_do_not_lie_on_each_other() {
    let nodes = [disc(0.0, 0.0), disc(110.0, -20.0), disc(100.0, 60.0)];
    let links = [
        link(0, 1, "long name one"),
        link(1, 0, "long name two"),
        link(0, 2, "long name three"),
    ];
    let lines = Ways::new(&nodes).lead(&links);
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    draw(&links, &lines, &nodes, &mut pen);
    let drawing = pen.finish();
    let rects = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { rect, .. } => Some(*rect),
        _ => None,
    });
    let rects: Vec<_> = rects.collect();
    for (at, a) in rects.iter().enumerate() {
        assert!(rects[at + 1..].iter().all(|b| !over(*a, *b)), "{rects:?}");
    }
}
