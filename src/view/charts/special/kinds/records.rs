//! Records of several variables: a matrix of scatter plots, or a line across parallel axes.

use crate::model::base::Id;
use crate::model::chart::{Quality, Records};
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, looks};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, share};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::{SpecialMessages, fill};

/// The number of bars in the diagonal of a matrix.
const BARS: usize = 10;
/// More lines than these are drawn thin.
const FEW: usize = 40;
/// How wide the bar of a range is, in signs.
const RANGE: f32 = 1.4;

pub(in crate::view::charts::special) const PARALLEL: usize = 1;

/// Where the cells of a matrix are.
struct Cells {
    left: f32,
    step: [f32; 2],
    inner: [f32; 2],
}

impl Cells {
    fn rect(&self, column: usize, row: usize) -> [f32; 4] {
        let x = self.left + column as f32 * self.step[0];
        [x, row as f32 * self.step[1], self.inner[0], self.inner[1]]
    }
}

impl Records {
    fn histogram(&self, variable: usize, rect: [f32; 4], look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let mut counts = [0_usize; BARS];
        for at in (0..self.records().len()).filter(|&r| look.shows(self.records()[r].group)) {
            if let Some(along) = self.along(at, variable) {
                counts[((along * BARS as f64) as usize).min(BARS - 1)] += 1;
            }
        }
        let most = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
        let [x, y, w, h] = rect;
        let wide = w / BARS as f32;
        // Room for the name of the variable above the bars.
        let room = h - sheet.gaps.text - sheet.gaps.control;
        for (i, &count) in counts.iter().enumerate() {
            let high = room * count as f32 / most;
            let bar = [x + i as f32 * wide, y + h - high, wide * 0.86, high];
            sheet.rect(bar, Paint::Shade(Quality::Poor));
        }
    }

    fn scatter(&self, [a, b]: [usize; 2], rect: [f32; 4], look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let [x, y, w, h] = rect;
        // Smaller signs where they are many or the cells are small.
        let size = (w.min(h) / 24.0).clamp(sheet.gaps.sign * 0.4, sheet.gaps.sign * 0.8);
        for (at, record) in self.records().iter().enumerate() {
            let (Some(px), Some(py)) = (self.along(at, a), self.along(at, b)) else {
                continue;
            };
            if !look.shows(record.group) {
                continue;
            }
            let place = [x + w * px as f32, y + h * (1.0 - py as f32)];
            sheet.sign(
                place,
                size,
                looks(record.group).1,
                Paint::Series(record.group),
            );
            sheet.spot(at, Area::Dot(place), place);
        }
    }

