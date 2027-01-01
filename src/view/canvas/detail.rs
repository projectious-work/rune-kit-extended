//! How exactly elements are drawn when very many of them, or very jagged lines, are in view.

use std::collections::HashSet;

use rune::{Anim, El, el};

use crate::model::base::Id;
use crate::model::canvas::{Dashes, Element, Form, turned};
use crate::view::render::Inks;

/// The most work of all shapes that are drawn as by hand in one picture. Everyday drawings stay far below.
const MOST: f32 = 200_000.0;
/// What the outline of a shape, each point of a line and each point of the view along it cost.
const SHAPE: f32 = 100.0;
const POINT: f32 = 5.0;
const LONG: f32 = 0.08;
/// How many times the length of a solid line its dashes cost.
const DASHED: f32 = 4.0;
/// The most pieces of all plain lines together, and of one of them.
const PIECES: usize = 6_000;
const PIECE: usize = 16;

/// Which elements of a picture are drawn plainly.
#[derive(Debug, Default)]
pub(super) struct Plain {
    all: HashSet<Id>,
    /// The pieces of each plain line.
    pieces: usize,
}

fn length(points: &[[f32; 2]]) -> f32 {
    let long = |p: &[[f32; 2]]| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
    points.windows(2).map(long).sum()
}

/// What an element costs in a view of this scale.
fn work(element: &Element, scale: f32) -> f32 {
    let [_, _, w, h] = element.area;
    let (points, long) = match &element.form {
        Form::Text(_) | Form::Image(_) | Form::Object(_) | Form::Frame(_) => return 0.0,
        Form::Line(line) => (line.points.len(), length(&line.points)),
        Form::Pen(line) => (line.points.len(), length(&line.points)),
        _ => (0, 2.0 * (w + h)),
    };
    let dashed = if element.look.dashes == Dashes::Solid {
        1.0
    } else {
        DASHED
    };
    #[allow(clippy::cast_precision_loss, reason = "at most 10,000 points")]
    let points = points as f32;
    let work = SHAPE + POINT * points + LONG * dashed * long * scale;
    if work.is_finite() { work } else { MOST }
}

impl Plain {
    /// Chooses among the elements of a picture. The ones with little work keep their full drawing.
    pub(super) fn among<'a>(elements: impl Iterator<Item = &'a Element>, scale: f32) -> Plain {
        let mut all: Vec<(f32, &Element)> = elements.map(|e| (work(e, scale), e)).collect();
        if all.iter().map(|(work, _)| work).sum::<f32>() <= MOST {
            return Plain::default();
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut sum = 0.0;
        let over = all.into_iter().skip_while(|(work, _)| {
            sum += work;
            sum <= MOST
        });
        let over: Vec<&Element> = over.map(|(_, element)| element).collect();
        let is_line = |e: &&&Element| matches!(e.form, Form::Line(_) | Form::Pen(_));
        let lines = over.iter().filter(is_line).count();
        Plain {
            all: over.into_iter().map(|e| e.id.clone()).collect(),
            pieces: (PIECES / lines.max(1)).clamp(1, PIECE),
        }
    }

    pub(super) fn has(&self, element: &Element) -> bool {
        self.all.contains(&element.id)
    }

    /// The plain drawing of an element: a box, or a line with few corners. `place` gives the place of a
    /// point of the drawing in the view.
    pub(super) fn draw(
        &self,
        element: &Element,
        place: impl Fn([f32; 2]) -> [f32; 2],
        scale: f32,
        inks: Inks,
    ) -> El {
        let [x, y, w, h] = element.area;
        let wide = (element.look.width * scale).max(0.5);
        let points = match &element.form {
            Form::Line(line) => &line.points,
            Form::Pen(line) => &line.points,
            form => {
                let [left, top] = place([x, y]);
                let size = [w * scale, h * scale];
                let round = match form {
                    Form::Ellipse => size[0].min(size[1]) / 2.0,
                    _ => 0.0,
                };
                let sheet = el()
                    .absolute(left, top)
                    .size(size[0], size[1])
                    .radius(round)
                    .border(wide, inks.line)
                    .rotate(element.angle)
                    .rotate_motion(Anim::INSTANT);
                return if element.look.fill.is_some() {
                    sheet.fill(inks.area)
                } else {
                    sheet
                };
            }
        };
        let last = points.len().saturating_sub(1);
        let middle = [w / 2.0, h / 2.0];
        let corners = (0..=self.pieces).filter_map(|at| points.get(last * at / self.pieces));
        let corners: Vec<[f32; 2]> = corners
            .map(|point| turned(*point, middle, element.angle))
            .map(|[px, py]| place([x + px, y + py]))
            .collect();
        let pieces = corners.windows(2).filter(|p| p[0] != p[1]).map(|p| {
            let [dx, dy] = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
            let long = dx.hypot(dy);
            let [mx, my] = [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0];
            el().absolute(mx - long / 2.0, my - wide / 2.0)
                .size(long, wide)
                .rotate(dy.atan2(dx))
                .rotate_motion(Anim::INSTANT)
                .fill(inks.line)
        });
        el().absolute(0.0, 0.0).a11y_hidden().children(pieces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::canvas::PenLine;

    fn pen(id: usize, points: usize) -> Element {
        let at = |i: usize| if i.is_multiple_of(2) { 0.0 } else { 400.0 };
        let points = (0..points).map(|i| [at(i), at(i / 2)]).collect();
        let line = PenLine {
            points,
            pressures: Vec::new(),
        };
        let area = [0.0, 0.0, 400.0, 400.0];
        Element::new(Id::new(format!("p{id}")), Form::Pen(line), area)
    }

    #[test]
    fn sec006_jagged_lines_and_very_many_shapes_are_drawn_plainly() {
        let shape = |at: usize| {
            let area = [0.0, 0.0, 120.0, 80.0];
            Element::new(Id::new(format!("s{at}")), Form::Ellipse, area)
        };
        let some: Vec<Element> = (0..500).map(shape).collect();
        assert!(Plain::among(some.iter(), 1.0).all.is_empty());
        let mut all = some;
        all.extend((0..100).map(|at| pen(at, 1_000)));
        let plain = Plain::among(all.iter(), 1.0);
        // The shapes stay as they are.
        assert!(!all[..500].iter().any(|e| plain.has(e)));
        assert!(plain.all.len() > 90);
        let many: Vec<Element> = (0..19_000).map(shape).collect();
        let plain = Plain::among(many.iter(), 1.0);
        assert!((16_000..18_900).contains(&plain.all.len()));
    }
}
