//! The ring of counted things: a segment for each, and the name of each group beside its own.

use crate::model::chart::{Quality, Tally, TallyTone};
use crate::view::charts::special::kind::{Kind, Look};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, arc, outward, polar};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::Words;
use crate::view::messages::fill;

/// How thick the ring is, as a share of its radius.
const THICK: f32 = 0.24;
/// The least radius of a ring with names around it; below it they stand in a list.
const NAMED: f32 = 64.0;
/// The most radius: a larger ring says no more.
const LARGEST: f32 = 150.0;
/// By how much a ring gets smaller until its names have room.
const LESS: f32 = 4.0;
/// How many widths of a fine line a segment has at least; narrower ones are not cut apart.
const CUT: f32 = 4.0;
/// The most lines of text that a name moves away from its group.
const MOVED: f32 = 3.0;
/// The most width of the list, so that names and numbers stay together.
const LIST: f32 = 340.0;

/// A name around the ring: its words, its place, and where its group is on the ring.
struct Name {
    lines: Vec<(String, Voice)>,
    /// `[left, top, width, height]`.
    rect: [f32; 4],
    turn: f32,
    /// How far it had to move from its group.
    moved: f32,
}

/// The fill and the edge of a group.
fn paints(tone: TallyTone, at: usize) -> [Paint; 2] {
    let judged = |q| [Paint::Judged(q), Paint::Quality(q)];
    match tone {
        TallyTone::Best => [Paint::Quality(Quality::Good); 2],
        TallyTone::Good => judged(Quality::Good),
        TallyTone::Neutral => [Paint::Shade(Quality::Poor), Paint::Axis],
        TallyTone::Bad => judged(Quality::Poor),
        TallyTone::Worst => [Paint::Quality(Quality::Poor); 2],
        TallyTone::Open => [Paint::Ground, Paint::Axis],
        TallyTone::Plain => [Paint::Soft(at), Paint::Series(at)],
    }
}

/// How far above its place a name begins: at the top of the ring it stands above, at the bottom
/// below.
fn height_of(turn: f32, high: f32, y: f32) -> f32 {
    y - high * outward(turn)[1]
}

impl Tally {
    /// The count and the share of a group, such as `8 (16 %)`.
    fn figures(&self, at: usize, words: &Words<'_>) -> String {
        let count = words.texts.numbers.count(self.groups()[at].count as usize);
        match self.share(at) {
            Some(share) => fill(
                &words.texts.share_of,
                &[("share", &count), ("amount", &words.percent(share))],
            ),
            None => count,
        }
    }

    /// The words of each group in one line or, for a narrow chart, in two.
    fn words(&self, two: bool, words: &Words<'_>) -> Vec<Vec<(String, Voice)>> {
        let group = |at: usize| {
            let (title, figures) = (&self.groups()[at].title, self.figures(at, words));
            if two {
                vec![(title.clone(), Voice::Strong), (figures, Voice::Quiet)]
            } else {
                vec![(words.pair(title, &figures), Voice::Plain)]
            }
        };
        (0..self.groups().len()).map(group).collect()
    }

