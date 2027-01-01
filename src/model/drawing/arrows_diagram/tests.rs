//! Tests of how the arrows of a diagram run and where their labels stand.

use super::super::tests::{measure, number};
use super::super::{Area, Drawing, Mark, Picture, Sketch, Spacing};
use super::*;

fn drawn(diagram: &CommutativeDiagram) -> Drawing {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    diagram.sketch(&mut pen);
    pen.finish()
}

fn object(id: &str, column: f32, row: f32) -> DiagramObject {
    DiagramObject::new(id, id, column, row)
}

fn arrow(id: &str, from: &str, to: &str) -> DiagramArrow {
    DiagramArrow::new(id, from, to).label(id)
}

fn square() -> CommutativeDiagram {
    let objects = vec![
        object("A", 0.0, 0.0).pullback(),
        object("B", 1.0, 0.0),
        object("C", 0.0, 1.0),
        object("D", 1.0, 1.0),
    ];
    let arrows = vec![
        arrow("f", "A", "B"),
        arrow("g", "A", "C"),
        arrow("h", "B", "D"),
        arrow("k", "C", "D"),
    ];
    CommutativeDiagram::new(objects, arrows).unwrap()
}

fn text(drawing: &Drawing, said: &str) -> [f32; 4] {
    let found = drawing.marks().iter().find_map(|mark| match mark {
        Mark::Text { rect, words, .. } if words == said => Some(*rect),
        _ => None,
    });
    found.unwrap()
}

fn line(drawing: &Drawing, id: &str) -> Vec<[f32; 2]> {
    let part = drawing
        .parts()
        .iter()
        .find(|p| p.id.as_str() == id)
        .unwrap();
    match &part.area {
        Area::Along(points) => points.clone(),
        other => panic!("{other:?}"),
    }
}

/// `NDG-024`: the labels of a square stand outside of it.
#[test]
fn ndg_024_labels_stand_outside() {
    let drawing = drawn(&square());
    let [f, g, h, k] = ["f", "g", "h", "k"].map(|id| (text(&drawing, id), line(&drawing, id)));
    assert!(f.0[1] + f.0[3] <= f.1[0][1], "above");
    assert!(g.0[0] + g.0[2] <= g.1[0][0], "to the left");
    assert!(h.0[0] >= h.1[0][0], "to the right");
    assert!(k.0[1] >= k.1[0][1], "below");
}

#[test]
fn arrows_run_straight_between_their_objects() {
    let drawing = drawn(&square());
    let f = line(&drawing, "f");
    assert_eq!(f.len(), 2);
    assert!((f[0][1] - f[1][1]).abs() < 0.01 && f[1][0] - f[0][0] >= 48.0 - 0.01);
}

/// `NDG-022`: two arrows between the same objects run beside each other, also there and back.
#[test]
fn ndg_022_arrows_between_the_same_objects_keep_apart() {
    for back in [false, true] {
        let (from, to) = if back { ("B", "A") } else { ("A", "B") };
        let objects = vec![object("A", 0.0, 0.0), object("B", 1.0, 0.0)];
        let arrows = vec![arrow("f", "A", "B"), arrow("g", from, to)];
        let drawing = drawn(&CommutativeDiagram::new(objects, arrows).unwrap());
        let (f, g) = (line(&drawing, "f"), line(&drawing, "g"));
        assert!((f[0][1] - g[0][1] + 10.0).abs() < 0.01, "{back}");
        let (above, below) = (text(&drawing, "f"), text(&drawing, "g"));
        assert!(
            above[1] + above[3] <= f[0][1] && below[1] >= g[0][1],
            "{back}"
        );
    }
}

