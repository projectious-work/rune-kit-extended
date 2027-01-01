//! The dial of a gauge and the bars of a bullet chart.

use crate::model::chart::{Gauge, Goal, Goals};
use crate::model::plot::StrokePattern;
use crate::view::charts::special::kind::{Entry, Kind, Look, QUALITIES, Sign};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, polar};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// How far the dial reaches to each side of the top, in turns.
const REACH: f32 = 1.0 / 3.0;
/// How thick the track of the dial and the ring of its bands are, in shares of the radius.
const TRACK: f32 = 0.16;
const RING: f32 = 0.05;
/// The height of a bar, of its value and of its target, in shares of each other.
const VALUE: f32 = 0.36;
const TARGET: f32 = 0.72;
/// The most lines of text that a bar is high.
const TALL: f32 = 2.0;
/// The most room that names take beside the bars.
const NAMES: f32 = 0.32;

fn headers(words: &Words<'_>) -> Vec<String> {
    let t = words.texts;
    [&t.name, &t.value, &t.target, &t.reached, &t.band, &t.scale]
        .map(String::clone)
        .to_vec()
}

fn cells(goal: &Goal, words: &Words<'_>) -> Vec<String> {
    let none = &words.texts.missing;
    vec![
        goal.title.clone(),
        words.reading(goal.value),
        goal.target.map_or_else(|| none.clone(), |t| words.value(t)),
        words.percent_or_none(goal.reached()),
        goal.band()
            .map_or_else(|| none.clone(), |b| b.title.clone()),
        words.span(goal.scale[0], goal.scale[1]),
    ]
}

fn left<'a>(goals: impl Iterator<Item = &'a Goal>) -> Left {
    let mut left = Left::default();
    for goal in goals {
        left.count(goal.value);
        left.beyond += usize::from(goal.beyond());
    }
    left
}

fn summary(goals: &[&Goal], words: &Words<'_>) -> String {
    let reached = goals.iter().filter(|g| g.met() == Some(true));
    fill(
        &words.texts.goals_summary,
        &[
            ("count", &words.texts.numbers.count(goals.len())),
            ("reached", &words.texts.numbers.count(reached.count())),
        ],
    )
}

/// The bands by quality, each with the names that they have, and the target.
fn legend<'a>(
    goals: impl Iterator<Item = &'a Goal> + Clone,
    paint: impl Fn(crate::model::chart::Quality) -> Paint,
    words: &Words<'_>,
) -> Vec<Entry> {
    let mut out = Vec::new();
    for quality in QUALITIES {
        let mut names: Vec<&str> = Vec::new();
        for band in goals.clone().flat_map(|g| &g.bands) {
            if band.quality == quality && !names.contains(&band.title.as_str()) {
                names.push(&band.title);
            }
        }
        if !names.is_empty() {
            // More names than these say nothing in a legend.
            names.truncate(3);
            out.push(Entry::plain(Sign::Area(paint(quality)), names.join(" / ")));
        }
    }
    if goals.clone().any(|g| g.target.is_some()) {
        out.push(Entry::plain(Sign::Tick, words.texts.target.clone()));
    }
    out
}

fn moved(part: MovedPart, value: f64, words: &Words<'_>) -> String {
    let name = match part {
        MovedPart::Target => &words.texts.target,
        _ => &words.texts.value,
    };
    words.pair(name, &words.value(value))
}

fn value_of(goal: &Goal) -> Option<f64> {
    goal.value.filter(|v| v.is_finite())
}

impl Kind for Gauge {
    fn count(&self) -> usize {
        1
    }

