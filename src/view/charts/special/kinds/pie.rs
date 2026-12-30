//! Slices of a circle or of rings (`SPR-040` to `SPR-044`).

use super::rim::{LARGEST, Lines, NAMED, Name, named_circle};
use crate::model::chart::{Pie, PieRest, Quality};
use crate::view::charts::special::kind::{Entry, Kind, Look, Sign, Step, grid};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, arc, polar};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::{Left, Words};
use crate::view::messages::fill;

/// How far a pulled slice stands out, in radii.
const PULLED: f32 = 0.12;
/// How many slices have a pale area; the next ones have a full one and then one between them, so
/// that a color that comes again looks different.
const PALE: usize = 5;
/// The size of the second circle and the height of the bar, in radii of the first one.
const SECOND: f32 = 0.7;
/// The room between them and the width of the bar.
const BETWEEN: f32 = 0.7;
const BAR: f32 = 0.6;
/// The most width of the list, so that names and numbers stay together.
const LIST: f32 = 340.0;

/// The area of a slice.
fn paint(slice: usize) -> Paint {
    match slice / PALE % 3 {
        0 => Paint::Soft(slice),
        1 => Paint::Series(slice),
        _ => Paint::Half(slice),
    }
}

/// Where a slice is.
#[derive(Clone, Copy)]
struct Wedge {
    middle: [f32; 2],
    /// The inner and the outer one.
    radii: [f32; 2],
    turns: [f32; 2],
}

impl Wedge {
    fn turn(&self) -> f32 {
        f32::midpoint(self.turns[0], self.turns[1])
    }

    fn whole(&self) -> bool {
        self.turns[1] - self.turns[0] > 0.9999
    }

    fn outline(&self) -> Vec<[f32; 2]> {
        let [inner, outer] = self.radii;
        let mut line = arc(self.middle, outer, self.turns);
        if inner > 0.0 {
            line.extend(arc(self.middle, inner, self.turns).into_iter().rev());
        } else {
            line.push(self.middle);
        }
        line
    }

    fn area(&self, paint: Paint, sheet: &mut Sheet<'_>) {
        let [inner, outer] = self.radii;
        if inner > 0.0 {
            sheet.arc(self.middle, self.radii, self.turns, paint);
            return;
        }
        // Without a ring of no width, whose triangles would have no area.
        let line = arc(self.middle, outer, self.turns);
        let corners = line.windows(2).flat_map(|p| [self.middle, p[0], p[1]]);
        sheet.triangles(corners.collect(), paint);
    }

    fn edge(&self, paint: Paint, sheet: &mut Sheet<'_>) {
        let width = sheet.gaps.strong;
        if self.whole() {
            for radius in self.radii.into_iter().filter(|r| *r > 0.0) {
                sheet.line(arc(self.middle, radius, self.turns), width, paint);
            }
            return;
        }
        let mut line = self.outline();
        line.extend(line.first().copied());
        sheet.line(line, width, paint);
    }

    /// Where a text of this half size has room inside; the nearer to the edge, the more it has.
    fn room(&self, half: [f32; 2]) -> Option<[f32; 2]> {
        let [inner, outer] = self.radii;
        let within = |at: [f32; 2]| {
            [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                .iter()
                .all(|[a, b]| {
                    let x = at[0] + a * half[0] - self.middle[0];
                    let y = at[1] + b * half[1] - self.middle[1];
                    let away = x.hypot(y);
                    let turn = x.atan2(-y) / std::f32::consts::TAU;
                    let past = (turn - self.turns[0]).rem_euclid(1.0);
                    let inside = self.whole() || past <= self.turns[1] - self.turns[0];
                    away >= inner && away <= outer && inside
                })
        };
        // The middle first; then, on a thin ring, where the text lies along it.
        let along = [0.5, 0.35, 0.65, 0.2, 0.8, 0.1, 0.9];
        let away: &[f32] = if inner > 0.0 {
            &[0.5]
        } else {
            &[0.6, 0.7, 0.5, 0.8]
        };
        along.into_iter().find_map(|part| {
            let turn = self.turns[0] + (self.turns[1] - self.turns[0]) * part;
            away.iter().find_map(|share| {
                let at = polar(self.middle, inner + (outer - inner) * share, turn);
                within(at).then_some(at)
            })
        })
    }
}

impl Pie {
    fn several(&self) -> bool {
        self.all_rings().len() > 1
    }

