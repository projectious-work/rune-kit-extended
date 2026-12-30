//! Rows whose bands lie on top of each other.

use crate::model::chart::{AxisKind, Horizon, SpecialSeries};
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, Step, grid};
use crate::view::charts::special::sheet::{Area, Axes, Paint, Sheet, Voice};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;
use crate::view::render::Numbers;

/// The most room that names take beside the rows.
const NAMES: f32 = 0.28;

/// The triangles between an edge and the base. One without an area would still leave a mark.
fn piece(from: [f32; 2], to: [f32; 2], base: f32) -> Vec<[f32; 2]> {
    let mut corners = Vec::new();
    let differs = |y: f32| y.total_cmp(&base).is_ne();
    if differs(to[1]) {
        corners.extend([[from[0], base], [to[0], base], to]);
    }
    if differs(from[1]) {
        corners.extend([[from[0], base], to, from]);
    }
    corners
}

impl Horizon {
    fn place(&self, value: f64, numbers: &Numbers) -> String {
        match self.kind() {
            AxisKind::Time => numbers.instant(value).unwrap_or_default(),
            _ => numbers.places().number(value),
        }
    }

    fn finite(series: &SpecialSeries, at: usize) -> Option<f64> {
        series
            .values
            .get(at)
            .copied()
            .flatten()
            .filter(|v| v.is_finite())
    }

    /// The places of a row between two samples, with one wherever the value enters another band, so
    /// that each band has straight edges.
    fn course(&self, series: &SpecialSeries) -> Vec<Vec<[f64; 2]>> {
        let mut runs: Vec<Vec<[f64; 2]>> = vec![Vec::new()];
        let height = self.band_height();
        let count = self.band_count() as i32;
        for (i, &x) in self.x().iter().enumerate() {
            let Some(y) = Horizon::finite(series, i) else {
                runs.push(Vec::new());
                continue;
            };
            let Some(run) = runs.last_mut() else { continue };
            if let Some(&[x0, y0]) = run.last() {
                let mut cuts: Vec<f64> = (-count..=count)
                    .map(|k| (self.base_value() + f64::from(k) * height - y0) / (y - y0))
                    .filter(|t| *t > 0.0 && *t < 1.0)
                    .collect();
                cuts.sort_by(f64::total_cmp);
                run.extend(cuts.iter().map(|t| [x0 + (x - x0) * t, y0 + (y - y0) * t]));
            }
            run.push([x, y]);
        }
        runs
    }

    fn row(
        &self,
        series: &SpecialSeries,
        [top, high]: [f32; 2],
        axes: &Axes,
        sheet: &mut Sheet<'_>,
    ) {
        let bands = self.band_count();
        let runs = self.course(series);
        for band in 0..bands {
            let tone = (band + 1) as f32 / bands as f32;
            for run in &runs {
                let mut filled: Vec<(f32, [f64; 2])> = run
                    .iter()
                    .map(|&[x, y]| (axes.x(x), self.filled(y, band)))
                    .collect();
                // A value between two gaps has no neighbour to reach: it is a narrow bar.
                if let [(x, share)] = filled[..] {
                    let half = sheet.gaps.series / 2.0;
                    filled = vec![(x - half, share), (x + half, share)];
                }
                // Above the base from the bottom, below it from the top.
                let sides = [
                    (0, top + high, -high, Paint::Above(tone)),
                    (1, top, high, Paint::Below(tone)),
                ];
                for (side, base, to, paint) in sides {
                    let edge = |f: &(f32, [f64; 2])| [f.0, base + to * f.1[side] as f32];
                    let pieces = filled.windows(2);
                    let corners = pieces.flat_map(|p| piece(edge(&p[0]), edge(&p[1]), base));
                    let corners: Vec<[f32; 2]> = corners.collect();
                    if !corners.is_empty() {
                        sheet.triangles(corners, paint);
                    }
                }
            }
        }
    }
}