    fn matrix(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let count = self.variables().len();
        // A variable can be a year.
        let numbers = look.words.texts.numbers.places();
        let ends: Vec<[String; 2]> = self
            .scales()
            .iter()
            .map(|s| s.map(|v| numbers.tick(v)))
            .collect();
        let all = ends.iter().skip(1).flatten().map(String::as_str);
        let left = sheet.widest(all, Voice::Quiet) + gaps.related;
        let below = gaps.text + gaps.control;
        let [wide, high] = sheet.size;
        let step = [(wide - left) / count as f32, (high - below) / count as f32];
        let inner = step.map(|s| (s - gaps.related).max(1.0));
        let cells = Cells { left, step, inner };
        for row in 0..count {
            for column in 0..=row {
                let [x, y, w, h] = cells.rect(column, row);
                let around = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]];
                sheet.line(around, gaps.line, Paint::Grid);
                if row == column {
                    self.histogram(row, [x, y, w, h], look, sheet);
                    let name = &self.variables()[row].title;
                    let name = sheet.fitted(name, Voice::Strong, w - gaps.control);
                    sheet.say(&name, Voice::Strong, [x + gaps.hairline, y], [0.0, 0.0]);
                } else {
                    let pad = gaps.hairline.min(w / 8.0);
                    let inside = [x + pad, y + pad, w - 2.0 * pad, h - 2.0 * pad];
                    self.scatter([column, row], inside, look, sheet);
                    // The other half of the matrix says how closely both follow each other.
                    let [x, y, w, h] = cells.rect(row, column);
                    if let Some(r) = self.correlation_of(column, row, |r| look.shows(r.group)) {
                        let r = look
                            .words
                            .texts
                            .numbers
                            .computed((r * 100.0).round() / 100.0);
                        let long = fill(&look.words.texts.correlation, &[("value", &r)]);
                        let fits = sheet.width(&long, Voice::Plain) <= w;
                        let said = if fits { long } else { r };
                        sheet.say(&said, Voice::Plain, [x + w / 2.0, y + h / 2.0], [0.5, 0.5]);
                    }
                }
            }
        }
        // The ends of each scale at the outer edges: more would not fit beside small cells.
        for (i, [from, to]) in ends.iter().enumerate() {
            let [x, y, w, h] = cells.rect(i, i);
            if i > 0 {
                let edge = left - gaps.control;
                sheet.say(to, Voice::Quiet, [edge, y], [1.0, 0.0]);
                sheet.say(from, Voice::Quiet, [edge, y + h], [1.0, 1.0]);
            }
            let foot = cells.rect(i, count - 1);
            let y = foot[1] + foot[3] + gaps.hairline;
            sheet.say(from, Voice::Quiet, [x, y], [0.0, 0.0]);
            sheet.say(to, Voice::Quiet, [x + w, y], [1.0, 0.0]);
        }
    }

    fn parallel(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let count = self.variables().len();
        let titles = |i: usize| self.variables()[i].title.as_str();
        // Half of the outer names, or of their values, stands beyond the outer axes.
        let outer = [titles(0), titles(count - 1)];
        let pad = sheet.widest(outer.into_iter(), Voice::Strong) / 2.0;
        let pad = pad.clamp(gaps.group, sheet.size[0] / 6.0);
        let step = (sheet.size[0] - 2.0 * pad) / (count - 1) as f32;
        let x = |i: usize| pad + i as f32 * step;
        let all = || (0..count).map(titles);
        let tight = sheet.widest(all(), Voice::Strong) + gaps.related > step;
        let lines = if tight { 2.0 } else { 1.0 };
        let top = lines * gaps.text + gaps.text + 2.0 * gaps.control;
        let bottom = sheet.size[1] - gaps.text - gaps.control;
        let place = |record: usize, i: usize| {
            let along = self.along(record, i)? as f32;
            Some([x(i), bottom - (bottom - top) * along])
        };
        let shown = |at: &usize| look.shows(self.records()[*at].group);
        let shown: Vec<usize> = (0..self.records().len()).filter(shown).collect();
        let inside = |at: usize| self.inside(at, look.ranges);
        let chosen = shown.iter().filter(|&&at| inside(at)).count();
        // The records outside the ranges first, so that they lie behind the others.
        for (within, &at) in [false, true]
            .iter()
            .flat_map(|w| shown.iter().map(move |at| (*w, at)))
        {
            if inside(at) != within {
                continue;
            }
            let group = self.records()[at].group;
            let (width, paint) = match (within, chosen > FEW) {
                (false, _) => (gaps.line, Paint::Grid),
                (true, true) => (gaps.line, Paint::Thin(group)),
                (true, false) => (gaps.series, Paint::Series(group)),
            };
            let mut line: Vec<[f32; 2]> = Vec::new();
            for i in 0..=count {
                match (i < count).then(|| place(at, i)).flatten() {
                    Some(p) => line.push(p),
                    None => {
                        let piece = std::mem::take(&mut line);
                        // A value between two gaps has no line: it is a sign.
                        if let [alone] = piece[..] {
                            let size = sheet.gaps.sign * 0.8;
                            sheet.sign(alone, size, looks(group).1, paint);
                            if within {
                                sheet.spot(at, Area::Dot(alone), alone);
                            }
                            continue;
                        }
                        if within && let Some(&middle) = piece.get(piece.len() / 2) {
                            sheet.spot(at, Area::Along(piece.clone()), middle);
                        }
                        sheet.dashed(piece, width, looks(group).0, paint);
                    }
                }
            }
        }
        for i in 0..count {
            let at = x(i);
            sheet.line(vec![[at, top], [at, bottom]], gaps.strong, Paint::Axis);
            sheet.picture.sliders.push([at, top, bottom]);
            self.range(i, [at, top, bottom], look, sheet);
            let row = if tight && i % 2 == 1 { 1.0 } else { 0.0 };
            let room = step * lines - gaps.related;
            let name = sheet.fitted(titles(i), Voice::Strong, room);
            sheet.say(&name, Voice::Strong, [at, row * gaps.text], [0.5, 0.0]);
            let unit = &self.variables()[i].unit;
            let [from, to] = self.scales()[i].map(|v| {
                look.words
                    .with(look.words.texts.numbers.places().tick(v), unit)
            });
            let above = top - gaps.control;
            sheet.say(&to, Voice::Quiet, [at, above], [0.5, 1.0]);
            sheet.say(&from, Voice::Quiet, [at, bottom + gaps.control], [0.5, 0.0]);
        }
    }

    /// The bar of a chosen range on its axis.
    fn range(&self, i: usize, [x, top, bottom]: [f32; 3], look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let Some([from, to]) = look.ranges.get(i).copied().flatten() else {
            return;
        };
        let scale = self.scales()[i];
        let y = |v: f64| bottom - (bottom - top) * share(v, scale).clamp(0.0, 1.0);
        let wide = sheet.gaps.sign * RANGE;
        let (high, low) = (y(to), y(from));
        sheet.rect([x - wide / 2.0, high, wide, low - high], Paint::Soft(0));
        for y in [high, low] {
            let end = vec![[x - wide / 2.0, y], [x + wide / 2.0, y]];
            sheet.line(end, sheet.gaps.strong, Paint::Text);
        }
    }
}