    /// The value and the share of a slice, such as `8 € (16 %)`.
    fn figures(&self, ring: usize, slice: usize, words: &Words<'_>) -> String {
        let value = words.reading(self.all_rings()[ring].values[slice]);
        match self.share(ring, slice) {
            Some(share) => fill(
                &words.texts.share_of,
                &[("share", &value), ("amount", &words.percent(share))],
            ),
            None => value,
        }
    }

    /// Draws a slice with its share where it has room.
    fn slice(
        &self,
        [ring, slice]: [usize; 2],
        wedge: Wedge,
        words: &Words<'_>,
        sheet: &mut Sheet<'_>,
    ) {
        if wedge.turns[0] >= wedge.turns[1] {
            return;
        }
        let area = paint(slice);
        wedge.area(area, sheet);
        wedge.edge(Paint::Series(slice), sheet);
        let anchor = polar(
            wedge.middle,
            f32::midpoint(wedge.radii[0], wedge.radii[1]),
            wedge.turn(),
        );
        let item = ring * self.slices().len() + slice;
        sheet.spot(item, Area::Inside(wedge.outline()), anchor);
        // Beside a single circle the names have the shares.
        let named = !self.several() && self.rest_from().is_none();
        if let Some(share) = self.share(ring, slice).filter(|_| !named) {
            inside(&words.percent(share), area, &wedge, sheet);
        }
    }

    /// All rings around a middle.
    fn circle(&self, middle: [f32; 2], radius: f32, words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let rings = self.all_rings().len();
        let hole = radius * self.hole_share() as f32;
        let thick = (radius - hole) / rings as f32;
        for ring in 0..rings {
            let inner = hole + thick * ring as f32;
            let radii = [inner, inner + thick];
            if self.total(ring) <= 0.0 {
                for r in radii.into_iter().filter(|r| *r > 0.0) {
                    sheet.line(arc(middle, r, [0.0, 1.0]), sheet.gaps.strong, Paint::Axis);
                }
                continue;
            }
            let turns = self.turns(ring, 0..self.slices().len(), 0.0);
            for (slice, turns) in turns.into_iter().enumerate() {
                // Out of the inside of a ring a slice would lie on the next one.
                let pulled = self.slices()[slice].pulled && ring + 1 == rings;
                let turn = f32::midpoint(turns[0], turns[1]);
                let out = if pulled { PULLED * radius } else { 0.0 };
                let wedge = Wedge {
                    middle: polar(middle, out, turn),
                    radii,
                    turns,
                };
                self.slice([ring, slice], wedge, words, sheet);
            }
        }
    }

    /// How far the slices reach, in radii.
    fn reach(&self) -> f32 {
        1.0 + if self.slices().iter().any(|s| s.pulled) {
            PULLED
        } else {
            0.0
        }
    }

    /// The names around the circle, where all have room.
    fn names(&self, words: &Words<'_>, sheet: &Sheet<'_>) -> Option<(f32, Vec<Name>)> {
        let turns = self.turns(0, 0..self.slices().len(), 0.0);
        let named = |(at, turns): (usize, [f32; 2])| {
            let (title, figures) = (&self.slices()[at].title, self.figures(0, at, words));
            let one: Lines = vec![(words.pair(title, &figures), Voice::Plain)];
            let two = vec![(title.clone(), Voice::Strong), (figures, Voice::Quiet)];
            ([one, two], f32::midpoint(turns[0], turns[1]))
        };
        let names: Vec<_> = turns.into_iter().enumerate().map(named).collect();
        named_circle(&names, self.reach(), sheet)
    }

    /// The slices below the circle, one line for each.
    fn list(&self, [left, top, wide, row]: [f32; 4], words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let sign = gaps.text * 0.7;
        for (at, slice) in self.slices().iter().enumerate() {
            let y = top + (at as f32 + 0.5) * row;
            sheet.rect([left, y - sign / 2.0, sign, sign], paint(at));
            sheet.rect([left, y - sign / 2.0, gaps.strong, sign], Paint::Series(at));
            let figures = self.figures(0, at, words);
            let taken = sheet.width(&figures, Voice::Plain) + sign + gaps.related + gaps.group;
            let name = sheet.fitted(&slice.title, Voice::Plain, wide - taken);
            sheet.say(
                &name,
                Voice::Plain,
                [left + sign + gaps.related, y],
                [0.0, 0.5],
            );
            sheet.say(&figures, Voice::Plain, [left + wide, y], [1.0, 0.5]);
            let line = [left, y - row / 2.0, wide, row];
            sheet.spot(at, Area::Row(line, None), [left + wide, y]);
        }
    }