    /// The names around a ring of this radius, each given with its width; `None` where one has no room.
    fn around(
        &self,
        all: &[(Vec<(String, Voice)>, f32)],
        radius: f32,
        sheet: &Sheet<'_>,
    ) -> Option<Vec<Name>> {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        let middle = [wide / 2.0, high / 2.0];
        let away = radius + gaps.related;
        let mut names: Vec<Name> = Vec::with_capacity(all.len());
        for (at, (lines, width)) in all.iter().enumerate() {
            let [from, to] = self.turns(at);
            let turn = f32::midpoint(from, to);
            let height = lines.len() as f32 * gaps.text;
            let y = height_of(turn, height, polar(middle, away, turn)[1]);
            let rect = [0.0, y, *width, height];
            names.push(Name {
                lines: lines.clone(),
                rect,
                turn,
                moved: 0.0,
            });
        }
        // Each side goes from the top to the bottom, and no name stands on the one before it.
        for right in [true, false] {
            let mut side: Vec<&mut Name> = names
                .iter_mut()
                .filter(|n| (n.turn < 0.5) == right)
                .collect();
            if !right {
                side.reverse();
            }
            let step = gaps.hairline;
            let mut top = 0.0_f32;
            for name in &mut side {
                let y = name.rect[1].max(top);
                name.moved = y - name.rect[1];
                name.rect[1] = y;
                top = y + name.rect[3] + step;
            }
            let mut end = high;
            for name in side.iter_mut().rev() {
                let y = name.rect[1].min(end - name.rect[3]);
                name.moved += y - name.rect[1];
                name.rect[1] = y;
                end = y - step;
            }
            if side
                .iter()
                .any(|n| n.rect[1] < 0.0 || n.moved.abs() > MOVED * gaps.text)
            {
                return None;
            }
        }
        for name in &mut names {
            let [_, y, width, height] = name.rect;
            // The ring is this wide where the name is nearest to its middle line.
            let near = (y - middle[1]).max(middle[1] - y - height).max(0.0);
            let clear = (away * away - near * near).max(0.0).sqrt();
            let place = polar(middle, away, name.turn);
            let left = place[0] - width * outward(name.turn)[0];
            let left = match (near < away, name.turn < 0.5) {
                (true, true) => left.max(middle[0] + clear),
                (true, false) => left.min(middle[0] - clear - width),
                _ => left,
            };
            if left < 0.0 || left + width > wide {
                return None;
            }
            name.rect[0] = left;
        }
        let touch = |a: &Name, b: &Name| {
            let ([x, y, w, h], [u, v, p, q]) = (a.rect, b.rect);
            x < u + p + gaps.related && u < x + w + gaps.related && y < v + q && v < y + h
        };
        let apart = names
            .iter()
            .enumerate()
            .all(|(i, a)| names[..i].iter().all(|b| !touch(a, b)));
        apart.then_some(names)
    }

    /// The largest ring whose names all have room around it.
    fn named_ring(&self, words: &Words<'_>, sheet: &Sheet<'_>) -> Option<(f32, Vec<Name>)> {
        let [wide, high] = sheet.size;
        let most = (wide.min(high) / 2.0 - sheet.gaps.hairline).min(LARGEST);
        // Names in two lines take less room beside the ring, but the eye reads one line faster.
        [false, true].into_iter().find_map(|two| {
            let widest = |lines: &[(String, Voice)]| {
                let widths = lines.iter().map(|(w, v)| sheet.width(w, *v));
                widths.fold(0.0, f32::max)
            };
            let all = self.words(two, words).into_iter();
            let all: Vec<_> = all
                .map(|lines| {
                    let wide = widest(&lines);
                    (lines, wide)
                })
                .collect();
            let mut radius = most;
            while radius >= NAMED {
                if let Some(names) = self.around(&all, radius, sheet) {
                    return Some((radius, names));
                }
                radius -= LESS;
            }
            None
        })
    }

    fn ring(&self, middle: [f32; 2], radius: f32, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let radii = [radius * (1.0 - THICK), radius];
        let one = 1.0 / self.total().max(1) as f32;
        let segment = one * std::f32::consts::TAU * radii[0];
        let line = gaps.strong;
        for (at, group) in self.groups().iter().enumerate() {
            let turns = self.turns(at);
            if group.count == 0 {
                continue;
            }
            let [area, edge] = paints(group.tone, at);
            sheet.arc(middle, radii, turns, area);
            // In a full color the cuts are gaps, elsewhere they are lines like the edge.
            let cut = if area == edge { Paint::Ground } else { edge };
            if segment >= CUT * gaps.line {
                for i in 1..group.count {
                    let turn = turns[0] + i as f32 * one;
                    let ends = radii.map(|r| polar(middle, r, turn));
                    sheet.line(ends.to_vec(), gaps.line, cut);
                }
            }
            for radius in radii {
                sheet.line(arc(middle, radius, turns), line, edge);
            }
            if self.groups().iter().filter(|g| g.count > 0).count() > 1 {
                for turn in turns {
                    let ends = radii.map(|r| polar(middle, r, turn));
                    sheet.line(ends.to_vec(), line, edge);
                }
            }
        }
        if self.total() == 0 {
            // Nothing is counted yet: an empty ring.
            for radius in radii {
                sheet.line(arc(middle, radius, [0.0, 1.0]), line, Paint::Axis);
            }
        }
    }

