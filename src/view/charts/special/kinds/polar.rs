//! Values by angle.

use crate::model::chart::{Polar, PolarMark, PolarZero};
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Entry, Kind, Look, Runs, Sign, Step, looks};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{
    Area, Paint, Sheet, Voice, arc, outward, polar, share, ticks,
};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// How much of the angle between two points their sectors take.
const FILLED: f32 = 0.9;
/// The radius from which angles are named every 30 degrees and not every 90.
const ROOMY: f32 = 7.0;

impl Polar {
    fn runs(&self) -> Runs {
        Runs::new(self.series().iter().map(|s| s.points.len()))
    }

    /// The smallest distance of two angles of the sectors, in turns.
    fn apart(&self) -> f32 {
        let sectors = self
            .series()
            .iter()
            .filter(|s| s.mark == PolarMark::Sectors);
        let mut turns: Vec<f64> = sectors
            .flat_map(|s| s.points.iter().map(|p| self.turn(p.0)))
            .collect();
        turns.sort_by(f64::total_cmp);
        // Around the circle: from the last one on to the first.
        let around = turns.first().zip(turns.last()).map(|(a, b)| 1.0 + a - b);
        let ways = turns.windows(2).map(|p| p[1] - p[0]).chain(around);
        // Two series at the same angle are not two angles.
        let least = ways.filter(|&w| w > 1e-6).fold(0.25, f64::min);
        least as f32
    }

    fn web(&self, center: [f32; 2], radius: f32, words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let ends = self.ends();
        let rings = ticks(ends, Axis::Linear, radius, 2.0 * gaps.text);
        for along in rings.iter().map(|&v| share(v, ends)).chain([1.0]) {
            sheet.line(
                arc(center, radius * along, [0.0, 1.0]),
                gaps.line,
                Paint::Grid,
            );
        }
        let step = if radius >= ROOMY * gaps.text {
            30.0
        } else {
            90.0
        };
        let mut angle = 0.0;
        while angle < 360.0 {
            let turn = self.turn(angle) as f32;
            let end = polar(center, radius, turn);
            sheet.line(vec![center, end], gaps.line, Paint::Grid);
            let said = fill(
                &words.texts.degrees,
                &[("value", &words.texts.numbers.number(angle))],
            );
            let place = polar(center, radius + gaps.control, turn);
            sheet.say(&said, Voice::Quiet, place, outward(turn));
            angle += step;
        }
        // The values stand between two spokes, where no angle is written.
        let turn = self.turn(if self.zero_at() == PolarZero::Compass {
            15.0
        } else {
            75.0
        });
        for value in rings {
            let along = share(value, ends);
            if along > 0.1 && along < 0.98 {
                let place = polar(center, radius * along, turn as f32);
                sheet.say_over(&words.tick(value), Voice::Quiet, place);
            }
        }
    }
}