    /// One circle with its names around it or in a list below.
    fn single(&self, words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        if let Some((radius, names)) = self.names(words, sheet) {
            let middle = [wide / 2.0, high / 2.0];
            self.circle(middle, radius, words, sheet);
            for (at, name) in names.into_iter().enumerate() {
                name.write(middle, radius * self.reach(), sheet);
                if self.share(0, at).is_none_or(|s| s <= 0.0) {
                    // A slice without a value is found at its name.
                    let [left, top, width, height] = name.rect;
                    let row = Area::Row(name.rect, None);
                    sheet.spot(at, row, [left + width / 2.0, top + height / 2.0]);
                }
            }
            return;
        }
        let row = gaps.text + gaps.control;
        let lines = self.slices().len() as f32 * row;
        let above = high - lines - gaps.group;
        let listed = above / 2.0 / self.reach() >= NAMED;
        let room = if listed { above } else { high };
        let reach = (room.min(wide) / 2.0 - gaps.hairline).clamp(1.0, LARGEST);
        let below = if listed { gaps.group + lines } else { 0.0 };
        let top = ((high - 2.0 * reach - below) / 2.0).max(0.0);
        self.circle(
            [wide / 2.0, top + reach],
            reach / self.reach(),
            words,
            sheet,
        );
        if listed {
            let list = wide.min(LIST);
            let top = top + 2.0 * reach + gaps.group;
            self.list([(wide - list) / 2.0, top, list, row], words, sheet);
        }
    }

    /// Rings with the order of their names below.
    fn ringed(&self, words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let named = high > 2.0 * NAMED + gaps.text + gaps.group;
        let below = if named { gaps.text + gaps.related } else { 0.0 };
        let reach = (wide.min(high - below) / 2.0 - gaps.hairline).clamp(1.0, 1.2 * LARGEST);
        let top = (high - below - 2.0 * reach) / 2.0;
        self.circle(
            [wide / 2.0, top + reach],
            reach / self.reach(),
            words,
            sheet,
        );
        if named {
            let order = fill(&words.texts.rings_outward, &[("names", &self.titles())]);
            let order = sheet.fitted(&order, Voice::Quiet, wide);
            let at = [wide / 2.0, top + 2.0 * reach + gaps.related];
            sheet.say(&order, Voice::Quiet, at, [0.5, 0.0]);
        }
    }

    fn titles(&self) -> String {
        let names: Vec<&str> = self.all_rings().iter().map(|r| r.title.as_str()).collect();
        names.join(", ")
    }

    /// The circle and, larger beside it, what its last slice holds.
    fn split(&self, (from, shown): (usize, PieRest), words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let second = match shown {
            PieRest::Pie => 2.0 * SECOND,
            PieRest::Bar => BAR,
        };
        let long = 1.0 + self.reach() + BETWEEN + second;
        let least = (high / 2.0 / self.reach()).min(wide / long) - gaps.hairline;
        let radius = least.clamp(1.0, LARGEST);
        let left = (wide - long * radius) / 2.0;
        let middle = [left + self.reach() * radius, high / 2.0];
        let count = self.slices().len();
        let total = self.total(0);
        let rest: f64 = (from..count).filter_map(|s| self.share(0, s)).sum();
        // The slice of the rest looks at what shows it larger.
        let start = 0.25 + rest / 2.0;
        let hole = radius * self.hole_share() as f32;
        if total <= 0.0 {
            sheet.line(arc(middle, radius, [0.0, 1.0]), gaps.strong, Paint::Axis);
            return;
        }
        let mut turn = start;
        for slice in 0..from {
            let share = self.share(0, slice).unwrap_or(0.0);
            let turns = [turn as f32, (turn + share) as f32];
            turn += share;
            let pulled = self.slices()[slice].pulled;
            let out = if pulled { PULLED * radius } else { 0.0 };
            let wedge = Wedge {
                middle: polar(middle, out, f32::midpoint(turns[0], turns[1])),
                radii: [hole, radius],
                turns,
            };
            self.slice([0, slice], wedge, words, sheet);
        }
        if rest <= 0.0 {
            return;
        }
        let turns = [0.25 - rest / 2.0, 0.25 + rest / 2.0].map(|t| t as f32);
        let wedge = Wedge {
            middle,
            radii: [hole, radius],
            turns,
        };
        let area = Paint::Shade(Quality::Poor);
        wedge.area(area, sheet);
        wedge.edge(Paint::Axis, sheet);
        inside(&words.percent(rest), area, &wedge, sheet);
        let half = SECOND * radius;
        let begin = middle[0] + (1.0 + BETWEEN) * radius;
        let far = match shown {
            PieRest::Pie => begin + half,
            PieRest::Bar => begin,
        };
        // From the ends of the slice to the top and the bottom of the second one.
        let ends = turns.map(|t| polar(middle, radius, if rest > 0.5 { 0.25 } else { t }));
        for (end, y) in ends.into_iter().zip([middle[1] - half, middle[1] + half]) {
            let to = match shown {
                PieRest::Pie => tangent(end, [far, middle[1]], half, y < middle[1]),
                PieRest::Bar => [far, y],
            };
            sheet.line(vec![end, to], gaps.axis, Paint::Axis);
        }
        match shown {
            PieRest::Pie => {
                let turns = self.turns(0, from..count, 0.0);
                for (slice, turns) in (from..count).zip(turns) {
                    let wedge = Wedge {
                        middle: [far, middle[1]],
                        radii: [0.0, half],
                        turns,
                    };
                    self.slice([0, slice], wedge, words, sheet);
                }
            }
            PieRest::Bar => self.bar(
                from,
                [begin, middle[1] - half, BAR * radius, 2.0 * half],
                words,
                sheet,
            ),
        }
    }

