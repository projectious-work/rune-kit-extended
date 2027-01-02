//! What fingerings and tablature need of Rune's drawing interfaces (`chords`).

use crate::view::tokens::Readable;
use rune::{Color, El, LineCap, Shape, TextStyle, canvas, col, text};

use crate::model::chords::{Part, Role, Sheet};

fn style(font: TextStyle, size: f32) -> TextStyle {
    TextStyle {
        size,
        line_height: (size * 1.25).ceil(),
        ..font
    }
}

/// Gives the width of words in the font `font`.
pub(crate) fn letters_of(font: TextStyle) -> impl Fn(&str, f32) -> f32 {
    move |words, size| rune::text::measure(words, &[], style(font, size), None).0
}

/// The drawing in its own size, with letters in the family of `font`.
pub(crate) fn sheet(sheet: Sheet, font: TextStyle, color: impl Fn(Role) -> Color) -> El {
    let [width, height] = sheet.size.map(f32::ceil);
    let mut shape = Shape::with_capacity(sheet.parts.len());
    let mut words = Vec::new();
    for part in sheet.parts {
        shape = match part {
            Part::Line(points, width, role) => match points.as_slice() {
                &[from, to] => shape.segment(from, to, width, LineCap::Round, color(role)),
                _ => shape.stroke(points, width, color(role)),
            },
            Part::Area(corners, role) => shape.fill(corners, color(role)),
            Part::Round(rect, radius, role) => shape.rounded_rect(rect, radius, color(role)),
            Part::Words([x, y], said, size, role) => {
                let font = style(font, size);
                // Rounding of its width must not cut a letter.
                let wide = rune::text::measure(&said, &[], font, None).0.ceil() + 1.0;
                words.push(
                    text(said)
                        .readable_by(color(role))
                        .font(font)
                        .color(color(role))
                        .single_line()
                        .absolute(x - wide / 2.0, y - font.line_height / 2.0)
                        .w(wide)
                        .a11y_hidden(),
                );
                shape
            }
        };
    }
    let drawn = canvas(shape).absolute(0.0, 0.0).w_full().h_full();
    col()
        .size(width, height)
        .shrink_by(0.0)
        .child(drawn.a11y_hidden())
        .children(words)
}