    fn middle(&self, middle: [f32; 2], radius: f32, words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let total = words.texts.numbers.count(self.total() as usize);
        let room = 1.8 * radius * (1.0 - THICK) - 2.0 * sheet.gaps.control;
        if sheet.width(&total, Voice::Large) > room {
            return;
        }
        let noun = sheet.fitted(self.noun(), Voice::Quiet, room);
        let (large, small) = (sheet.height(Voice::Large), sheet.height(Voice::Quiet));
        let lines = if noun.is_empty() {
            large
        } else {
            large + small
        };
        let top = middle[1] - lines / 2.0;
        sheet.say(&total, Voice::Large, [middle[0], top], [0.5, 0.0]);
        sheet.say(&noun, Voice::Quiet, [middle[0], top + large], [0.5, 0.0]);
    }

    /// The groups with a part of the ring, as what a pointer finds.
    fn spots(&self, middle: [f32; 2], radius: f32, sheet: &mut Sheet<'_>) {
        for (at, group) in self.groups().iter().enumerate() {
            if group.count == 0 {
                continue;
            }
            let turns = self.turns(at);
            let mut line = arc(middle, radius, turns);
            line.extend(arc(middle, radius * (1.0 - THICK), turns).into_iter().rev());
            let turn = f32::midpoint(turns[0], turns[1]);
            let anchor = polar(middle, radius * (1.0 - THICK / 2.0), turn);
            sheet.spot(at, Area::Inside(line), anchor);
        }
    }

    /// The groups below or beside the ring, one line for each.
    fn list(&self, [left, top, wide, row]: [f32; 4], words: &Words<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let sign = gaps.text * 0.7;
        for (at, group) in self.groups().iter().enumerate() {
            let y = top + (at as f32 + 0.5) * row;
            let [area, edge] = paints(group.tone, at);
            let box_top = y - sign / 2.0;
            sheet.rect([left, box_top, sign, sign], area);
            let half = gaps.strong / 2.0;
            let [l, t, r, b] = [
                left + half,
                box_top + half,
                left + sign - half,
                box_top + sign - half,
            ];
            let frame = vec![[l, t], [r, t], [r, b], [l, b], [l, t]];
            sheet.line(frame, gaps.strong, edge);
            let figures = self.figures(at, words);
            let taken = sheet.width(&figures, Voice::Plain) + sign + gaps.related + gaps.group;
            let name = sheet.fitted(&group.title, Voice::Plain, wide - taken);
            let begin = left + sign + gaps.related;
            sheet.say(&name, Voice::Plain, [begin, y], [0.0, 0.5]);
            sheet.say(&figures, Voice::Plain, [left + wide, y], [1.0, 0.5]);
            let line = [left, y - row / 2.0, wide, row];
            sheet.spot(at, Area::Row(line, None), [left + wide, y]);
        }
    }
}

impl Kind for Tally {
    fn count(&self) -> usize {
        self.groups().len()
    }

    fn item(&self, at: usize) -> SpecialItem {
        SpecialItem::Entry(self.groups()[at].id.clone())
    }