    /// The slices from a place on as parts of a bar, the first one at the top.
    fn bar(
        &self,
        from: usize,
        [left, top, wide, high]: [f32; 4],
        words: &Words<'_>,
        sheet: &mut Sheet<'_>,
    ) {
        let count = self.slices().len();
        for (slice, [begin, end]) in (from..count).zip(self.turns(0, from..count, 0.0)) {
            if begin >= end {
                continue;
            }
            let rect = [left, top + begin * high, wide, (end - begin) * high];
            let area = paint(slice);
            sheet.rect(rect, area);
            let [x, y, w, h] = rect;
            let frame = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]];
            sheet.line(frame, sheet.gaps.strong, Paint::Series(slice));
            let at = [x + w / 2.0, y + h / 2.0];
            sheet.spot(slice, Area::Rect(rect), at);
            let share = self.share(0, slice).unwrap_or(0.0);
            let share = words.percent(share);
            let room = [w, h].map(|s| s - 2.0 * sheet.gaps.strong);
            let fits = sheet.width(&share, Voice::Plain) <= room[0];
            if fits && sheet.height(Voice::Plain) <= room[1] {
                sheet.say_on(&share, Voice::Plain, at, area);
            }
        }
    }
}

/// Writes a text in a slice if it has room there.
fn inside(text: &str, area: Paint, wedge: &Wedge, sheet: &mut Sheet<'_>) {
    let pad = sheet.gaps.hairline + sheet.gaps.strong;
    let half = [
        sheet.width(text, Voice::Plain) / 2.0 + pad,
        sheet.height(Voice::Plain) / 2.0,
    ];
    if let Some(at) = wedge.room(half) {
        sheet.say_on(text, Voice::Plain, at, area);
    }
}

/// Where a line from a place touches a circle, at its upper or its lower side.
fn tangent(from: [f32; 2], middle: [f32; 2], radius: f32, above: bool) -> [f32; 2] {
    let (dx, dy) = (from[0] - middle[0], from[1] - middle[1]);
    let away = dx.hypot(dy).max(radius);
    let toward = dy.atan2(dx);
    let aside = (radius / away).acos();
    // The first place is on the left, where a larger angle is further up.
    let angle = if above {
        toward + aside
    } else {
        toward - aside
    };
    [
        middle[0] + radius * angle.cos(),
        middle[1] + radius * angle.sin(),
    ]
}

