//! Impedances in the plane of their reflection.

use std::f64::consts::TAU;

use crate::model::chart::{Smith, SmithPoint};
use crate::view::charts::special::kind::{Entry, Kind, Look, Runs, Sign, Step, looks};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, arc, outward};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;
use crate::view::render::Numbers;

/// The circles of the grid, in references.
const CIRCLES: [f64; 5] = [0.2, 0.5, 1.0, 2.0, 5.0];
/// The straight pieces of one line of the grid.
const PIECES: usize = 64;

/// The disc in which all reflections are.
struct Disc {
    center: [f32; 2],
    radius: f32,
}

impl Disc {
    fn at(&self, [re, im]: [f64; 2]) -> [f32; 2] {
        let [x, y] = self.center;
        [x + self.radius * re as f32, y - self.radius * im as f32]
    }
}

impl Smith {
    fn runs(&self) -> Runs {
        Runs::new(self.series().iter().map(|s| s.points.len()))
    }

    fn point(&self, at: usize) -> (usize, SmithPoint) {
        let [series, point] = self.runs().find(at);
        (series, self.series()[series].points[point])
    }

    /// The line on which either the resistance or the reactance keeps its value.
    fn course(&self, disc: &Disc, impedance: impl Fn(f64) -> [f64; 2]) -> Vec<[f32; 2]> {
        let places = (0..PIECES).map(|i| i as f64 / PIECES as f64);
        let far = places.map(|t| t / (1.0 - t)).map(impedance);
        let mut line: Vec<[f32; 2]> = far
            .filter_map(|z| self.reflection(z.map(|v| v * self.reference())))
            .map(|g| disc.at(g))
            .collect();
        // All of them end at the open circuit.
        line.push(disc.at([1.0, 0.0]));
        line
    }

    fn web(&self, disc: &Disc, numbers: &Numbers, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let rim = arc(disc.center, disc.radius, [0.0, 1.0]);
        sheet.line(
            vec![disc.at([-1.0, 0.0]), disc.at([1.0, 0.0])],
            gaps.axis,
            Paint::Axis,
        );
        for value in CIRCLES {
            for sign in [1.0, -1.0] {
                let resistance = self.course(disc, |t| [value, sign * t]);
                sheet.line(resistance, gaps.line, Paint::Grid);
                let reactance = self.course(disc, |t| [t, sign * value]);
                sheet.line(reactance, gaps.line, Paint::Grid);
            }
        }
        sheet.line(rim, gaps.axis, Paint::Axis);
        for value in CIRCLES {
            let place = disc.at([(value - 1.0) / (value + 1.0), 0.0]);
            let said = numbers.number(value);
            // Below the line, so that no curve hides behind it.
            let place = [place[0] + gaps.hairline, place[1]];
            sheet.say(&said, Voice::Quiet, place, [0.0, 0.0]);
            for sign in [1.0, -1.0] {
                // On the rim the resistance is zero.
                let Some([re, im]) = self.reflection([0.0, sign * value * self.reference()]) else {
                    continue;
                };
                let turn = 0.25 - im.atan2(re) / TAU;
                let [x, y] = disc.at([re, im]);
                let (dx, dy) = (re as f32 * gaps.control, im as f32 * gaps.control);
                let said = if sign > 0.0 {
                    format!("j{said}")
                } else {
                    format!("−j{said}")
                };
                sheet.say(&said, Voice::Quiet, [x + dx, y - dy], outward(turn as f32));
            }
        }
    }
}

impl Kind for Smith {
    fn count(&self) -> usize {
        self.runs().count()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let [series, at] = self.runs().find(at);
        SpecialItem::Value {
            series: self.series()[series].id.clone(),
            at,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let side = sheet.width("−j0.5", Voice::Quiet) + gaps.control;
        let radius = (wide / 2.0 - side).min(high / 2.0 - gaps.text - gaps.control);
        if radius < gaps.text {
            return;
        }
        let disc = Disc {
            center: [wide / 2.0, high / 2.0],
            radius,
        };
        self.web(&disc, &look.words.texts.numbers, sheet);
        let runs = self.runs();
        for (s, series) in self
            .series()
            .iter()
            .enumerate()
            .filter(|(s, _)| look.shows(*s))
        {
            let (pattern, shape) = looks(s);
            let places: Vec<Option<[f32; 2]>> = series
                .points
                .iter()
                .map(|p| self.reflection(p.impedance).map(|g| disc.at(g)))
                .collect();
            for run in places.split(Option::is_none) {
                let line = run.iter().flatten().copied().collect();
                sheet.dashed(line, gaps.series, pattern, Paint::Series(s));
            }
            // Signs only where they do not run into each other.
            let mut last: Option<[f32; 2]> = None;
            for (i, at) in places.iter().enumerate() {
                let Some(at) = *at else { continue };
                sheet.spot(runs.start(s) + i, Area::Dot(at), at);
                let far = |l: [f32; 2]| (l[0] - at[0]).hypot(l[1] - at[1]) >= 2.0 * gaps.sign;
                if last.is_none_or(far) {
                    sheet.sign(at, gaps.sign, shape, Paint::Series(s));
                    last = Some(at);
                }
            }
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        [
            &t.series,
            &t.measured_at,
            &t.impedance,
            &t.reflection,
            &t.standing_wave,
        ]
        .map(String::clone)
        .to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let (series, point) = self.point(at);
        let t = words.texts;
        let [r, x] = point.impedance;
        let impedance = if r.is_finite() && x.is_finite() {
            let text = if x < 0.0 { &t.capacitive } else { &t.inductive };
            let (r, x) = (
                words.texts.numbers.number(r),
                words.texts.numbers.number(x.abs()),
            );
            fill(text, &[("resistance", &r), ("reactance", &x)])
        } else {
            t.not_finite.clone()
        };
        let reflection = self.reflection(point.impedance);
        let said = reflection.map_or_else(
            || t.missing.clone(),
            |[re, im]| {
                let size = words
                    .texts
                    .numbers
                    .computed((re.hypot(im) * 1e4).round() / 1e4);
                let angle = words
                    .texts
                    .numbers
                    .computed((im.atan2(re).to_degrees() * 10.0).round() / 10.0);
                fill(&t.reflection_at, &[("size", &size), ("angle", &angle)])
            },
        );
        let wave = match reflection.map(Smith::standing_wave) {
            Some(Some(ratio)) => words
                .texts
                .numbers
                .computed((ratio * 100.0).round() / 100.0),
            Some(None) => t.infinite.clone(),
            None => t.missing.clone(),
        };
        let place = words.reading(point.at);
        let title = self.series()[series].title.clone();
        vec![title, place, impedance, said, wave]
    }

    fn named(&self) -> usize {
        2
    }

    fn step(&self, at: usize, step: Step) -> usize {
        self.runs().step(at, step)
    }

    fn series_of(&self, at: usize) -> Option<usize> {
        Some(self.runs().find(at)[0])
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        let all = self.series().iter().enumerate();
        all.map(|(i, s)| Entry::of(i, s.id.clone(), Sign::Line(i), s.title.clone()))
            .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.smith_summary,
            &[
                ("series", &words.texts.numbers.count(self.series().len())),
                ("count", &words.texts.numbers.count(self.count())),
                ("reference", &words.texts.numbers.number(self.reference())),
            ],
        )
    }

    fn left(&self) -> Left {
        let points = self.series().iter().flat_map(|s| &s.points);
        let outside = points.filter(|p| self.reflection(p.impedance).is_none());
        Left {
            no_place: outside.count(),
            ..Left::default()
        }
    }
}
