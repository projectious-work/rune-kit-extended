//! What the special charts need of Rune's drawing interfaces: filled areas, lines and signs in colors
//! of the tokens, drawn again only when they differ.

#[cfg(feature = "charts-special")]
use rune::memo;
use rune::{Color, El, LineCap, Shape, StrokeStyle, canvas};

use crate::model::plot::{MarkerShape, StrokePattern};

/// One thing to draw, in points of the drawing.
#[derive(Clone, Debug)]
pub(crate) enum Figure {
    /// A rectangle `[left, top, width, height]`.
    Rect([f32; 4], Color),
    /// Three corners for each triangle.
    Triangles(Vec<[f32; 2]>, Color),
    /// A line through points, of a width.
    Line(Vec<[f32; 2]>, f32, StrokePattern, Color),
    /// A sign around a place, of a size.
    Sign([f32; 2], f32, MarkerShape, Color),
}

fn line(shape: Shape, points: Vec<[f32; 2]>, width: f32, dashes: StrokePattern, c: Color) -> Shape {
    let dashes = match dashes {
        StrokePattern::Solid => match points.as_slice() {
            &[from, to] => return shape.segment(from, to, width, LineCap::Butt, c),
            _ => return shape.stroke(points, width, c),
        },
        // In widths of the line, so that a strong one has the same look.
        StrokePattern::Dashed => [4.0 * width, 2.5 * width],
        StrokePattern::Dotted => [width, 2.0 * width],
    };
    let style = StrokeStyle::new()
        .with_cap(LineCap::Butt)
        .with_dash_array(dashes);
    shape.stroke_styled(points, false, width, style, c)
}

fn sign(shape: Shape, [x, y]: [f32; 2], size: f32, kind: MarkerShape, color: Color) -> Shape {
    let r = size / 2.0;
    let square = [x - r, y - r, size, size];
    match kind {
        MarkerShape::Circle => shape.rounded_rect(square, r, color),
        MarkerShape::Square => shape.rect(square, color),
        MarkerShape::Triangle => {
            shape.fill(vec![[x, y - r], [x + r, y + r], [x - r, y + r]], color)
        }
        MarkerShape::Diamond => {
            shape.fill(vec![[x, y - r], [x + r, y], [x, y + r], [x - r, y]], color)
        }
    }
}

fn shape(figures: Vec<Figure>) -> Shape {
    let shape = Shape::with_capacity(figures.len());
    figures
        .into_iter()
        .fold(shape, |shape, figure| match figure {
            Figure::Rect(rect, color) => shape.rect(rect, color),
            Figure::Triangles(corners, color) => shape.triangles(corners, [color]),
            Figure::Line(points, width, dashes, color) => line(shape, points, width, dashes, color),
            Figure::Sign(at, size, kind, color) => sign(shape, at, size, kind, color),
        })
}

fn over(drawn: El, key: String) -> El {
    drawn
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden()
}

/// The drawing of `figures` in their order, over the whole of its parent.
pub(crate) fn figures(key: String, figures: Vec<Figure>) -> El {
    over(canvas(shape(figures)), key)
}

/// The same, made only when `version` differs from the last time.
#[cfg(feature = "charts-special")]
pub(crate) fn kept_figures(key: String, version: u64, make: impl FnOnce() -> Vec<Figure>) -> El {
    memo(key.clone(), version, move || figures(key, make()))
}

/// The width of one line of `text` in a style.
pub(crate) fn width_of(text: &str, style: rune::TextStyle) -> f32 {
    rune::text::measure(text, &[], style, None).0
}