impl Kind for Pie {
    fn count(&self) -> usize {
        self.all_rings().len() * self.slices().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        let count = self.slices().len();
        if self.several() {
            return SpecialItem::Value {
                series: self.all_rings()[at / count].id.clone(),
                at: at % count,
            };
        }
        SpecialItem::Entry(self.slices()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        match self.rest_from() {
            Some(rest) => self.split(rest, &look.words, sheet),
            None if self.several() => self.ringed(&look.words, sheet),
            None => self.single(&look.words, sheet),
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        if self.several() {
            return [&t.ring, &t.slice, &t.value, &t.of_ring]
                .map(String::clone)
                .to_vec();
        }
        [&t.slice, &t.value, &t.of_all].map(String::clone).to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let count = self.slices().len();
        let (ring, slice) = (at / count, at % count);
        let series = &self.all_rings()[ring];
        let mut out = Vec::new();
        out.extend(self.several().then(|| series.title.clone()));
        out.push(self.slices()[slice].title.clone());
        out.push(words.reading(series.values[slice]));
        out.push(words.percent_or_none(self.share(ring, slice)));
        out
    }

    fn named(&self) -> usize {
        1 + usize::from(self.several())
    }

    fn step(&self, at: usize, step: Step) -> usize {
        let count = self.slices().len();
        let (ring, slice) = (at / count, at % count);
        match step {
            // Around the middle there is no end.
            Step::Left => ring * count + (slice + count - 1) % count,
            Step::Right => ring * count + (slice + 1) % count,
            // Up is outward.
            Step::Up if self.several() => grid(at, [count, self.all_rings().len()], Step::Down),
            Step::Down if self.several() => grid(at, [count, self.all_rings().len()], Step::Up),
            Step::Up => slice.saturating_sub(1),
            Step::Down => (slice + 1).min(count - 1),
            _ => grid(at, [count, self.all_rings().len()], step),
        }
    }

    fn legend(&self, look: &Look<'_>) -> Vec<Entry> {
        let rest = self.rest_from();
        if !self.several() && rest.is_none() {
            // The names stand beside the slices.
            return Vec::new();
        }
        let shown = |s: usize| (0..self.all_rings().len()).any(|r| self.share(r, s) > Some(0.0));
        let slices = self.slices().iter().enumerate().filter(|(i, _)| shown(*i));
        let entry = |(i, s): (usize, &crate::model::chart::PieSlice)| {
            Entry::plain(Sign::Area(paint(i)), s.title.clone())
        };
        let mut all: Vec<Entry> = slices.map(entry).collect();
        let more = Sign::Area(Paint::Shade(Quality::Poor));
        all.extend(rest.map(|_| Entry::plain(more, look.words.texts.rest.clone())));
        all
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let t = words.texts;
        let count = t.numbers.count(self.slices().len());
        if self.several() {
            let rings = t.numbers.count(self.all_rings().len());
            return fill(
                &t.rings_summary,
                &[
                    ("rings", &rings),
                    ("count", &count),
                    ("names", &self.titles()),
                ],
            );
        }
        let total = words.computed(self.total(0));
        fill(&t.pie_summary, &[("count", &count), ("total", &total)])
    }

    fn left(&self) -> Left {
        let mut left = Left::default();
        for &value in self.all_rings().iter().flat_map(|r| r.values.iter()) {
            left.count(value);
            left.negative += usize::from(value.is_some_and(|v| v.is_finite() && v < 0.0));
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spr045_the_first_fifteen_slices_look_different() {
        // The palette of a theme has at least five colors.
        let looks = (0..15).map(|slice| (std::mem::discriminant(&paint(slice)), slice % PALE));
        assert_eq!(looks.collect::<std::collections::HashSet<_>>().len(), 15);
    }

    #[test]
    fn spr041_a_text_stands_in_a_slice_only_where_it_has_room() {
        let wedge = |to| Wedge {
            middle: [100.0, 100.0],
            radii: [0.0, 100.0],
            turns: [0.0, to],
        };
        assert!(wedge(0.25).room([16.0, 8.0]).is_some());
        assert!(wedge(0.03).room([16.0, 8.0]).is_none());
        assert!(wedge(1.0).room([16.0, 8.0]).is_some());
        // Across the top, where the turns begin again.
        let across = Wedge {
            turns: [0.8, 1.2],
            ..wedge(1.0)
        };
        assert!(across.room([16.0, 8.0]).is_some());
    }

    #[test]
    fn spr044_the_lines_to_the_second_circle_touch_it() {
        let (from, middle) = ([0.0, 0.0], [100.0, 0.0]);
        for (above, side) in [(true, -1.0), (false, 1.0)] {
            let at = tangent(from, middle, 50.0, above);
            let radius = [at[0] - 100.0, at[1]];
            assert!((radius[0].hypot(radius[1]) - 50.0).abs() < 1e-3);
            assert!((radius[0] * at[0] + radius[1] * at[1]).abs() < 1e-1);
            assert!(at[1] * side > 0.0);
        }
    }
}