impl Kind for Polar {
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
        let widest = fill(&look.words.texts.degrees, &[("value", "000")]);
        let side = sheet.width(&widest, Voice::Quiet) + gaps.control;
        let radius = (wide / 2.0 - side).min(high / 2.0 - gaps.text - gaps.control);
        if radius < gaps.text {
            return;
        }
        let center = [wide / 2.0, high / 2.0];
        self.web(center, radius, &look.words, sheet);
        let runs = self.runs();
        let is_sector = |s: &usize| self.series()[*s].mark == PolarMark::Sectors && look.shows(*s);
        let sectors: Vec<usize> = (0..self.series().len()).filter(is_sector).collect();
        let slot = self.apart() * FILLED / sectors.len().max(1) as f32;
        for (s, series) in self
            .series()
            .iter()
            .enumerate()
            .filter(|(s, _)| look.shows(*s))
        {
            let (pattern, shape) = looks(s);
            let place = |&(angle, value): &(f64, Option<f64>)| {
                let along = self.along(value.filter(|v| v.is_finite())?) as f32;
                Some((self.turn(angle) as f32, radius * along))
            };
            let first = runs.start(s);
            let rail = |point: usize, turn: f32, far: f32, mark: [f32; 2]| {
                let value = series.points[point].1.filter(|v| v.is_finite())?;
                Some(Rail {
                    item: first + point,
                    part: MovedPart::Value,
                    value,
                    way: Way::Line {
                        places: [center, polar(center, radius, turn)],
                        ends: self.ends(),
                        open: false,
                    },
                    mark: mark.map(|turn| polar(center, far, turn)),
                })
            };
            if series.mark == PolarMark::Sectors {
                let number = sectors.iter().position(|&o| o == s).unwrap_or(0) as f32;
                let shift = (number - (sectors.len() as f32 - 1.0) / 2.0) * slot;
                for (i, point) in series.points.iter().enumerate() {
                    let Some((turn, far)) = place(point) else {
                        continue;
                    };
                    let turns = [turn + shift - slot / 2.0, turn + shift + slot / 2.0];
                    let rim = arc(center, far, turns);
                    let mut around = vec![center];
                    around.extend(&rim);
                    around.push(center);
                    let hub = vec![center; rim.len()];
                    sheet.band(&rim, &hub, Paint::Soft(s));
                    sheet.dashed(around.clone(), gaps.outline, pattern, Paint::Series(s));
                    let anchor = polar(center, far, turn + shift);
                    sheet.spot(first + i, Area::Inside(around), anchor);
                    let rail = rail(i, turn + shift, far, turns);
                    rail.into_iter().for_each(|rail| sheet.rail(rail));
                }
                continue;
            }
            let mut line = Vec::new();
            // A point between two gaps has no line: it is a sign.
            let draw = |line: &mut Vec<[f32; 2]>, sheet: &mut Sheet<'_>| {
                let line = std::mem::take(line);
                match line[..] {
                    [at] => sheet.sign(at, gaps.sign, shape, Paint::Series(s)),
                    _ => sheet.dashed(line, gaps.series, pattern, Paint::Series(s)),
                }
            };
            for (i, point) in series.points.iter().enumerate() {
                let Some((turn, far)) = place(point) else {
                    if series.mark == PolarMark::Line {
                        draw(&mut line, sheet);
                    }
                    continue;
                };
                let at = polar(center, far, turn);
                line.push(at);
                sheet.spot(first + i, Area::Dot(at), at);
                let rail = rail(i, turn, far, [turn; 2]);
                rail.into_iter().for_each(|rail| sheet.rail(rail));
                if series.mark == PolarMark::Points {
                    sheet.sign(at, gaps.sign, shape, Paint::Series(s));
                }
            }
            if series.mark == PolarMark::Line {
                draw(&mut line, sheet);
            }
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        vec![t.series.clone(), t.angle.clone(), t.value.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let [series, point] = self.runs().find(at);
        let series = &self.series()[series];
        let (angle, value) = series.points[point];
        let angle = fill(
            &words.texts.degrees,
            &[("value", &words.texts.numbers.computed(angle))],
        );
        vec![series.title.clone(), angle, words.reading(value)]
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
        all.map(|(i, s)| {
            let sign = match s.mark {
                PolarMark::Line => Sign::Course(i),
                PolarMark::Points => Sign::Marker(i),
                PolarMark::Sectors => Sign::Area(Paint::Soft(i)),
            };
            Entry::of(i, s.id.clone(), sign, s.title.clone())
        })
        .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let [from, to] = self.ends().map(|v| words.value(v));
        fill(
            &words.texts.polar_summary,
            &[
                ("series", &words.texts.numbers.count(self.series().len())),
                ("count", &words.texts.numbers.count(self.count())),
                ("from", &from),
                ("to", &to),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for &(_, value) in self.series().iter().flat_map(|s| &s.points) {
            left.count(value);
            let beyond = value.is_some_and(|v| v.is_finite() && self.beyond(v));
            left.beyond += usize::from(beyond);
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use crate::model::chart::{Polar, PolarMark, PolarSeries};

    #[test]
    fn sectors_do_not_cover_each_other_across_the_top() -> Result<(), crate::model::base::ModelError>
    {
        let apart = |angles: &[f64]| {
            let points = angles.iter().map(|&a| (a, Some(1.0))).collect();
            let series = PolarSeries::new("a", "A", PolarMark::Sectors, points);
            Polar::new(vec![series]).map(|p| p.apart() * 360.0)
        };
        assert!((apart(&[0.0, 120.0, 240.0, 350.0])? - 10.0).abs() < 1e-3);
        assert!((apart(&[0.0, 30.0, 330.0])? - 30.0).abs() < 1e-3);
        assert!((apart(&[77.0])? - 90.0).abs() < 1e-3);
        Ok(())
    }
}