/// `NDG-023`: an arrow goes around an object between its ends, unless it is to be straight.
#[test]
fn ndg_023_an_arrow_goes_around_an_object() {
    let made = |bend: Option<f32>| {
        let objects = (0..3u8).map(|n| object(["A", "B", "C"][usize::from(n)], f32::from(n), 0.0));
        let mut far = arrow("f", "A", "C");
        if let Some(bend) = bend {
            far = far.bend(bend);
        }
        let drawing = drawn(&CommutativeDiagram::new(objects.collect(), vec![far]).unwrap());
        line(&drawing, "f").len()
    };
    assert!(made(None) > 2);
    assert_eq!(made(Some(0.0)), 2);
}

/// `NDG-024`: no label lies on another text, whatever the arrows are.
#[test]
fn ndg_024_labels_find_room() {
    let mut objects = Vec::new();
    for row in 0..4u8 {
        for column in 0..4u8 {
            objects.push(object(
                &format!("{column}{row}"),
                f32::from(column),
                f32::from(row),
            ));
        }
    }
    let mut arrows = Vec::new();
    for row in 0..4u8 {
        for column in 0..4u8 {
            let from = format!("{column}{row}");
            for [right, down] in [[1, 0], [0, 1], [1, 1]] {
                let to = format!("{}{}", column + right, row + down);
                if column + right < 4 && row + down < 4 {
                    arrows.push(arrow(&format!("{from}-{to}"), &from, &to));
                }
            }
        }
    }
    let drawing = drawn(&CommutativeDiagram::new(objects, arrows).unwrap());
    let texts = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { rect, words, .. } => Some((*rect, words)),
        _ => None,
    });
    let texts: Vec<_> = texts.collect();
    assert_eq!(texts.len(), 16 + 33);
    for (at, (a, one)) in texts.iter().enumerate() {
        for (b, other) in &texts[..at] {
            assert!(!super::super::links::over(*a, *b), "{one} and {other}");
        }
    }
}

#[test]
fn objects_at_the_same_place_have_no_arrow_and_nothing_breaks() {
    let objects = vec![object("A", 0.0, 0.0), object("B", 0.0, 0.0)];
    let arrows = vec![arrow("f", "A", "B"), arrow("e", "A", "A")];
    let diagram = CommutativeDiagram::new(objects, arrows).unwrap();
    let cell = DiagramCell::new("c", "f", "e").label("c");
    let drawing = drawn(&diagram.cells(vec![cell]).unwrap());
    assert!(!drawing.is_cut());
    let ids: Vec<_> = drawing.parts().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["A", "B", "e"]);
}

/// `NDG-020`: arrows across the whole grid, each past many objects, are drawn in one go. Without a
/// quick answer to what is in the way, this takes seconds.
#[test]
fn ndg_020_arrows_across_the_whole_grid_are_drawn() {
    let place = |n: u16| [f32::from(n / 100) * MOST_COLUMNS, f32::from(n % 100)];
    let objects = (0..200).map(|n| {
        let [column, row] = place(n);
        object(&n.to_string(), column, row)
    });
    let arrows = (0..500_u16).map(|n| {
        let to = 100 + (n * 37 + n / 100) % 100;
        arrow(&format!("a{n}"), &(n % 100).to_string(), &to.to_string())
    });
    let diagram = CommutativeDiagram::new(objects.collect(), arrows.collect()).unwrap();
    assert_eq!(drawn(&diagram).parts().len(), 700);
}

#[test]
fn a_way_runs_into_a_box_or_past_it() {
    let rect = [10.0, 10.0, 20.0, 10.0];
    let hits = |from, to| super::super::lines::runs_into(from, to, rect);
    assert!(hits([0.0, 15.0], [40.0, 15.0]));
    assert!(hits([40.0, 25.0], [20.0, 5.0]));
    assert!(hits([15.0, 12.0], [16.0, 13.0]));
    // Beside it, before it, and past a corner although both boxes share a place.
    assert!(!hits([0.0, 9.0], [40.0, 9.0]));
    assert!(!hits([0.0, 15.0], [9.0, 15.0]));
    assert!(!hits([0.0, 15.0], [14.0, 0.0]));
}
