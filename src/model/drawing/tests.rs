//! Tests of the pen and its curves.

use super::{Anchor, Area, Paint, Sketch, Spacing, Stroke, Tone, Type, arc, bow, corners, middle};
use crate::model::base::Id;

/// A letter is 6 wide and a line 16 high.
pub(super) fn measure(words: &str, _: Type) -> [f32; 2] {
    [words.chars().count() as f32 * 6.0, 16.0]
}

pub(super) fn number(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.1 && (a[1] - b[1]).abs() < 0.1
}

#[test]
fn a_drawing_begins_at_zero_with_its_parts() {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    pen.circle([-10.0, 5.0], 10.0, Paint::node(Tone::Series(0)));
    pen.part(&Id::new("a"), "A", "", Area::Disc([-10.0, 5.0], 10.0));
    pen.text([10.0, 5.0], Anchor::Right, "ab", Type::Small, Tone::Ink);
    let drawing = pen.finish();
    assert_eq!(drawing.size(), [46.0, 20.0]);
    assert_eq!(drawing.hit([10.0, 10.0], 0.0), Some(0));
    assert_eq!(drawing.hit([24.0, 10.0], 0.0), None);
    assert_eq!(drawing.hit([24.0, 10.0], 5.0), Some(0));
}

#[test]
fn places_that_are_no_numbers_are_left_out_and_told() {
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    pen.line([[0.0, 0.0], [f32::NAN, 1.0]], Stroke::default());
    pen.line([[0.0, 0.0], [1.0e9, 1.0]], Stroke::default());
    let drawing = pen.finish();
    assert!(drawing.is_cut() && drawing.marks().is_empty());
}

#[test]
fn a_bow_leaves_to_the_left_of_its_way() {
    let line = bow([0.0, 0.0], [100.0, 0.0], 30.0);
    let (at, along) = middle(&line);
    assert!(near(at, [50.0, -13.4]), "{at:?}");
    assert!(near(along, [1.0, 0.0]));
    assert_eq!(Anchor::beside(along, true), Anchor::Above);
    assert_eq!(Anchor::beside(along, false), Anchor::Below);
}

#[test]
fn arcs_count_their_angles_as_in_mathematics() {
    let line = arc([0.0, 0.0], [10.0, 10.0], 0.0, 90.0);
    assert!(near(line[0], [10.0, 0.0]) && near(line[line.len() - 1], [0.0, -10.0]));
}

#[test]
fn rounded_corners_keep_the_ends() {
    let line = corners(&[[0.0, 0.0], [50.0, 0.0], [50.0, 50.0]], 8.0);
    assert_eq!((line[0], line[line.len() - 1]), ([0.0, 0.0], [50.0, 50.0]));
    assert!(!line.contains(&[50.0, 0.0]));
}

#[test]
fn of_two_parts_the_smaller_one_is_hit_and_a_hole_belongs_to_neither() {
    let square = |a: f32, b: f32| vec![[a, a], [b, a], [b, b], [a, b]];
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    pen.region(
        vec![square(0.0, 90.0), square(30.0, 60.0)],
        Paint::node(Tone::Ink),
    );
    pen.part(
        &Id::new("small"),
        "",
        "",
        Area::Rect([0.0, 0.0, 20.0, 20.0]),
    );
    let rings = vec![square(0.0, 90.0), square(30.0, 60.0)];
    pen.part(&Id::new("ring"), "", "", Area::Region(rings));
    let drawing = pen.finish();
    assert_eq!(drawing.hit([10.0, 10.0], 0.0), Some(0));
    assert_eq!(drawing.hit([80.0, 80.0], 0.0), Some(1));
    assert_eq!(drawing.hit([45.0, 45.0], 5.0), None);
}
