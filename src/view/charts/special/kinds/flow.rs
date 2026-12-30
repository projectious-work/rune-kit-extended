//! Vectors on a grid: an arrow at each place, or lines that follow them.

use crate::model::chart::Flow;
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, Step, grid, turned};
use crate::view::charts::special::sheet::{Area, Axes, Paint, Sheet};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::{SpecialMessages, fill};

/// The least distance of two arrows, in points; where the places are closer, some are left out.
const APART: f32 = 12.0;
/// How long the head of an arrow is at most, in signs.
const HEAD: f32 = 1.0;
/// How wide the widest line is, in lines of a series.
const WIDEST: f32 = 2.0;
/// How many points of a line have one width.
const PIECE: usize = 10;

const ARROWS: usize = 0;

/// The head of an arrow that ends at `tip`.
fn head(tip: [f32; 2], [dx, dy]: [f32; 2], long: f32, sheet: &mut Sheet<'_>) {
    let base = [tip[0] - dx * long, tip[1] - dy * long];
    let side = long * 0.42;
    let corners = [
        tip,
        [base[0] - dy * side, base[1] + dx * side],
        [base[0] + dy * side, base[1] - dx * side],
    ];
    sheet.triangles(corners.to_vec(), Paint::Series(0));
}

/// The places with half a step around them, so that arrows at the edge have room.
fn roomy(places: &[f64]) -> [f64; 2] {
    let (first, last) = (places[0], places[places.len() - 1]);
    let half = (last - first) / (places.len() - 1) as f64 / 2.0;
    [first - half, last + half]
}

impl Flow {
    fn arrows(&self, axes: &Axes, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [columns, rows] = [self.x().len(), self.y().len()];
        let apart = [axes.rect[2] / columns as f32, axes.rect[3] / rows as f32];
        let every = apart.map(|a| (APART / a.max(0.01)).ceil().max(1.0) as usize);
        let most = (apart[0] * every[0] as f32).min(apart[1] * every[1] as f32) * 0.95;
        let strongest = self.strongest();
        for row in (0..rows).step_by(every[1]) {
            for column in (0..columns).step_by(every[0]) {
                let Some([u, v]) = self.vector(column, row) else {
                    continue;
                };
                let at = axes.at([self.x()[column], self.y()[row]]);
                let strength = Flow::strength([u, v]);
                let Some(to) = heading([u, v], strongest, axes) else {
                    // Nothing moves here.
                    sheet.rect(
                        [
                            at[0] - gaps.line,
                            at[1] - gaps.line,
                            2.0 * gaps.line,
                            2.0 * gaps.line,
                        ],
                        Paint::Series(0),
                    );
                    continue;
                };
                let long = most * (strength / strongest) as f32;
                let tail = [at[0] - to[0] * long / 2.0, at[1] - to[1] * long / 2.0];
                let tip = [at[0] + to[0] * long / 2.0, at[1] + to[1] * long / 2.0];
                let point = (gaps.sign * HEAD).min(long * 0.6);
                let neck = [tip[0] - to[0] * point * 0.8, tip[1] - to[1] * point * 0.8];
                sheet.line(vec![tail, neck], gaps.strong, Paint::Series(0));
                head(tip, to, point, sheet);
            }
        }
    }

    fn courses(&self, axes: &Axes, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let ends = |p: &[f64]| [p[0], p[p.len() - 1]];
        let ([x0, x1], [y0, y1]) = (ends(self.x()), ends(self.y()));
        let strongest = self.strongest();
        let place = |[a, b]: [f64; 2]| axes.at([x0 + (x1 - x0) * a, y0 + (y1 - y0) * b]);
        for line in self.lines() {
            let mut from = 0;
            while from + 1 < line.len() {
                // The last point again, so that the pieces meet.
                let to = (from + PIECE).min(line.len() - 1);
                let strength = self
                    .between(line[usize::midpoint(from, to)])
                    .map_or(0.0, Flow::strength);
                let part = (strength / strongest).clamp(0.0, 1.0) as f32;
                let wide = gaps.line + (WIDEST * gaps.series - gaps.line) * part;
                let piece = line[from..=to].iter().map(|&p| place(p)).collect();
                sheet.line(piece, wide, Paint::Series(0));
                from = to;
            }
            let middle = line.len() / 2;
            let (a, b) = (place(line[middle - 1]), place(line[middle]));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let long = dx.hypot(dy);
            if long > 0.0 {
                head(b, [dx / long, dy / long], gaps.sign * HEAD, sheet);
            }
        }
    }
}