    fn item(&self, _: usize) -> SpecialItem {
        SpecialItem::Entry(self.goal().id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let goal = self.goal();
        let words = &look.words;
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        // The dial is half as high again as its radius; the ends of the scale stand below it.
        let below = gaps.text + gaps.control;
        let edge = gaps.text + gaps.related;
        let radius = ((wide - 2.0 * edge) / 2.0).min((high - edge - below) / 1.5);
        if radius < gaps.text {
            return;
        }
        let spare = (high - edge - below - 1.5 * radius) / 2.0;
        let center = [wide / 2.0, edge + spare + radius];
        let turn = |along: f64| REACH * (2.0 * along as f32 - 1.0);
        let inner = radius * (1.0 - TRACK);
        let ring = radius * RING;
        let track = [inner - ring - gaps.hairline, radius - ring - gaps.hairline];
        sheet.arc(center, track, [-REACH, REACH], Paint::Grid);
        // The value fills the track to here, and the target is a line across it.
        let rail = |part, value: f64, radii: [f32; 2]| Rail {
            item: 0,
            part,
            value,
            way: Way::Arc {
                center,
                turns: [-REACH, REACH],
                ends: goal.scale,
            },
            mark: radii.map(|r| polar(center, r, turn(goal.along(value)))),
        };
        let mut from = 0.0;
        for band in &goal.bands {
            let to = goal.along(band.to);
            let turns = [turn(from), turn(to)];
            sheet.arc(
                center,
                [radius - ring, radius],
                turns,
                Paint::Quality(band.quality),
            );
            // A gap, so that the bands part without their colors.
            let gap = [radius - ring, radius].map(|r| polar(center, r, turns[1]));
            sheet.line(gap.to_vec(), gaps.strong, Paint::Ground);
            from = to;
        }
        if let Some(value) = value_of(goal) {
            sheet.arc(
                center,
                track,
                [-REACH, turn(goal.along(value))],
                Paint::Series(0),
            );
            sheet.rail(rail(MovedPart::Value, value, track));
        }
        if let Some(target) = goal.target {
            let at = turn(goal.along(target));
            let mark = [track[0] - gaps.control, radius + gaps.hairline];
            sheet.rail(rail(MovedPart::Target, target, mark));
            let mark = mark.map(|r| polar(center, r, at)).to_vec();
            sheet.line(mark, gaps.strong, Paint::Text);
        }
        for (end, value) in [(-REACH, goal.scale[0]), (REACH, goal.scale[1])] {
            let middle = f32::midpoint(track[0], track[1]);
            let [x, y] = polar(center, middle, end);
            let place = [x, y + gaps.related];
            sheet.say(&words.tick(value), Voice::Quiet, place, [0.5, 0.0]);
        }
        let shown = words.reading(goal.value);
        let room = 2.0 * track[0] * 0.86;
        let voice = match sheet.width(&shown, Voice::Large) <= room {
            true => Voice::Large,
            false => Voice::Strong,
        };
        let shown = sheet.fitted(&shown, voice, room);
        sheet.say(&shown, voice, center, [0.5, 0.5]);
        if let Some(band) = goal.band() {
            let under = center[1] + sheet.height(voice) / 2.0 + gaps.hairline;
            let name = sheet.fitted(&band.title, Voice::Plain, room);
            sheet.say(&name, Voice::Plain, [center[0], under], [0.5, 0.0]);
        }
        let area = [
            center[0] - radius,
            center[1] - radius,
            2.0 * radius,
            1.5 * radius,
        ];
        let anchor = value_of(goal).map_or(center, |v| {
            polar(
                center,
                f32::midpoint(track[0], track[1]),
                turn(goal.along(v)),
            )
        });
        sheet.spot(0, Area::Whole(area), anchor);
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        headers(words)
    }

    fn cells(&self, _: usize, words: &Words<'_>) -> Vec<String> {
        cells(self.goal(), words)
    }

    fn moved(&self, part: MovedPart, value: f64, words: &Words<'_>) -> String {
        moved(part, value, words)
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let (goal, words) = (self.goal(), &look.words);
        let mut out = legend(std::iter::once(goal), Paint::Quality, words);
        // The one target has room for its value in the legend, and not always on the dial.
        if let (Some(target), Some(last)) = (goal.target, out.last_mut()) {
            last.words = fill(&words.texts.target_at, &[("value", &words.value(target))]);
        }
        out
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let pairs = headers(words).into_iter().zip(cells(self.goal(), words));
        let said = pairs.map(|(name, value)| words.pair(&name, &value));
        said.collect::<Vec<_>>().join(", ")
    }

    fn left(&self) -> Left {
        left(std::iter::once(self.goal()))
    }
}

/// Draws the bar of one goal in `[left, top, width, height]`.
fn bar(item: usize, goal: &Goal, [left, top, wide, high]: [f32; 4], sheet: &mut Sheet<'_>) {
    let gaps = sheet.gaps;
    let x = |value: f64| left + wide * goal.along(value) as f32;
    let middle = top + high / 2.0;
    let rail = |part, value: f64, share: f32| Rail {
        item,
        part,
        value,
        way: Way::Line {
            places: [[left, middle], [left + wide, middle]],
            ends: goal.scale,
            open: false,
        },
        mark: [-0.5, 0.5].map(|side| [x(value), middle + side * high * share]),
    };
    if goal.bands.is_empty() {
        sheet.rect([left, top, wide, high], Paint::Grid);
    }
    let mut from = goal.scale[0];
    for band in &goal.bands {
        let start = x(from);
        sheet.rect(
            [start, top, x(band.to) - start, high],
            Paint::Shade(band.quality),
        );
        from = band.to;
    }
    if let Some(value) = value_of(goal) {
        // From zero where the scale has it, else from its beginning.
        let base = x(0.0_f64.clamp(goal.scale[0], goal.scale[1]));
        let end = x(value);
        let thick = high * VALUE;
        let rect = [
            base.min(end),
            top + (high - thick) / 2.0,
            (end - base).abs(),
            thick,
        ];
        sheet.rect(rect, Paint::Series(0));
        sheet.rail(rail(MovedPart::Value, value, VALUE));
    }
    if let Some(target) = goal.target {
        sheet.rail(rail(MovedPart::Target, target, TARGET));
        let (at, long) = (x(target), high * TARGET);
        let from = top + (high - long) / 2.0;
        // A ground around it keeps it apart from the bar.
        for (width, paint) in [
            (2.5 * gaps.strong, Paint::Ground),
            (1.5 * gaps.strong, Paint::Text),
        ] {
            sheet.dashed(
                vec![[at, from], [at, from + long]],
                width,
                StrokePattern::Solid,
                paint,
            );
        }
    }
}

impl Kind for Goals {
    fn count(&self) -> usize {
        self.goals().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.goals()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let goals = self.goals();
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let row = high / goals.len().max(1) as f32;
        let values: Vec<String> = goals.iter().map(|g| look.words.reading(g.value)).collect();
        let names = goals.iter().map(|g| g.title.as_str());
        let widest = sheet.widest(names, Voice::Strong);
        let shown = sheet.widest(values.iter().map(String::as_str), Voice::Plain);
        // Where names leave too little for the bars, they stand above them.
        let above = widest > wide * NAMES && row >= 3.0 * gaps.text;
        let left = if above {
            0.0
        } else {
            widest.min(wide * NAMES) + gaps.group
        };
        let right = if above {
            0.0
        } else {
            shown.min(wide * NAMES) + gaps.group
        };
        let room = (wide - left - right).max(1.0);
        let scaled = row >= if above { 4.5 } else { 3.0 } * gaps.text;
        let under = if scaled {
            gaps.text + gaps.hairline
        } else {
            0.0
        };
        let over = if above {
            gaps.text + gaps.hairline
        } else {
            0.0
        };
        let tall = (row - under - over - gaps.related).clamp(1.0, TALL * gaps.text);
        for (i, goal) in goals.iter().enumerate() {
            let start = i as f32 * row + (row - under - over - tall) / 2.0;
            let top = start + over;
            bar(i, goal, [left, top, room, tall], sheet);
            let (name_y, align_y) = if above {
                (start, 0.0)
            } else {
                (top + tall / 2.0, 0.5)
            };
            let space = if above {
                wide - shown - gaps.group
            } else {
                left - gaps.group
            };
            let name = sheet.fitted(&goal.title, Voice::Strong, space);
            sheet.say(&name, Voice::Strong, [0.0, name_y], [0.0, align_y]);
            sheet.say(&values[i], Voice::Plain, [wide, name_y], [1.0, align_y]);
            if scaled {
                let y = top + tall + gaps.hairline;
                let [from, to] = goal.scale.map(|v| look.words.tick(v));
                sheet.say(&from, Voice::Quiet, [left, y], [0.0, 0.0]);
                sheet.say(&to, Voice::Quiet, [left + room, y], [1.0, 0.0]);
            }
            let x = left + room * value_of(goal).map_or(0.0, |v| goal.along(v) as f32);
            let area = Area::Row(
                [0.0, i as f32 * row, wide, row],
                Some([left, top, room, tall]),
            );
            sheet.spot(i, area, [x, top + tall / 2.0]);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        headers(words)
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        cells(&self.goals()[at], words)
    }

    fn moved(&self, part: MovedPart, value: f64, words: &Words<'_>) -> String {
        moved(part, value, words)
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        legend(self.goals().iter(), Paint::Shade, &look.words)
    }

    fn summary(&self, words: &Words<'_>) -> String {
        summary(&self.goals().iter().collect::<Vec<_>>(), words)
    }

    fn left(&self) -> Left {
        left(self.goals().iter())
    }
}
