//! Events: a mark for each, in rows above a common axis.

use crate::model::chart::{AxisKind, Events};
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Kind, Look, Runs, Step};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, beside};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;
use crate::view::render::Numbers;

/// The most room that names take beside the rows.
const NAMES: f32 = 0.3;
/// How high a mark is at most, in lines of text.
const HIGH: f32 = 2.0;
/// How much of its row a mark takes.
const TALL: f32 = 0.6;
/// Two marks closer than this are one on every screen.
const APART: f32 = 0.5;

impl Events {
    fn runs(&self) -> Runs {
        Runs::new(self.rows().iter().map(|r| r.at.len()))
    }

    fn place(&self, value: f64, numbers: &Numbers) -> String {
        match self.kind() {
            AxisKind::Time => numbers.instant(value).unwrap_or_default(),
            _ => numbers.places().computed(value),
        }
    }
}

impl Kind for Events {
    fn count(&self) -> usize {
        self.runs().count()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let [row, at] = self.runs().find(at);
        SpecialItem::Value {
            series: self.rows()[row].id.clone(),
            at,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let names = self.rows().iter().map(|r| r.title.as_str());
        let left = sheet.widest(names, Voice::Strong).min(wide * NAMES) + gaps.group;
        let foot = gaps.text + gaps.related;
        let count = self.rows().len().max(1) as f32;
        let row_high = ((high - foot) / count).max(0.0);
        let time = matches!(self.kind(), AxisKind::Time);
        let numbers = look.words.texts.numbers.places();
        let write = |v: f64, step: f64, before: Option<f64>| match time {
            true => numbers.axis(v, step, Axis::Time, before),
            false => look.words.with(numbers.tick(v), look.words.unit),
        };
        let kind = if time { Axis::Time } else { Axis::Linear };
        let axes = sheet.axes(
            (Some(beside(self.scale())), kind, &write),
            (None, &|v| look.words.tick(v)),
            left,
        );
        let [x, _, plot, _] = axes.rect;
        let runs = self.runs();
        for (i, row) in self.rows().iter().enumerate() {
            let middle = (i as f32 + 0.5) * row_high;
            let base = vec![[x, middle], [x + plot, middle]];
            sheet.line(base, gaps.line, Paint::Grid);
            let half = (row_high * TALL).min(HIGH * gaps.text) / 2.0;
            let mut last = f32::NEG_INFINITY;
            for (n, &value) in row.at.iter().enumerate() {
                let at = axes.x(value);
                let mark = vec![[at, middle - half], [at, middle + half]];
                sheet.rail(Rail {
                    item: runs.start(i) + n,
                    part: MovedPart::Value,
                    value,
                    way: match time {
                        true => Way::Time(axes),
                        false => Way::Line {
                            places: [[x, middle], [x + plot, middle]],
                            ends: axes.ends()[0],
                            open: false,
                        },
                    },
                    mark: [mark[0], mark[1]],
                });
                if at - last >= APART {
                    last = at;
                    sheet.line(mark.clone(), gaps.strong, Paint::Series(0));
                }
                sheet.spot(runs.start(i) + n, Area::Along(mark), [at, middle]);
            }
            let name = sheet.fitted(&row.title, Voice::Strong, left - gaps.group);
            sheet.say(&name, Voice::Strong, [0.0, middle], [0.0, 0.5]);
        }
    }

    fn moved(&self, _: MovedPart, value: f64, words: &Words<'_>) -> String {
        words.pair(&words.texts.place, &self.place(value, &words.texts.numbers))
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        vec![words.texts.row.clone(), words.texts.place.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let [row, n] = self.runs().find(at);
        let row = &self.rows()[row];
        let place = self.place(row.at[n], &words.texts.numbers);
        let place = match self.kind() {
            AxisKind::Time => place,
            _ => words.with(place, words.unit),
        };
        vec![row.title.clone(), place]
    }

    fn step(&self, at: usize, step: Step) -> usize {
        self.runs().step(at, step)
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let numbers = &words.texts.numbers;
        let [from, to] = self.scale().map(|v| self.place(v, numbers));
        fill(
            &words.texts.events_summary,
            &[
                ("count", &numbers.count(self.count())),
                ("rows", &numbers.count(self.rows().len())),
                ("from", &from),
                ("to", &to),
            ],
        )
    }

    fn left(&self) -> Left {
        Left {
            not_finite: self.not_finite(),
            ..Left::default()
        }
    }
}
