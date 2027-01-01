//! Two values for each name: a hollow and a filled sign on a common scale, with a line between them
//! and both values beside it.

use crate::model::chart::{Dumbbell, Dumbbells};
use crate::model::plot::{Axis, MarkerShape};
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign};
use crate::view::charts::special::rail::{MovedPart, Rail, Way};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, share};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// The most room that names take beside the rows.
const NAMES: f32 = 0.35;
/// The least width of a scale beside names and values, in lines of text. Where there is less, they
/// stand above it.
const LEAST: f32 = 9.0;
/// How high a row is at most, in lines of text, with its words beside and above the scale.
const HIGH: [f32; 2] = [2.4, 3.4];
/// How large the signs are, in signs of a series.
const SIGN: f32 = 1.7;
/// How much of a hollow sign is hollow.
const HOLLOW: f32 = 0.6;
/// Between both values.
const DOT: &str = "\u{b7}";

/// Where the words of the rows have their room.
struct Columns {
    names: f32,
    from: f32,
    to: f32,
    /// Between both values, with the dot in its middle.
    between: f32,
    above: bool,
}

impl Dumbbells {
    fn finite(value: Option<f64>) -> Option<f64> {
        value.filter(|v| v.is_finite())
    }

    fn columns(&self, words: &Words<'_>, sheet: &Sheet<'_>) -> Columns {
        let gaps = sheet.gaps;
        let widest = |of: &dyn Fn(&Dumbbell) -> Option<f64>, voice| {
            // With the ends of the scale among them, rows on one scale are equally wide in every
            // chart that shares it.
            let ends = self.ends().map(|v| words.reading(Some(v)));
            let rows = self.rows().iter().map(|r| words.reading(of(r)));
            let texts: Vec<String> = rows.chain(ends).collect();
            sheet.widest(texts.iter().map(String::as_str), voice)
        };
        let from = widest(&|r| r.from, Voice::Plain);
        let to = widest(&|r| r.to, Voice::Strong);
        let names = self.rows().iter().map(|r| r.title.as_str());
        let names = sheet.widest(names, Voice::Plain).min(sheet.size[0] * NAMES);
        let between = sheet.width(DOT, Voice::Plain) + 3.0 * gaps.control;
        let beside = names + from + to + between + 2.0 * gaps.group;
        Columns {
            names,
            from,
            to,
            between,
            above: sheet.size[0] - beside < LEAST * gaps.text,
        }
    }

    /// The signs of a row and the line between them. The place of the one that says most.
    fn signs(&self, item: usize, [x, y, wide]: [f32; 3], sheet: &mut Sheet<'_>) -> [f32; 2] {
        let row = &self.rows()[item];
        let gaps = sheet.gaps;
        let place = |v: f64| x + wide * share(v, self.ends()).clamp(0.0, 1.0);
        let [from, to] = [row.from, row.to].map(|v| Dumbbells::finite(v).map(place));
        let size = gaps.sign * SIGN;
        let values = [
            (MovedPart::To, row.to, to),
            (MovedPart::From, row.from, from),
        ];
        for (part, value, at) in values {
            if let Some((value, at)) = value.zip(at) {
                sheet.rail(Rail {
                    item,
                    part,
                    value,
                    way: Way::Line {
                        places: [[x, y], [x + wide, y]],
                        ends: self.ends(),
                        open: false,
                    },
                    mark: [[at, y]; 2],
                });
            }
        }
        if let (Some(a), Some(b)) = (from, to) {
            sheet.line(vec![[a, y], [b, y]], 2.0 * gaps.strong, Paint::Thin(0));
        }
        if let Some(a) = from {
            sheet.sign([a, y], size, MarkerShape::Circle, Paint::Series(0));
            sheet.sign([a, y], size * HOLLOW, MarkerShape::Circle, Paint::Ground);
        }
        if let Some(b) = to {
            // Two signs at one place: the filled one lies in the hollow one.
            let same = from.is_some_and(|a| (a - b).abs() < size / 2.0);
            let size = if same { size * HOLLOW / 2.0 } else { size };
            sheet.sign([b, y], size, MarkerShape::Circle, Paint::Series(0));
        }
        [to.or(from).unwrap_or(x), y]
    }
}