impl Kind for Records {
    fn count(&self) -> usize {
        self.records().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.records()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        if look.shape == PARALLEL {
            self.parallel(look, sheet);
        } else {
            self.matrix(look, sheet);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let first = std::iter::once(words.texts.record.clone());
        let group = (!self.groups().is_empty()).then(|| words.texts.group.clone());
        let titles = self.variables().iter().map(|v| v.title.clone());
        first.chain(group).chain(titles).collect()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let record = &self.records()[at];
        let group = self.groups().get(record.group).cloned();
        let values = record.values.iter().zip(self.variables());
        let values = values.map(|(&v, variable)| words.place_in(v, &variable.unit));
        std::iter::once(record.title.clone())
            .chain(group)
            .chain(values)
            .collect()
    }

    fn shapes<'a>(&self, texts: &'a SpecialMessages) -> Vec<&'a str> {
        vec![&texts.matrix, &texts.parallel]
    }

    fn series_of(&self, at: usize) -> Option<usize> {
        Some(self.records()[at].group)
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let all = self.groups().iter().enumerate();
        all.map(|(i, title)| {
            let line = look.shape == PARALLEL;
            let sign = if line {
                Sign::Course(i)
            } else {
                Sign::Marker(i)
            };
            Entry::of(i, Id::new(i.to_string()), sign, title.clone())
        })
        .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        fill(
            &words.texts.records_summary,
            &[
                ("records", &words.texts.numbers.count(self.records().len())),
                (
                    "variables",
                    &words.texts.numbers.count(self.variables().len()),
                ),
            ],
        )
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for record in self.records() {
            for (value, [from, to]) in record.values.iter().zip(self.scales()) {
                left.count(*value);
                let outside = value.is_some_and(|v| v.is_finite() && (v < *from || v > *to));
                left.outside += usize::from(outside);
            }
        }
        left
    }
}
