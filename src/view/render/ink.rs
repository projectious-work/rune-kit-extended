//! What the special inputs need of Rune's drawing and text measurement interfaces: the lines of a
//! signature, the modules of a barcode and the width of a digit.

use rune::{Color, El, Shape, TextStyle, canvas_with};

/// The width of a line of a signature, as a share of the width of its pad.
const LINE: f32 = 0.006;

/// The width of a digit in a style in which all are as wide.
pub(crate) fn digit_width(style: TextStyle) -> f32 {
    rune::text::measure("0", &[], style, None).0
}

/// The lines, whose places are shares of the width of the drawing. It fills its parent.
pub(crate) fn pen_lines(lines: &[Vec<[f32; 2]>], ink: Color) -> El {
    let lines = lines.to_vec();
    let draw = move |[width, _]: [f32; 2], _: f32| {
        let thick = width * LINE;
        lines
            .iter()
            .fold(Shape::with_capacity(lines.len()), |shape, line| {
                let points = line.iter().map(|at| at.map(|v| v * width));
                let points: Vec<[f32; 2]> = points.collect();
                if let [[x, y]] = points.as_slice() {
                    let dot = [x - thick, y - thick, 2.0 * thick, 2.0 * thick];
                    shape.rounded_rect(dot, thick, ink)
                } else {
                    shape.stroke(points, thick, ink)
                }
            })
    };
    canvas_with(draw).w_full().h_full().a11y_hidden()
}

/// Rectangles in units of modules in a drawing of `width` by `height` modules that fills its
/// parent. Edges stand on whole pixels, so that no gray edge disturbs a scanner.
pub(crate) fn modules(rects: Vec<[usize; 4]>, width: usize, height: usize, ink: Color) -> El {
    let draw = move |[wide, high]: [f32; 2], scale: f32| {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        let snap = |v: f32| (v * scale).round() / scale;
        let (x, y) = (wide / width.max(1) as f32, high / height.max(1) as f32);
        rects
            .iter()
            .fold(Shape::with_capacity(rects.len()), |shape, r| {
                let [left, top, w, h] = r.map(|v| v as f32);
                let from = [snap(left * x), snap(top * y)];
                let to = [snap((left + w) * x), snap((top + h) * y)];
                shape.rect([from[0], from[1], to[0] - from[0], to[1] - from[1]], ink)
            })
    };
    canvas_with(draw).w_full().h_full().a11y_hidden()
}