impl Kind for Horizon {
    fn count(&self) -> usize {
        self.series().len() * self.x().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let places = self.x().len();
        SpecialItem::Value {
            series: self.series()[at / places].id.clone(),
            at: at % places,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let names = self.series().iter().map(|s| s.title.as_str());
        let widest = sheet.widest(names, Voice::Strong);
        let left = widest.min(sheet.size[0] * NAMES) + gaps.group;
        let time = matches!(self.kind(), AxisKind::Time);
        let numbers = look.words.texts.numbers.places();
        let write = |v: f64, step: f64, before: Option<f64>| match time {
            true => numbers.axis(v, step, Axis::Time, before),
            false => numbers.tick(v),
        };
        let axis = if time { Axis::Time } else { Axis::Linear };
        let axes = sheet.axes(
            (Some(self.ends()), axis, &write),
            (None, &|_| String::new()),
            left,
        );
        let [x0, top, wide, high] = axes.rect;
        let row = high / self.series().len().max(1) as f32;
        let gap = gaps.hairline.min(row / 4.0);
        let places = self.x();
        for (r, series) in self.series().iter().enumerate() {
            let start = top + r as f32 * row;
            self.row(series, [start + gap / 2.0, row - gap], &axes, sheet);
            let end = start + row;
            sheet.line(vec![[x0, end], [x0 + wide, end]], gaps.line, Paint::Grid);
            let name = sheet.fitted(&series.title, Voice::Strong, left - gaps.group);
            let middle = start + row / 2.0;
            sheet.say(&name, Voice::Strong, [0.0, middle], [0.0, 0.5]);
            for (i, &x) in places.iter().enumerate() {
                let at = axes.x(x);
                let before = i
                    .checked_sub(1)
                    .map_or(x0, |b| f32::midpoint(axes.x(places[b]), at));
                let after = places
                    .get(i + 1)
                    .map_or(x0 + wide, |&n| f32::midpoint(axes.x(n), at));
                let area = Area::Rect([before, start, after - before, row]);
                sheet.spot(r * places.len() + i, area, [at, middle]);
            }
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![t.row.clone(), t.place.clone(), t.value.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let places = self.x().len();
        let series = &self.series()[at / places];
        vec![
            series.title.clone(),
            self.place(self.x()[at % places], &words.texts.numbers),
            words.reading(series.values[at % places]),
        ]
    }

    fn named(&self) -> usize {
        2
    }

    fn step(&self, at: usize, step: Step) -> usize {
        grid(at, [self.x().len(), self.series().len()], step)
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let words = &look.words;
        let (base, high) = (self.base_value(), self.band_height());
        let values = || {
            let all = self.series().iter().flat_map(|s| s.values.iter().flatten());
            all.filter(|v| v.is_finite())
        };
        let sides = [
            (values().any(|&v| v > base), 1.0, &words.texts.above),
            (values().any(|&v| v < base), -1.0, &words.texts.below),
        ];
        let mut out = Vec::new();
        for (there, sign, text) in sides {
            if !there {
                continue;
            }
            for band in 0..self.band_count() {
                let tone = (band + 1) as f32 / self.band_count() as f32;
                let paint = if sign > 0.0 {
                    Paint::Above(tone)
                } else {
                    Paint::Below(tone)
                };
                let edge = |k: usize| base + sign * high * k as f64;
                let [from, to] = [band, band + 1].map(|k| words.rough(edge(k)));
                let span = fill(&words.texts.span, &[("from", &from), ("to", &to)]);
                // The first of a side says which side it is.
                let said = if band == 0 {
                    fill(text, &[("span", &span)])
                } else {
                    span
                };
                out.push(Entry::plain(Sign::Area(paint), said));
            }
        }
        out
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.horizon_summary,
            &[
                ("rows", &words.texts.numbers.count(self.series().len())),
                ("places", &words.texts.numbers.count(self.x().len())),
                ("bands", &words.texts.numbers.count(self.band_count())),
                ("height", &words.computed(self.band_height())),
                ("base", &words.value(self.base_value())),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        let all = self.series().iter().flat_map(|s| s.values.iter());
        all.for_each(|&value| left.count(value));
        left
    }
}

#[cfg(test)]
mod tests {
    use super::piece;

    #[test]
    fn no_triangle_is_without_an_area() {
        assert!(piece([0.0, 9.0], [4.0, 9.0], 9.0).is_empty());
        assert_eq!(piece([0.0, 9.0], [4.0, 5.0], 9.0).len(), 3);
        assert_eq!(piece([0.0, 5.0], [4.0, 9.0], 9.0).len(), 3);
        for (from, to) in [
            ([0.0, 9.0], [4.0, 5.0]),
            ([0.0, 5.0], [4.0, 9.0]),
            ([0.0, 5.0], [4.0, 3.0]),
        ] {
            for t in piece(from, to, 9.0).chunks(3) {
                let area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1])
                    - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
                assert!(area.abs() > 1.0, "{t:?}");
            }
        }
    }
}
