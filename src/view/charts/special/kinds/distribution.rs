//! Values by group: violins, ridges or single dots, each group in a row above a common axis.

use crate::model::chart::{Curve, Distribution, DistributionGroup};
use crate::model::plot::{Axis, MarkerShape};
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign};
use crate::view::charts::special::sheet::{Area, Axes, Paint, Sheet, Voice, beside};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::{SpecialMessages, fill};

/// The most room that names take beside the rows.
const NAMES: f32 = 0.3;
/// How much of its row a violin or a swarm takes to each side.
const HALF: f32 = 0.44;
/// How many rows a ridge is high.
const RIDGE: f32 = 1.7;
/// The room above the highest ridge, in rows, so that its line is not cut.
const ROOM: f32 = 0.06;
/// How high the box in a violin is, in signs.
const BOX: f32 = 0.9;

const VIOLINS: usize = 0;
const RIDGES: usize = 1;

/// The curve as places: along the axis, and how high it is from 0 to 1.
fn outline(curve: &Curve, peak: f64, axes: &Axes) -> Vec<(f32, f32)> {
    let share = |d: f64| if peak > 0.0 { (d / peak) as f32 } else { 0.0 };
    let all = curve.density.iter().enumerate();
    all.map(|(i, &d)| (axes.x(curve.place(i)), share(d)))
        .collect()
}

/// The box with the median that lies in a violin.
fn quartiles(group: &DistributionGroup, middle: f32, axes: &Axes, sheet: &mut Sheet<'_>) {
    let Some(spread) = group.figures.spread else {
        return;
    };
    let gaps = sheet.gaps;
    let high = gaps.sign * BOX;
    let [low, q1, q3, top] = [spread.low, spread.q1, spread.q3, spread.high].map(|v| axes.x(v));
    sheet.line(
        vec![[low, middle], [top, middle]],
        gaps.line,
        Paint::Series(0),
    );
    let wide = (q3 - q1).max(gaps.strong);
    sheet.rect([q1, middle - high / 2.0, wide, high], Paint::Series(0));
    let median = axes.x(spread.median);
    sheet.sign(
        [median, middle],
        gaps.sign * 1.5,
        MarkerShape::Circle,
        Paint::Series(0),
    );
    sheet.sign(
        [median, middle],
        gaps.sign,
        MarkerShape::Circle,
        Paint::Ground,
    );
}

/// Dots of the values side by side, each at its value and as near to the middle as there is room.
/// Where a place has more values than room, the dots lie closer.
fn swarm(group: &DistributionGroup, middle: f32, half: f32, axes: &Axes, sheet: &mut Sheet<'_>) {
    let size = sheet.gaps.sign * 0.8;
    let mut start = 0;
    while start < group.values.len() {
        let first = axes.x(group.values[start]);
        let place = |v: f64| axes.x(v) < first + size;
        let count = group.values[start..]
            .iter()
            .take_while(|&&v| place(v))
            .count();
        let count = count.max(1);
        let gap = size.min(2.0 * half / count as f32);
        // One dot for each half point is as dense as a screen shows.
        let every = (0.5 / gap).ceil().max(1.0) as usize;
        for (i, &value) in group.values[start..start + count]
            .iter()
            .enumerate()
            .step_by(every)
        {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let y = middle + side * i.div_ceil(2) as f32 * gap;
            sheet.sign(
                [axes.x(value), y],
                size,
                MarkerShape::Circle,
                Paint::Thin(0),
            );
        }
        start += count;
    }
    if let Some(spread) = group.figures.spread {
        let (at, gaps) = (axes.x(spread.median), sheet.gaps);
        let mark = vec![[at, middle - half], [at, middle + half]];
        sheet.line(mark, gaps.strong, Paint::Text);
    }
}

