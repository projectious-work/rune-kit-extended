//! Columns as wide as their share, divided by the shares of their parts.

use crate::model::chart::Marimekko;
use crate::model::plot::Axis;
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, Step, along, grid};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

impl Marimekko {
    fn labels(
        &self,
        at: usize,
        cell: usize,
        rect: [f32; 4],
        words: &Words<'_>,
        sheet: &mut Sheet<'_>,
    ) {
        let gaps = sheet.gaps;
        let [x, y, w, h] = rect;
        let room = w - 2.0 * gaps.control;
        if h < gaps.text + gaps.control {
            return;
        }
        let share = words.percent(self.cells()[at].of_column);
        let title = &self.series()[cell].title;
        let (left, top) = (x + gaps.control, y + gaps.hairline);
        let two = h >= 2.0 * gaps.text + gaps.control;
        // The whole name or none: a part of it would be taken for another.
        if sheet.width(title, Voice::Strong) <= room {
            sheet.say(title, Voice::Strong, [left, top], [0.0, 0.0]);
            if two && sheet.width(&share, Voice::Plain) <= room {
                let below = top + gaps.text;
                sheet.say(&share, Voice::Plain, [left, below], [0.0, 0.0]);
            }
        } else if sheet.width(&share, Voice::Plain) <= room {
            sheet.say(&share, Voice::Plain, [left, top], [0.0, 0.0]);
        }
    }
}

impl Kind for Marimekko {
    fn count(&self) -> usize {
        self.cells().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let series = self.series().len();
        SpecialItem::Value {
            series: self.series()[at % series].id.clone(),
            at: at / series,
        }
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let percent = |v: f64| look.words.percent(v);
        let whole = Some([0.0, 1.0]);
        // Names below and the shares of the columns above.
        let below = gaps.text + gaps.control;
        let full = sheet.size[1];
        sheet.above = gaps.text + gaps.hairline;
        sheet.size[1] = full - below;
        let axes = sheet.axes(
            (None, Axis::Linear, &|v, _, _| percent(v)),
            (whole, &percent),
            0.0,
        );
        sheet.size[1] = full;
        let [left, top, wide, high] = axes.rect;
        let y = |share: f64| top + high * (1.0 - share as f32);
        let series = self.series().len();
        let mut x = left;
        for (c, name) in self.columns().iter().enumerate() {
            let share = if self.total() > 0.0 {
                self.totals()[c] / self.total()
            } else {
                0.0
            };
            let w = wide * share as f32;
            let mut base = 0.0;
            for s in 0..series {
                let at = c * series + s;
                let part = self.cells()[at].of_column;
                if part <= 0.0 {
                    continue;
                }
                let rect = [x, y(base + part), w, high * part as f32];
                let gap = gaps.strong.min(w / 4.0).min(rect[3] / 4.0);
                // A gap between neighbours in place of a line around each.
                let inner = [x + gap / 2.0, rect[1] + gap / 2.0, w - gap, rect[3] - gap];
                sheet.rect(inner, Paint::Ground);
                sheet.rect(inner, Paint::Soft(s));
                let edge = [inner[0], inner[1], gaps.strong.min(inner[2]), inner[3]];
                sheet.rect(edge, Paint::Series(s));
                self.labels(at, s, inner, &look.words, sheet);
                let middle = [x + w / 2.0, rect[1] + rect[3] / 2.0];
                sheet.spot(at, Area::Rect(rect), middle);
                base += part;
            }
            if w > 0.0 {
                let room = w - gaps.control;
                let name = sheet.fitted(name, Voice::Strong, room);
                let foot = [x + w / 2.0, top + high + gaps.control];
                sheet.say(&name, Voice::Strong, foot, [0.5, 0.0]);
                let said = look.words.percent(share);
                if sheet.width(&said, Voice::Quiet) <= room {
                    sheet.say(
                        &said,
                        Voice::Quiet,
                        [x + w / 2.0, top - gaps.hairline],
                        [0.5, 1.0],
                    );
                }
            }
            x += w;
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        [&t.column, &t.series, &t.value, &t.of_column, &t.of_all]
            .map(String::clone)
            .to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let series = self.series().len();
        let cell = Marimekko::cells(self)[at];
        vec![
            self.columns()[at / series].clone(),
            self.series()[at % series].title.clone(),
            words.reading(self.series()[at % series].values[at / series]),
            words.percent(cell.of_column),
            words.percent(cell.of_all),
        ]
    }

    fn named(&self) -> usize {
        2
    }

    fn step(&self, at: usize, step: Step) -> usize {
        let size = [self.series().len(), self.columns().len()];
        // A column is a row of the items, and its first part stands at the bottom.
        match step {
            Step::Left => grid(at, size, Step::Up),
            Step::Right => grid(at, size, Step::Down),
            Step::Up => grid(at, size, Step::Right),
            Step::Down => grid(at, size, Step::Left),
            _ => along(at, self.count(), step),
        }
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        let all = self.series().iter().enumerate();
        all.map(|(i, s)| Entry::plain(Sign::Area(Paint::Soft(i)), s.title.clone()))
            .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.marimekko_summary,
            &[
                ("columns", &words.texts.numbers.count(self.columns().len())),
                ("series", &words.texts.numbers.count(self.series().len())),
                ("total", &words.computed(self.total())),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for &value in self.series().iter().flat_map(|s| s.values.iter()) {
            left.count(value);
            left.negative += usize::from(value.is_some_and(|v| v.is_finite() && v < 0.0));
        }
        left
    }
}