impl Kind for Dumbbells {
    fn count(&self) -> usize {
        self.rows().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.rows()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let (gaps, words) = (sheet.gaps, &look.words);
        let [wide, high] = sheet.size;
        let columns = self.columns(words, sheet);
        let foot = if self.has_axis() {
            gaps.text + gaps.related
        } else {
            0.0
        };
        let count = self.rows().len().max(1) as f32;
        let most = HIGH[usize::from(columns.above)] * gaps.text;
        // Without a scale below them the rows stand as close as their words allow.
        let most = if self.has_axis() { f32::INFINITY } else { most };
        let row_high = ((high - foot) / count).min(most).max(0.0);
        let end = row_high * count;
        // A sign at the end of the scale has room beside it.
        let half = gaps.sign * SIGN / 2.0;
        let (left, right) = if columns.above {
            let [first, last] = self.ends().map(|v| {
                let words = sheet.width(&words.tick(v), Voice::Quiet);
                if self.has_axis() { words / 2.0 } else { 0.0 }
            });
            (half.max(first), wide - half.max(last))
        } else {
            let values = columns.from + columns.between + columns.to;
            let names = if columns.names > 0.0 {
                columns.names + gaps.group
            } else {
                half
            };
            (names, wide - values - gaps.group - half)
        };
        let (left, plot) = if self.has_axis() {
            // The scale stands right below the rows, as wide as they are.
            sheet.size = [right + gaps.group, end + foot];
            // Below the values beside the rows there is room for half of the last tick.
            sheet.aside = (wide - sheet.size[0]).max(0.0);
            let axes = sheet.axes(
                (Some(self.ends()), Axis::Linear, &|v, _, _| words.tick(v)),
                (None, &|v| words.tick(v)),
                left,
            );
            sheet.size = [wide, high];
            sheet.aside = 0.0;
            (axes.rect[0], axes.rect[2])
        } else {
            (left, (right - left).max(1.0))
        };
        for (i, row) in self.rows().iter().enumerate() {
            let top = i as f32 * row_high;
            // The words of a row stand beside its scale, or in a line of their own above it.
            let (said, y) = if columns.above {
                let block = gaps.text + gaps.control + gaps.sign * SIGN;
                let start = top + ((row_high - block) / 2.0).max(0.0);
                let y = start + block - half;
                (start + gaps.text / 2.0, y.min(top + row_high - half))
            } else {
                (top + row_high / 2.0, top + row_high / 2.0)
            };
            let track = vec![[left, y], [left + plot, y]];
            sheet.line(track, gaps.strong, Paint::Grid);
            let anchor = self.signs(i, [left, y, plot], sheet);
            let (from, to) = (words.reading(row.from), words.reading(row.to));
            let after = wide - columns.to - columns.between;
            sheet.say(&to, Voice::Strong, [wide, said], [1.0, 0.5]);
            sheet.say(&from, Voice::Plain, [after, said], [1.0, 0.5]);
            let dot = after + columns.between / 2.0;
            sheet.say(DOT, Voice::Quiet, [dot, said], [0.5, 0.5]);
            let room = if columns.above {
                after - columns.from - gaps.group
            } else {
                columns.names
            };
            let name = sheet.fitted(&row.title, Voice::Plain, room);
            sheet.say(&name, Voice::Plain, [0.0, said], [0.0, 0.5]);
            sheet.spot(i, Area::Row([0.0, top, wide, row_high], None), anchor);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let [from, to] = self.names().clone();
        let t = words.texts;
        vec![t.name.clone(), from, to, t.difference.clone()]
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let row = &self.rows()[at];
        vec![
            row.title.clone(),
            words.reading(row.from),
            words.reading(row.to),
            row.difference()
                .map_or_else(|| words.texts.missing.clone(), |d| words.computed(d)),
        ]
    }

    fn moved(&self, part: MovedPart, value: f64, words: &Words<'_>) -> String {
        let [from, to] = self.names();
        let name = if part == MovedPart::From { from } else { to };
        words.pair(name, &words.value(value))
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        let [from, to] = self.names();
        let named = [(Sign::Ring, from), (Sign::Marker(0), to)];
        let named = named.into_iter().filter(|(_, name)| !name.is_empty());
        named.map(|(sign, name)| Entry::plain(sign, name)).collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let mut said = vec![fill(
            &words.texts.dumbbells_summary,
            &[("count", &words.texts.numbers.count(self.rows().len()))],
        )];
        let sides: [fn(&Dumbbell) -> Option<f64>; 2] = [|r| r.from, |r| r.to];
        for (name, of) in self.names().iter().zip(sides) {
            let values = self.rows().iter().filter_map(|r| Dumbbells::finite(of(r)));
            let ends = values.fold(None, |ends: Option<[f64; 2]>, v| {
                Some(ends.map_or([v, v], |[a, b]| [a.min(v), b.max(v)]))
            });
            if let Some([low, high]) = ends {
                said.push(format!("{}.", words.pair(name, &words.span(low, high))));
            }
        }
        said.join(" ")
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for value in self.rows().iter().flat_map(|r| [r.from, r.to]) {
            left.count(value);
            let beyond = Dumbbells::finite(value).is_some_and(|v| self.beyond(v));
            left.beyond += usize::from(beyond);
        }
        left
    }
}