/// The direction of a vector on the screen, whose axes have scales of their own.
fn heading([u, v]: [f64; 2], strongest: f64, axes: &Axes) -> Option<[f32; 2]> {
    if strongest <= 0.0 {
        return None;
    }
    let [across, up] = axes.per_unit();
    let to = [u / strongest * across, -(v / strongest) * up];
    let long = to[0].hypot(to[1]);
    (long > 0.0 && long.is_finite()).then(|| to.map(|d| (d / long) as f32))
}

impl Kind for Flow {
    fn count(&self) -> usize {
        self.x().len() * self.y().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Place {
            column: at % self.x().len(),
            row: at / self.x().len(),
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let numbers = look.words.texts.numbers.places();
        let axes = sheet.axes(
            (Some(roomy(self.x())), Axis::Linear, &|v, _, _| {
                numbers.tick(v)
            }),
            (Some(roomy(self.y())), &|v| numbers.tick(v)),
            0.0,
        );
        if look.shape == ARROWS {
            self.arrows(&axes, sheet);
        } else {
            self.courses(&axes, sheet);
        }
        for (row, &y) in self.y().iter().enumerate() {
            for (column, &x) in self.x().iter().enumerate() {
                let at = axes.at([x, y]);
                sheet.spot(row * self.x().len() + column, Area::Dot(at), at);
            }
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![
            t.column.clone(),
            t.row.clone(),
            t.strength.clone(),
            t.direction.clone(),
        ]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        let (column, row) = (at % self.x().len(), at / self.x().len());
        let given = self.given(column, row);
        let angle = self.vector(column, row).and_then(Flow::angle);
        let angle = angle.map_or_else(
            || t.missing.clone(),
            |a| {
                let value = t.numbers.computed((a * 10.0).round() / 10.0);
                fill(&t.degrees, &[("value", &value)])
            },
        );
        let places = t.numbers.places();
        let strength = given.map(Flow::strength);
        vec![
            places.computed(self.x()[column]),
            places.computed(self.y()[row]),
            strength
                .filter(|s| s.is_finite())
                .map_or_else(|| words.reading(strength), |s| words.rough(s)),
            angle,
        ]
    }

    fn named(&self) -> usize {
        2
    }

    fn shapes<'a>(&self, texts: &'a SpecialMessages) -> Vec<&'a str> {
        vec![&texts.arrows, &texts.streams]
    }

    fn step(&self, at: usize, step: Step) -> usize {
        grid(at, [self.x().len(), self.y().len()], turned(step))
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let most = self.strongest();
        if most <= 0.0 {
            return Vec::new();
        }
        let t = look.words.texts;
        let text = if look.shape == ARROWS {
            &t.longest_arrow
        } else {
            &t.widest_line
        };
        let words = fill(text, &[("value", &look.words.rough(most))]);
        vec![Entry::plain(Sign::Course(0), words)]
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let count = |n: usize| words.texts.numbers.count(n);
        fill(
            &words.texts.flow_summary,
            &[
                ("columns", &count(self.x().len())),
                ("rows", &count(self.y().len())),
                ("strongest", &words.rough(self.strongest())),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for at in 0..self.count() {
            let given = self.given(at % self.x().len(), at / self.x().len());
            left.count(given.map(Flow::strength));
        }
        left
    }
}