impl Kind for Distribution {
    fn count(&self) -> usize {
        self.groups().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.groups()[at].figures.id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let groups = self.groups();
        let gaps = sheet.gaps;
        let wide = sheet.size[0];
        let names = groups.iter().map(|g| g.figures.title.as_str());
        let left = sheet.widest(names, Voice::Strong).min(wide * NAMES) + gaps.group;
        let write = |v: f64| look.words.tick(v);
        let axes = sheet.axes(
            (Some(beside(self.scale())), Axis::Linear, &|v, _, _| {
                write(v)
            }),
            (None, &write),
            left,
        );
        let [x, top, plot, high] = axes.rect;
        // The highest ridge has its room above the first row.
        let above = if look.shape == RIDGES {
            RIDGE - 1.0 + ROOM
        } else {
            0.0
        };
        let row = high / (groups.len().max(1) as f32 + above);
        let peak = self.peak();
        for (i, group) in groups.iter().enumerate() {
            let start = top + (i as f32 + above) * row;
            let middle = start + row / 2.0;
            let base = start + row;
            let curve = group.curve.as_ref().map(|c| outline(c, peak, &axes));
            match look.shape {
                VIOLINS => {
                    if let Some(curve) = &curve {
                        let side = |s: f32| -> Vec<[f32; 2]> {
                            let at = |&(x, h): &(f32, f32)| [x, middle + s * h * row * HALF];
                            curve.iter().map(at).collect()
                        };
                        let (upper, lower) = (side(-1.0), side(1.0));
                        sheet.band(&upper, &lower, Paint::Soft(0));
                        sheet.line(upper, gaps.outline, Paint::Series(0));
                        sheet.line(lower, gaps.outline, Paint::Series(0));
                    }
                    quartiles(group, middle, &axes, sheet);
                }
                RIDGES => {
                    sheet.line(vec![[x, base], [x + plot, base]], gaps.line, Paint::Grid);
                    if let Some(curve) = &curve {
                        let high = |&(x, h): &(f32, f32)| [x, base - h * row * RIDGE];
                        let upper: Vec<[f32; 2]> = curve.iter().map(high).collect();
                        let lower: Vec<[f32; 2]> = curve.iter().map(|p| [p.0, base]).collect();
                        // The ground first: a ridge hides what is behind it.
                        sheet.band(&upper, &lower, Paint::Ground);
                        sheet.band(&upper, &lower, Paint::Soft(0));
                        sheet.line(upper, gaps.series, Paint::Series(0));
                    }
                    if let Some(spread) = group.figures.spread {
                        let at = axes.x(spread.median);
                        let mark = vec![[at, base - gaps.sign], [at, base]];
                        sheet.line(mark, gaps.strong, Paint::Text);
                    }
                }
                _ => swarm(group, middle, row * HALF, &axes, sheet),
            }
            let name = sheet.fitted(&group.figures.title, Voice::Strong, left - gaps.group);
            let y = if look.shape == RIDGES {
                base - gaps.text / 2.0
            } else {
                middle
            };
            sheet.say(&name, Voice::Strong, [0.0, y], [0.0, 0.5]);
            let at = group.figures.spread.map_or(x, |s| axes.x(s.median));
            sheet.spot(
                i,
                Area::Row([0.0, start, x + plot, row], None),
                [at, middle],
            );
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        [
            &t.group,
            &t.count,
            &t.smallest,
            &t.lower,
            &t.median,
            &t.upper,
            &t.largest,
            &t.bandwidth,
        ]
        .map(String::clone)
        .to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let group = &self.groups()[at];
        let none = || words.texts.missing.clone();
        let given = |v: Option<&f64>| v.map_or_else(none, |&v| words.value(v));
        let computed = |v: Option<f64>| v.map_or_else(none, |v| words.computed(v));
        let spread = group.figures.spread;
        vec![
            group.figures.title.clone(),
            words.texts.numbers.count(group.figures.count),
            given(group.values.first()),
            computed(spread.map(|s| s.q1)),
            computed(spread.map(|s| s.median)),
            computed(spread.map(|s| s.q3)),
            given(group.values.last()),
            group.bandwidth.map_or_else(none, |v| words.rough(v)),
        ]
    }

    fn shapes<'a>(&self, texts: &'a SpecialMessages) -> Vec<&'a str> {
        vec![&texts.violins, &texts.ridges, &texts.swarm]
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let t = look.words.texts;
        match look.shape {
            VIOLINS => vec![
                Entry::plain(Sign::Area(Paint::Series(0)), t.middle_half.clone()),
                Entry::plain(Sign::Ring, t.median.clone()),
            ],
            _ => vec![Entry::plain(Sign::Tick, t.median.clone())],
        }
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let count: usize = self.groups().iter().map(|g| g.figures.count).sum();
        fill(
            &words.texts.distribution_summary,
            &[
                ("groups", &words.texts.numbers.count(self.groups().len())),
                ("count", &words.texts.numbers.count(count)),
            ],
        )
    }

    fn left(&self) -> Left {
        let of = |f: fn(&DistributionGroup) -> usize| self.groups().iter().map(f).sum();
        Left {
            missing: of(|g| g.figures.missing),
            not_finite: of(|g| g.figures.not_finite),
            ..Left::default()
        }
    }
}
