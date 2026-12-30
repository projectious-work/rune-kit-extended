//! Values on a grid: areas between lines of equal value, or one cell for each value.

use crate::model::chart::{Field, Reading};
use crate::model::plot::{Axis, StrokePattern};
use crate::view::charts::special::kind::{Kind, Look, Step, grid, turned};
use crate::view::charts::special::sheet::{Area, Axes, Paint, Sheet, Voice, share};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::{SpecialMessages, fill};
use crate::view::render::Numbers;

const CELLS: usize = 1;

/// The ends of the cell around each place: halfway to its neighbours.
fn edges(places: &[f64]) -> Vec<f64> {
    let first = places.first().copied().unwrap_or(0.0);
    let last = places.last().copied().unwrap_or(0.0);
    let inner = places.windows(2).map(|p| f64::midpoint(p[0], p[1]));
    [first].into_iter().chain(inner).chain([last]).collect()
}

impl Field {
    fn contour(&self, axes: &Axes, numbers: &Numbers, sheet: &mut Sheet<'_>) {
        for band in self.bands() {
            let tone = share(f64::midpoint(band.ends[0], band.ends[1]), self.scale());
            let corners = band.triangles.iter().flatten().map(|&p| axes.at(p));
            sheet.triangles(corners.collect(), Paint::Ramp(tone));
        }
        for contour in self.contours() {
            let mut corners = Vec::with_capacity(contour.pieces.len() * 6);
            let half = sheet.gaps.line / 2.0;
            for piece in &contour.pieces {
                let [a, b] = piece.map(|p| axes.at(p));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let long = dx.hypot(dy).max(f32::MIN_POSITIVE);
                let (nx, ny) = (-dy / long * half, dx / long * half);
                let [p, q] = [[a[0] + nx, a[1] + ny], [a[0] - nx, a[1] - ny]];
                let [r, s] = [[b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny]];
                corners.extend([p, r, s, p, s, q]);
            }
            sheet.triangles(corners, Paint::Text);
        }
        for contour in self.contours() {
            // A few places are tried, so that the labels do not cover each other.
            let words = numbers.tick(contour.level);
            let count = contour.pieces.len();
            for at in [count / 2, count / 4, 3 * count / 4, count / 8] {
                let Some(&[a, b]) = contour.pieces.get(at) else {
                    continue;
                };
                let middle = [f64::midpoint(a[0], b[0]), f64::midpoint(a[1], b[1])];
                if sheet.say_over(&words, Voice::Plain, axes.at(middle)) {
                    break;
                }
            }
        }
    }
}

impl Kind for Field {
    fn count(&self) -> usize {
        self.x().len() * self.y().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let columns = self.x().len();
        SpecialItem::Place {
            column: at % columns,
            row: at / columns,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let ends = |places: &[f64]| {
            let first = places.first().copied().unwrap_or(0.0);
            Some([first, places.last().copied().unwrap_or(1.0)])
        };
        let numbers = &look.words.texts.numbers;
        let places = numbers.places();
        let write = |v: f64| numbers.tick(v);
        let axes = sheet.axes(
            (ends(self.x()), Axis::Linear, &|v, _, _| places.tick(v)),
            (ends(self.y()), &write),
            0.0,
        );
        let (across, along) = (edges(self.x()), edges(self.y()));
        let columns = self.x().len();
        if look.shape != CELLS {
            self.contour(&axes, numbers, sheet);
        }
        let [left, top, wide, high] = axes.rect;
        if look.shape == CELLS {
            // The grid would else show where there is no value.
            sheet.rect([left, top, wide, high], Paint::Ground);
        }
        for row in 0..self.y().len() {
            for column in 0..columns {
                let [x, end] = [across[column], across[column + 1]].map(|v| axes.x(v));
                let [y, up] = [along[row], along[row + 1]].map(|v| axes.y(v));
                let rect = [x, up, end - x, y - up];
                if look.shape == CELLS
                    && let Some(value) = self.reading(column, row).value()
                {
                    sheet.rect(rect, Paint::Ramp(share(value, self.scale())));
                }
                let anchor = axes.at([self.x()[column], self.y()[row]]);
                sheet.spot(row * columns + column, Area::Rect(rect), anchor);
            }
        }
        let around = vec![
            [left, top],
            [left + wide, top],
            [left + wide, top + high],
            [left, top + high],
            [left, top],
        ];
        sheet.dashed(around, sheet.gaps.line, StrokePattern::Solid, Paint::Axis);
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![t.column.clone(), t.row.clone(), t.value.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let columns = self.x().len();
        let (column, row) = (at % columns, at / columns);
        vec![
            words.texts.numbers.places().computed(self.x()[column]),
            words.texts.numbers.computed(self.y()[row]),
            match self.reading(column, row) {
                Reading::Value(v) => words.computed(v),
                Reading::Missing => words.reading(None),
                Reading::NotFinite => words.reading(Some(f64::NAN)),
            },
        ]
    }

    fn named(&self) -> usize {
        2
    }

    fn shapes<'a>(&self, texts: &'a SpecialMessages) -> Vec<&'a str> {
        vec![&texts.contours, &texts.cells]
    }

    fn step(&self, at: usize, step: Step) -> usize {
        grid(at, [self.x().len(), self.y().len()], turned(step))
    }

    fn ramp(&self, words: &Words<'_>) -> Option<[String; 2]> {
        Some(self.scale().map(|v| words.computed(v)))
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let [from, to] = self.scale().map(|v| words.computed(v));
        fill(
            &words.texts.field_summary,
            &[
                ("columns", &words.texts.numbers.count(self.x().len())),
                ("rows", &words.texts.numbers.count(self.y().len())),
                ("from", &from),
                ("to", &to),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for row in 0..self.y().len() {
            for column in 0..self.x().len() {
                match self.reading(column, row) {
                    Reading::Missing => left.missing += 1,
                    Reading::NotFinite => left.not_finite += 1,
                    Reading::Value(_) => {}
                }
            }
        }
        left
    }
}