    fn draw(&self, look: &Look<'_>, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [wide, high] = sheet.size;
        if let Some((radius, names)) = self.named_ring(&look.words, sheet) {
            let middle = [wide / 2.0, high / 2.0];
            self.ring(middle, radius, sheet);
            self.middle(middle, radius, &look.words, sheet);
            self.spots(middle, radius, sheet);
            for (at, name) in names.into_iter().enumerate() {
                let [left, top, width, height] = name.rect;
                let align = outward(name.turn)[0];
                for (i, (words, voice)) in name.lines.iter().enumerate() {
                    let y = top + i as f32 * gaps.text;
                    sheet.say(words, *voice, [left + width * align, y], [align, 0.0]);
                }
                if name.moved.abs() > gaps.text {
                    let from = polar(middle, radius + gaps.hairline, name.turn);
                    let side = if name.turn < 0.5 { left } else { left + width };
                    let to = [side, top + height / 2.0];
                    let toward = if name.turn < 0.5 { -1.0 } else { 1.0 };
                    let to = [to[0] + toward * gaps.hairline, to[1]];
                    sheet.line(vec![from, to], gaps.line, Paint::Axis);
                }
                // A group without anything is found at its name.
                if self.groups()[at].count == 0 {
                    let row = Area::Row([left, top, width, height], None);
                    sheet.spot(at, row, [left + width / 2.0, top + height / 2.0]);
                }
            }
            return;
        }
        let row = gaps.text + gaps.control;
        let lines = self.groups().len() as f32 * row;
        let above = high - lines - gaps.group;
        let listed = above / 2.0 >= NAMED;
        let room = if listed { above } else { high };
        let radius = (room.min(wide) / 2.0 - gaps.hairline).clamp(1.0, LARGEST);
        let taken = if listed {
            2.0 * radius + gaps.group + lines
        } else {
            2.0 * radius
        };
        let top = ((high - taken) / 2.0).max(0.0);
        let middle = [wide / 2.0, top + radius];
        self.ring(middle, radius, sheet);
        self.middle(middle, radius, &look.words, sheet);
        self.spots(middle, radius, sheet);
        if listed {
            let list = wide.min(LIST);
            let at = [
                (wide - list) / 2.0,
                top + 2.0 * radius + gaps.group,
                list,
                row,
            ];
            self.list(at, &look.words, sheet);
        }
    }

    fn headers(&self, words: &Words<'_>) -> Vec<String> {
        let t = words.texts;
        [&t.group, &t.count, &t.of_all].map(String::clone).to_vec()
    }

    fn cells(&self, at: usize, words: &Words<'_>) -> Vec<String> {
        let group = &self.groups()[at];
        vec![
            group.title.clone(),
            words.texts.numbers.count(group.count as usize),
            words.percent_or_none(self.share(at)),
        ]
    }

    fn summary(&self, words: &Words<'_>) -> String {
        let numbers = &words.texts.numbers;
        let total = numbers.count(self.total() as usize);
        let total = if self.noun().is_empty() {
            total
        } else {
            words.with(total, self.noun())
        };
        let count = numbers.count(self.groups().len());
        fill(
            &words.texts.tally_summary,
            &[("total", &total), ("count", &count)],
        )
    }
}

#[cfg(test)]
mod tests {
    use rune_kit::Kit;

    use super::*;
    use crate::model::chart::TallyGroup;
    use crate::view::charts::texts::Texts;
    use crate::view::messages::SpecialMessages;

    #[test]
    fn tal_names_stand_around_the_ring_and_never_on_each_other() {
        let kit = Kit::neutral(false);
        let texts = Texts::<SpecialMessages>::of(&kit);
        let words = Words {
            texts: &texts,
            unit: "",
            axes: ("", ""),
        };
        let counts: [&[u32]; 4] = [
            &[7, 18, 10, 6, 2, 17],
            &[0, 0, 0, 5],
            &[1; 12],
            &[500, 1, 1, 1],
        ];
        for counts in counts {
            let group = |(i, n): (usize, &u32)| TallyGroup::new(i.to_string(), "Quite good", *n);
            let groups = counts.iter().enumerate().map(group).collect();
            let made = Tally::new(groups).unwrap_or_else(|_| unreachable!());
            for size in [[720.0, 440.0], [344.0, 360.0], [500.0, 260.0]] {
                let sheet = Sheet::new(&kit, size);
                let Some((radius, names)) = made.named_ring(&words, &sheet) else {
                    continue;
                };
                let middle = size.map(|s| s / 2.0);
                for (i, a) in names.iter().enumerate() {
                    let [x, y, w, h] = a.rect;
                    assert!(x >= 0.0 && y >= 0.0 && x + w <= size[0] && y + h <= size[1]);
                    let near = [
                        middle[0].clamp(x, x + w) - middle[0],
                        middle[1].clamp(y, y + h) - middle[1],
                    ];
                    assert!(near[0].hypot(near[1]) >= radius, "{counts:?} {size:?} {i}");
                    for b in &names[..i] {
                        let [u, v, p, q] = b.rect;
                        assert!(x >= u + p || u >= x + w || y >= v + q || v >= y + h);
                    }
                }
            }
            let sheet = Sheet::new(&kit, [720.0, 440.0]);
            assert!(made.named_ring(&words, &sheet).is_some(), "{counts:?}");
        }
    }
}
