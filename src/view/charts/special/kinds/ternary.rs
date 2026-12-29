//! Mixtures of three parts in a triangle.

use crate::model::base::Id;
use crate::model::chart::Ternary;
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, looks};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;
use crate::view::render::number_text;

/// The lines of the grid divide each side into this many parts.
const PARTS: usize = 5;

/// The corners: the first part at the top, the second at the left, the third at the right.
struct Triangle([[f32; 2]; 3]);

impl Triangle {
    fn at(&self, shares: [f64; 3]) -> [f32; 2] {
        let of = |i: usize| {
            let all = self.0.iter().zip(shares);
            all.map(|(corner, s)| corner[i] * s as f32).sum()
        };
        [of(0), of(1)]
    }
}

/// Shares of which part `a` has `s` and part `b` the rest.
fn between(a: usize, b: usize, s: f64) -> [f64; 3] {
    let mut out = [0.0; 3];
    out[a] = s;
    out[b] = 1.0 - s;
    out
}

impl Kind for Ternary {
    fn count(&self) -> usize {
        self.points().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.points()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let ratio = 3.0_f32.sqrt() / 2.0;
        let tick = sheet.width(&look.words.percent(1.0), Voice::Quiet) + gaps.related;
        let line = gaps.text + gaps.control;
        let side = (wide - 2.0 * tick).min((high - 3.0 * line) / ratio);
        if side < 2.0 * gaps.text {
            return;
        }
        let top = line + (high - 3.0 * line - side * ratio) / 2.0;
        let (middle, foot) = (wide / 2.0, top + side * ratio);
        let left = middle - side / 2.0;
        let triangle = Triangle([[middle, top], [left, foot], [left + side, foot]]);
        for i in 1..PARTS {
            let s = i as f64 / PARTS as f64;
            // Lines on which one part has the share `s`, each with its label where it begins.
            let lines = [(0, 1, 2), (1, 2, 0), (2, 0, 1)];
            for (part, from, to) in lines {
                let ends = [between(part, from, s), between(part, to, s)];
                let ends = ends.map(|e| triangle.at(e));
                sheet.line(ends.to_vec(), gaps.line, Paint::Grid);
                let (place, align) = match part {
                    0 => ([ends[0][0] - gaps.control, ends[0][1]], [1.0, 0.5]),
                    1 => ([ends[0][0], ends[0][1] + gaps.control], [0.5, 0.0]),
                    _ => ([ends[0][0] + gaps.control, ends[0][1]], [0.0, 0.5]),
                };
                sheet.say(&look.words.percent(s), Voice::Quiet, place, align);
            }
        }
        let [a, b, c] = triangle.0;
        sheet.line(vec![a, b, c, a], gaps.strong, Paint::Axis);
        let room = side / 2.0 + tick - gaps.related;
        let names = self.parts().each_ref();
        let names = names.map(|n| sheet.fitted(n, Voice::Strong, room));
        sheet.say(
            &names[0],
            Voice::Strong,
            [a[0], a[1] - gaps.control],
            [0.5, 1.0],
        );
        let below = foot + line + gaps.hairline;
        sheet.say(&names[1], Voice::Strong, [b[0] - tick, below], [0.0, 0.0]);
        sheet.say(&names[2], Voice::Strong, [c[0] + tick, below], [1.0, 0.0]);
        for (i, point) in self.points().iter().enumerate() {
            let Some(shares) = point.shares().filter(|_| look.shows(point.group)) else {
                continue;
            };
            let at = triangle.at(shares);
            let sign = looks(point.group).1;
            sheet.sign(at, gaps.sign + gaps.strong, sign, Paint::Ground);
            sheet.sign(at, gaps.sign, sign, Paint::Series(point.group));
            sheet.spot(i, Area::Dot(at), at);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let first = std::iter::once(words.texts.name.clone());
        let group = (!self.groups().is_empty()).then(|| words.texts.group.clone());
        first.chain(group).chain(self.parts().clone()).collect()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let point = &self.points()[at];
        let shares = point.shares();
        let part = |i: usize| match shares {
            // The share, and the amount as the host has it.
            Some(s) => {
                let (share, amount) = (words.percent(s[i]), words.value(point.parts[i]));
                let same = share == amount;
                let both = [("share", share.as_str()), ("amount", &amount)];
                if same {
                    share
                } else {
                    fill(&words.texts.share_of, &both)
                }
            }
            None if point.parts[i].is_finite() => {
                words.with(number_text(point.parts[i]), words.unit)
            }
            None => words.texts.not_finite.clone(),
        };
        std::iter::once(point.title.clone())
            .chain(self.groups().get(point.group).cloned())
            .chain([part(0), part(1), part(2)])
            .collect()
    }

    fn series_of(&self, at: usize) -> Option<usize> {
        Some(self.points()[at].group)
    }

    fn legend(&self, _: &Look<'_>) -> Vec<Entry> {
        let all = self.groups().iter().enumerate();
        all.map(|(i, title)| Entry::of(i, Id::new(i.to_string()), Sign::Marker(i), title.clone()))
            .collect()
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let [a, b, c] = self.parts();
        fill(
            &words.texts.ternary_summary,
            &[
                ("count", &self.points().len().to_string()),
                ("a", a),
                ("b", b),
                ("c", c),
            ],
        )
    }

    fn left(&self) -> Left {
        Left {
            no_place: self
                .points()
                .iter()
                .filter(|p| p.shares().is_none())
                .count(),
            ..Left::default()
        }
    }
}
