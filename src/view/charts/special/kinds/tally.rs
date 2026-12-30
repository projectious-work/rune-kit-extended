//! The ring of counted things: a segment for each, and the name of each group beside its own.

use super::rim::{LARGEST, Lines, NAMED, Name, named_circle};
use crate::model::chart::{Quality, Tally, TallyTone};
use crate::view::charts::special::kind::{Kind, Look};
use crate::view::charts::special::sheet::{Area, Paint, Sheet, Voice, arc, polar};
use crate::view::charts::special::state::SpecialItem;
use crate::view::charts::special::words::Words;
use crate::view::messages::fill;

/// How thick the ring is, as a share of its radius.
const THICK: f32 = 0.24;
/// How many widths of a fine line a segment has at least; narrower ones are not cut apart.
const CUT: f32 = 4.0;
/// The most width of the list, so that names and numbers stay together.
const LIST: f32 = 340.0;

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
    fn words(&self, two: bool, words: &Words<'_>) -> Vec<Lines> {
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

    /// The largest ring whose names all have room around it.
    fn named_ring(&self, words: &Words<'_>, sheet: &Sheet<'_>) -> Option<(f32, Vec<Name>)> {
        let lines = self.words(false, words).into_iter();
        let both = lines.zip(self.words(true, words)).enumerate();
        let named = |(at, (one, two))| {
            let [from, to] = self.turns(at);
            ([one, two], f32::midpoint(from, to))
        };
        named_circle(&both.map(named).collect::<Vec<_>>(), 1.0, sheet)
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
                name.write(middle, radius, sheet);
                let [left, top, width, height] = name.rect;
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
