//! Profiles over axes that start at one middle.

use crate::model::chart::Radar;
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, Step, grid, looks};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, outward, polar, ticks};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::{SpecialMessages, fill};
use crate::view::render::Numbers;

/// How many rings the web has where the axes have different scales.
const RINGS: usize = 4;
/// The lines with their points, without areas (`SPR-031`).
const POINTS: usize = 1;
/// The lines alone.
const LINES: usize = 2;
/// The most room of a name beside the web.
const NAMES: f32 = 0.24;

impl Radar {
    fn turn(&self, axis: usize) -> f32 {
        axis as f32 / self.axes().len() as f32
    }

    /// Where the rings are and what they say: the ticks of a scale that all axes share.
    fn rings(&self, radius: f32, numbers: &Numbers, sheet: &Sheet<'_>) -> Vec<(f64, String)> {
        let scales = self.scales();
        let first = scales[0];
        if scales.iter().any(|s| *s != first) {
            let rings = (1..=RINGS).map(|i| (i as f64 / RINGS as f64, String::new()));
            return rings.collect();
        }
        let values = ticks(first, Axis::Linear, radius, 2.0 * sheet.gaps.text);
        let along = |v: f64| (v - first[0]) / (first[1] - first[0]);
        let inner = values.into_iter().map(|v| (along(v), numbers.tick(v)));
        let mut rings: Vec<(f64, String)> = inner.filter(|r| r.0 > 0.0).collect();
        if rings.last().is_none_or(|r| r.0 < 1.0) {
            rings.push((1.0, String::new()));
        }
        rings
    }

    fn web(&self, center: [f32; 2], radius: f32, numbers: &Numbers, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let count = self.axes().len();
        let rings = self.rings(radius, numbers, sheet);
        for (along, _) in &rings {
            let ring =
                (0..=count).map(|i| polar(center, radius * *along as f32, self.turn(i % count)));
            let ring = ring.collect();
            sheet.line(ring, gaps.line, Paint::Grid);
        }
        for axis in 0..count {
            let end = polar(center, radius, self.turn(axis));
            sheet.line(vec![center, end], gaps.line, Paint::Grid);
        }
    }

    /// The numbers of the rings, above the series so that no line crosses them.
    fn scale(&self, center: [f32; 2], radius: f32, numbers: &Numbers, sheet: &mut Sheet<'_>) {
        for (along, words) in self.rings(radius, numbers, sheet) {
            let [x, y] = polar(center, radius * along as f32, 0.0);
            let aside = sheet.gaps.related + sheet.width(&words, Voice::Quiet) / 2.0;
            sheet.say_over(&words, Voice::Quiet, [x - aside, y]);
        }
    }
}

impl Kind for Radar {
    fn count(&self) -> usize {
        self.series().len() * self.axes().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let axes = self.axes().len();
        SpecialItem::Value {
            series: self.series()[at / axes].id.clone(),
            at: at % axes,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let axes = self.axes().len();
        let names = sheet.widest(self.axes().iter().map(|a| a.title.as_str()), Voice::Strong);
        let side = names.min(wide * NAMES) + gaps.related;
        let edge = gaps.text + gaps.related;
        let radius = (wide / 2.0 - side).min(high / 2.0 - edge);
        if radius < gaps.text {
            return;
        }
        let center = [wide / 2.0, high / 2.0];
        for (i, axis) in self.axes().iter().enumerate() {
            let turn = self.turn(i);
            let at = polar(center, radius + gaps.related, turn);
            let name = sheet.fitted(&axis.title, Voice::Strong, side);
            sheet.say(&name, Voice::Strong, at, outward(turn));
        }
        self.web(center, radius, &look.words.texts.numbers, sheet);
        let shown: Vec<usize> = (0..self.series().len())
            .filter(|&s| look.shows(s))
            .collect();
        let place = |s: usize, a: usize| {
            let along = self.along(s, a)? as f32;
            Some(polar(center, radius * along, self.turn(a)))
        };
        for &s in &shown {
            let corners: Vec<[f32; 2]> = (0..axes).filter_map(|a| place(s, a)).collect();
            if corners.len() == axes && ![POINTS, LINES].contains(&look.shape) {
                sheet.fan(center, &corners, Paint::Faint(s));
            }
        }
        for &s in &shown {
            let (pattern, shape) = looks(s);
            // Between neighbours that both have a value: a gap stays a gap.
            for a in 0..axes {
                if let (Some(from), Some(to)) = (place(s, a), place(s, (a + 1) % axes)) {
                    let width = sheet.gaps.series;
                    sheet.dashed(vec![from, to], width, pattern, Paint::Series(s));
                }
            }
            for a in 0..axes {
                if let Some(at) = place(s, a) {
                    if look.shape != LINES {
                        sheet.sign(at, gaps.sign, shape, Paint::Series(s));
                    }
                    sheet.spot(s * axes + a, Area::Dot(at), at);
                    if let Some(value) = self.series()[s].values[a] {
                        sheet.rail(Rail {
                            item: s * axes + a,
                            part: MovedPart::Value,
                            value,
                            way: Way::Line {
                                places: [center, polar(center, radius, self.turn(a))],
                                ends: self.scales()[a],
                                open: false,
                            },
                            mark: [at; 2],
                        });
                    }
                }
            }
        }
        self.scale(center, radius, &look.words.texts.numbers, sheet);
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![t.series.clone(), t.axis.clone(), t.value.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let axes = self.axes().len();
        let series = &self.series()[at / axes];
        vec![
            series.title.clone(),
            self.axes()[at % axes].title.clone(),
            words.reading(series.values[at % axes]),
        ]
    }

    fn named(&self) -> usize {
        2
    }

    fn shapes<'a>(&self, texts: &'a SpecialMessages) -> Vec<&'a str> {
        vec![&texts.areas, &texts.lines_and_points, &texts.lines]
    }

    fn step(&self, at: usize, step: Step) -> usize {
        let axes = self.axes().len();
        let (row, axis) = (at / axes, at % axes);
        match step {
            // Around the middle there is no end.
            Step::Left => row * axes + (axis + axes - 1) % axes,
            Step::Right => row * axes + (axis + 1) % axes,
            _ => grid(at, [axes, self.series().len()], step),
        }
    }

    fn series_of(&self, at: usize) -> Option<usize> {
        Some(at / self.axes().len())
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let sign = |i| match look.shape {
            LINES => Sign::Course(i),
            _ => Sign::Line(i),
        };
        let all = self.series().iter().enumerate();
        all.map(|(i, s)| Entry::of(i, s.id.clone(), sign(i), s.title.clone()))
            .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.radar_summary,
            &[
                ("series", &words.texts.numbers.count(self.series().len())),
                ("axes", &words.texts.numbers.count(self.axes().len())),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for (s, series) in self.series().iter().enumerate() {
            for (a, &value) in series.values.iter().enumerate() {
                left.count(value);
                left.beyond += usize::from(self.beyond(s, a));
            }
        }
        left
    }
}
