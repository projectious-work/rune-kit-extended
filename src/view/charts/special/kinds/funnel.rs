//! The bars of a funnel, one below the other.

use crate::model::chart::{Funnel, Reading};
use crate::view::charts::special::kind::{Kind, Look};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// The most room that names take beside the bars.
const NAMES: f32 = 0.3;
/// How much of a row the bar takes.
const BAR: f32 = 0.72;

impl Kind for Funnel {
    fn count(&self) -> usize {
        self.stages().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.stages()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let stages = self.stages();
        let row = high / stages.len().max(1) as f32;
        let shares: Vec<String> = self
            .figures()
            .iter()
            .map(|f| {
                f.of_first
                    .map_or_else(String::new, |s| look.words.percent(s))
            })
            .collect();
        let names = sheet.widest(stages.iter().map(|s| s.title.as_str()), Voice::Strong);
        let left = names.min(wide * NAMES) + gaps.group;
        let right = sheet.widest(shares.iter().map(String::as_str), Voice::Plain) + gaps.group;
        let room = (wide - left - right).max(1.0);
        let middle = left + room / 2.0;
        let bar = row * BAR;
        let edges = |at: usize| {
            let half = room * self.figures()[at].width as f32 / 2.0;
            [middle - half, middle + half]
        };
        // The largest stage is as wide as there is room.
        let values = self.figures().iter().filter_map(|f| f.reading.value());
        let largest = values.fold(0.0, f64::max);
        for (i, stage) in stages.iter().enumerate() {
            let top = i as f32 * row + (row - bar) / 2.0;
            let [from, to] = edges(i);
            if i + 1 < stages.len() && to > from {
                let [a, b] = edges(i + 1);
                let (y, end) = (top + bar, top + row);
                if b > a {
                    let upper = [[from, y], [to, y]];
                    sheet.band(&upper, &[[a, end], [b, end]], Paint::Faint(0));
                }
            }
            // A stage of nothing keeps a line, so that it is seen.
            let shown = self.figures()[i].reading.value().is_some_and(|v| v >= 0.0);
            if shown {
                let width = (to - from).max(gaps.strong);
                sheet.rect([middle - width / 2.0, top, width, bar], Paint::Soft(0));
                for x in [middle - width / 2.0, middle + width / 2.0] {
                    sheet.line(
                        vec![[x, top], [x, top + bar]],
                        gaps.strong,
                        Paint::Series(0),
                    );
                }
            }
            let y = top + bar / 2.0;
            let value = self.figures()[i].reading.value();
            if let Some(value) = value.filter(|v| *v >= 0.0 && largest > 0.0) {
                sheet.rail(Rail {
                    item: i,
                    part: MovedPart::Value,
                    value,
                    way: Way::Line {
                        places: [[middle, y], [middle + room / 2.0, y]],
                        ends: [0.0, largest],
                        open: true,
                    },
                    mark: [[to, top], [to, top + bar]],
                });
            }
            let name = sheet.fitted(&stage.title, Voice::Strong, left - gaps.group);
            sheet.say(&name, Voice::Strong, [0.0, y], [0.0, 0.5]);
            let value = look.words.reading(stage.value);
            let inside = sheet.width(&value, Voice::Plain) + 2.0 * gaps.control <= to - from;
            let (place, align) = match inside {
                true => ([middle, y], [0.5, 0.5]),
                false => ([to.max(middle) + gaps.related, y], [0.0, 0.5]),
            };
            sheet.say(&value, Voice::Plain, place, align);
            sheet.say(&shares[i], Voice::Plain, [wide, y], [1.0, 0.5]);
            let mark = shown.then_some([from, top, to - from, bar]);
            let mark = mark.filter(|m| m[2] > gaps.strong);
            let area = Area::Row([0.0, i as f32 * row, wide, row], mark);
            sheet.spot(i, area, [to, y]);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        [&t.stage, &t.value, &t.of_first, &t.of_previous]
            .map(String::clone)
            .to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let (stage, figures) = (&self.stages()[at], self.figures()[at]);
        vec![
            stage.title.clone(),
            words.reading(stage.value),
            words.percent_or_none(figures.of_first),
            words.percent_or_none(figures.of_previous),
        ]
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let value = |stage: Option<&crate::model::chart::Stage>| {
            stage.map_or_else(String::new, |s| words.reading(s.value))
        };
        fill(
            &words.texts.funnel_summary,
            &[
                ("count", &words.texts.numbers.count(self.stages().len())),
                ("first", &value(self.stages().first())),
                ("last", &value(self.stages().last())),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for (stage, figures) in self.stages().iter().zip(self.figures()) {
            left.count(stage.value);
            let negative = matches!(figures.reading, Reading::Value(v) if v < 0.0);
            left.negative += usize::from(negative);
        }
        left
    }
}
