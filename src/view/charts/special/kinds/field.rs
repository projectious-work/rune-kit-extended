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
/// The lines alone, each in the color of its value (`SPR-032`).
const LINES: usize = 2;

/// The ends of the cell around each place: halfway to its neighbours.
fn edges(places: &[f64]) -> Vec<f64> {
    let first = places.first().copied().unwrap_or(0.0);
    let last = places.last().copied().unwrap_or(0.0);
    let inner = places.windows(2).map(|p| f64::midpoint(p[0], p[1]));
    [first].into_iter().chain(inner).chain([last]).collect()
}

impl Field {
    fn contour(&self, filled: bool, axes: &Axes, numbers: &Numbers, sheet: &mut Sheet<'_>) {
        let bands = self.bands().iter().filter(|_| filled);
        for band in bands {
            let tone = share(f64::midpoint(band.ends[0], band.ends[1]), self.scale());
            let corners = band.triangles.iter().flatten().map(|&p| axes.at(p));
            sheet.triangles(corners.collect(), Paint::Written(tone));
        }
        // Where a number stands, its line is interrupted; so the numbers come first.
        let lines: Vec<Vec<[[f32; 2]; 2]>> = self
            .contours()
            .iter()
            .map(|c| c.pieces.iter().map(|p| p.map(|p| axes.at(p))).collect())
            .collect();
        for (i, contour) in self.contours().iter().enumerate() {
            let words = numbers.tick(contour.level);
            let around = sheet.gaps.control + sheet.gaps.hairline;
            let half = [
                sheet.width(&words, Voice::Plain) / 2.0 + around,
                sheet.height(Voice::Plain) / 2.0,
            ];
            let room = |[x, y]: [f32; 2]| [x - half[0], y - half[1], x + half[0], y + half[1]];
            let others = || lines.iter().enumerate().filter(|&(other, _)| other != i);
            let tone = share(contour.level, self.scale());
            let (area, ink) = match filled {
                true => (Paint::Written(tone), Paint::Text),
                false => (Paint::Ground, Paint::Heat(tone)),
            };
            let gap = PLACES.iter().find_map(|along| {
                let at = (along * lines[i].len() as f32) as usize;
                let &[a, b] = lines[i].get(at)?;
                let middle = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
                let room = room(middle);
                let [left, top, wide, high] = axes.rect;
                let inside = room[0] >= left
                    && room[1] >= top
                    && room[2] <= left + wide
                    && room[3] <= top + high;
                // On another line the number would seem to belong to that one.
                let crossed =
                    |line: &[[[f32; 2]; 2]]| line.iter().any(|&p| within(p, room).is_some());
                let free = inside && !others().any(|(_, line)| crossed(line));
                (free && sheet.say_on(&words, Voice::Plain, middle, area)).then_some(room)
            });
            let mut corners = Vec::with_capacity(lines[i].len() * 6);
            for &piece in &lines[i] {
                for [a, b] in outside(piece, gap) {
                    corners.extend(thick(a, b, sheet.gaps.line));
                }
            }
            sheet.triangles(corners, ink);
        }
    }
}

/// Where along a line its number is tried, as shares of its pieces.
const PLACES: [f32; 12] = [
    0.5, 0.25, 0.75, 0.125, 0.375, 0.625, 0.875, 0.06, 0.94, 0.19, 0.44, 0.69,
];

/// The two triangles of a straight line of a width.
fn thick(a: [f32; 2], b: [f32; 2], width: f32) -> [[f32; 2]; 6] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx.hypot(dy).max(f32::MIN_POSITIVE);
    let (nx, ny) = (-dy / long * width / 2.0, dx / long * width / 2.0);
    let [p, q] = [[a[0] + nx, a[1] + ny], [a[0] - nx, a[1] - ny]];
    let [r, s] = [[b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny]];
    [p, r, s, p, s, q]
}

/// The shares of a piece of a line between which it is in a room `[left, top, right, bottom]`.
fn within([a, b]: [[f32; 2]; 2], room: [f32; 4]) -> Option<[f32; 2]> {
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for axis in [0, 1] {
        let (low, high) = (room[axis], room[axis + 2]);
        let way = b[axis] - a[axis];
        if way == 0.0 {
            if a[axis] < low || a[axis] > high {
                return None;
            }
            continue;
        }
        let (s, t) = ((low - a[axis]) / way, (high - a[axis]) / way);
        (first, last) = (first.max(s.min(t)), last.min(s.max(t)));
    }
    (first < last).then_some([first, last])
}

/// What is left of a piece of a line beside a room.
fn outside([a, b]: [[f32; 2]; 2], room: Option<[f32; 4]>) -> Vec<[[f32; 2]; 2]> {
    let Some([from, to]) = room.and_then(|room| within([a, b], room)) else {
        return vec![[a, b]];
    };
    let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let parts = [(from > 0.0, [a, at(from)]), (to < 1.0, [at(to), b])];
    parts.into_iter().filter(|p| p.0).map(|p| p.1).collect()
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
            self.contour(look.shape != LINES, &axes, numbers, sheet);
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
        vec![&texts.contours, &texts.cells, &texts.contour_lines]
    }

    fn step(&self, at: usize, step: Step) -> usize {
        grid(at, [self.x().len(), self.y().len()], turned(step))
    }

    fn ramp(&self, words: &Words<'_>) -> Option<[String; 2]> {
        Some(self.scale().map(|v| words.computed(v)))
    }

    fn ramp_paint(&self, share: f32, look: &Look<'_>) -> Paint {
        if look.shape == CELLS {
            Paint::Ramp(share)
        } else {
            Paint::Written(share)
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scc011_a_line_stops_at_the_room_of_its_number() {
        let room = [10.0, -5.0, 20.0, 5.0];
        let across = [[0.0, 0.0], [40.0, 0.0]];
        let left = outside(across, Some(room));
        assert_eq!(
            left,
            vec![[[0.0, 0.0], [10.0, 0.0]], [[20.0, 0.0], [40.0, 0.0]]]
        );
        let inside = [[12.0, 0.0], [18.0, 2.0]];
        assert!(outside(inside, Some(room)).is_empty());
        let beside = [[0.0, 9.0], [40.0, 9.0]];
        assert_eq!(outside(beside, Some(room)), vec![beside]);
        assert_eq!(outside(across, None), vec![across]);
    }
}
