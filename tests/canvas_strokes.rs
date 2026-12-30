//! The time that the strokes of a canvas take (`cnv117`).

// Helpers of a test are test code too. A test may measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(feature = "canvas")]

use std::hint::black_box;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    CanvasColor, Course, Element, Form, Hatch, Head, Hue, PenLine, strokes,
};

/// Shapes with every hatching, curved arrows and pen lines with 80 points, in turns.
fn mixed(count: usize) -> Vec<Element> {
    let one = |at: usize| {
        let id = Id::new(format!("{at}"));
        let area = [at as f32, 0.0, 160.0, 100.0];
        let form = match at % 6 {
            0 | 1 => Form::Rectangle,
            2 => Form::Diamond,
            3 => Form::Ellipse,
            4 => {
                let points = [[0.0, 0.0], [90.0, 80.0], [200.0, 20.0]];
                let mut arrow = Element::line(id, &points, [Head::None, Head::Triangle]);
                if let Form::Line(line) = &mut arrow.form {
                    line.course = Course::Curved;
                }
                return arrow;
            }
            _ => {
                let place = |i: usize| [i as f32 * 3.0, (i as f32 / 8.0).sin() * 40.0];
                let mut pen = Element::new(id, Form::Pen(PenLine::default()), area);
                pen.set_points(&(0..80).map(place).collect::<Vec<_>>());
                return pen;
            }
        };
        let mut shape = Element::new(id, form, area);
        shape.look.fill = Some(CanvasColor::Named(Hue::Blue));
        let hatches = [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag, Hatch::Solid];
        shape.look.hatch = hatches[at / 6 % 4];
        shape
    };
    (0..count).map(one).collect()
}

#[test]
fn cnv117_a_thousand_elements_take_at_most_50_milliseconds() {
    let elements = mixed(1_000);
    // The best of a few, because other tests run at the same time.
    let best = (0..5)
        .map(|_| {
            let start = std::time::Instant::now();
            for element in &elements {
                black_box(strokes(element));
            }
            start.elapsed()
        })
        .min()
        .unwrap();
    println!("1,000 elements: {best:?}");
    // The promise is for a release build; a debug build is many times slower.
    let most = if cfg!(debug_assertions) { 1_000 } else { 50 };
    assert!(best.as_millis() < most, "{best:?}");
}
