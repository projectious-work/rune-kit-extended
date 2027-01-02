//! What formulas and structures need of Rune's drawing interfaces (`chemistry`).

use crate::view::tokens::Readable;
use rune::{Color, El, LineCap, Shape, StrokeStyle, TextStyle, canvas, col, text};

use crate::model::chemistry::{Ink, Line, MIDDLE, Sketch};

/// Gives the width of a text in the font `font`, as [`Sketch`] asks for it.
pub(crate) fn letters(font: TextStyle) -> impl Fn(&str, f32, bool) -> f32 {
    move |words, size, italic| rune::text::measure(words, &[], style(font, size, italic), None).0
}

fn style(font: TextStyle, size: f32, italic: bool) -> TextStyle {
    TextStyle {
        size,
        italic,
        line_height: (size * 1.25).ceil(),
        ..font
    }
}

fn line(shape: Shape, line: Line, color: Color) -> Shape {
    let Line {
        points,
        width,
        dashed,
    } = line;
    if dashed {
        let dashes = StrokeStyle::new()
            .with_cap(LineCap::Butt)
            .with_dash_array([2.5 * width, 2.0 * width]);
        return shape.stroke_styled(points, false, width, dashes, color);
    }
    match points.as_slice() {
        &[from, to] => shape.segment(from, to, width, LineCap::Round, color),
        _ => shape.stroke(points, width, color),
    }
}

/// The drawing in its own size, with letters in the family of `font`.
pub(crate) fn sketched(sketch: Sketch, font: TextStyle, color: impl Fn(Ink) -> Color) -> El {
    let ink = color(Ink::Text);
    let [width, height] = sketch.size.map(f32::ceil);
    let shape = Shape::with_capacity(sketch.lines.len() + sketch.patches.len());
    let shape = sketch.lines.into_iter().fold(shape, |s, l| line(s, l, ink));
    let patches = sketch.patches.into_iter();
    let shape = patches.fold(shape, |shape, patch| shape.fill(patch.0, ink));
    let words = sketch.words.into_iter().map(|word| {
        let font = style(font, word.size, word.italic);
        let [x, y] = word.at;
        text(word.text)
            .readable_by(color(word.ink))
            .font(font)
            .color(color(word.ink))
            .single_line()
            .absolute(x, y - MIDDLE * word.size - font.line_height / 2.0)
            // Rounding of its width must not cut a letter.
            .w(word.width + 1.0)
            .a11y_hidden()
    });
    let drawn = canvas(shape).absolute(0.0, 0.0).w_full().h_full();
    col()
        .size(width, height)
        .shrink_by(0.0)
        .child(drawn.a11y_hidden())
        .children(words)
}
