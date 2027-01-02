//! How a diagram of sets is drawn.

use std::sync::Arc;

use super::{Region, Sets};
use crate::model::base::Id;
use crate::model::drawing::lines::decimals;
use crate::model::drawing::{Anchor, Area, Paint, Picture, Sketch, Stroke, Tone, Type, Weight};

type At = [f32; 2];

/// How much of its color a set has; where sets cover each other the shares add up.
const SOFT: f32 = 0.2;
/// The same where some regions are emphasized, and how much of the color those have.
const PALE: f32 = 0.06;
const MARKED: f32 = 0.42;
/// The room between the outlines and the frame around them.
const FRAME: f32 = 32.0;

fn place(at: [f64; 2]) -> At {
    at.map(|v| v as f32)
}

fn rings(region: &Region) -> Vec<Vec<At>> {
    let ring = |edge: &Vec<[f64; 2]>| edge.iter().map(|&at| place(at)).collect();
    region.edges.iter().map(ring).collect()
}

/// One line of the text of a region.
struct Line {
    words: String,
    style: Type,
    tone: Tone,
    /// The region and the number of an entry.
    entry: Option<(usize, usize)>,
}

/// The size of lines that stand below each other.
fn size(pen: &Sketch<'_>, lines: &[Line]) -> At {
    lines.iter().fold([0.0; 2], |[w, h], line| {
        let [wide, high] = pen.measure(&line.words, line.style);
        [w.max(wide), h + high]
    })
}

/// Writes lines around a middle, and notes where the entries among them stand.
fn write(
    pen: &mut Sketch<'_>,
    [x, y]: At,
    lines: &[Line],
    entries: &mut Vec<(usize, usize, [f32; 4])>,
) {
    let mut top = y - size(pen, lines)[1] / 2.0;
    for line in lines {
        let high = pen.measure(&line.words, line.style)[1];
        let at = [x, top + high / 2.0];
        let rect = pen.text(at, Anchor::Middle, &line.words, line.style, line.tone);
        entries.extend(line.entry.map(|(mask, n)| (mask, n, rect)));
        top += high;
    }
}

/// Lines at their place, for a region without room with the way to it.
struct Placed {
    middle: At,
    size: At,
    lines: Vec<Line>,
    from: Option<At>,
}

impl Placed {
    /// Left, top, right and bottom.
    fn rect(&self) -> [f32; 4] {
        let ([x, y], [w, h]) = (self.middle, self.size);
        [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
    }

    /// Whether a place is on it or next to it.
    fn is_near(&self, [x, y]: At, room: f32) -> bool {
        let [l, t, r, b] = self.rect();
        x > l - room && x < r + room && y > t - room && y < b + room
    }
}

impl Picture for Sets {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        let texts = self.texts(pen);
        let marked = (0..1 << self.items().len()).any(|mask| self.is_marked(mask));
        let frame = self.frame(pen, &texts);
        for at in self.own_outlines() {
            let share = if marked { PALE } else { SOFT };
            self.shape(pen, at, Paint::clear(Tone::Series(at), share));
        }
        for (mask, region) in self.places() {
            if self.is_marked(mask) {
                pen.region(rings(region), Paint::clear(Tone::Series(0), MARKED));
            }
        }
        for at in self.own_outlines() {
            let stroke = Stroke::new(Tone::Series(at), Weight::Outline);
            self.shape(pen, at, Paint::outline(stroke));
        }
        let mut entries = Vec::new();
        for text in &texts {
            if let Some(from) = text.from {
                pen.circle(from, 2.0, Paint::full(Tone::Quiet));
                let line = way_to(from, text);
                pen.line(line, Stroke::new(Tone::Quiet, Weight::Line));
            }
            write(pen, text.middle, &text.lines, &mut entries);
        }
        for (mask, region) in self.places() {
            let detail = words(&self.lines(pen, mask));
            let id = Id::new(format!("region/{mask}"));
            let name = self.region_name(mask);
            pen.part(&id, name, detail, Area::Region(rings(region)));
        }
        if let Some(frame) = frame {
            self.outside(pen, frame, &mut entries);
        }
        self.entries(pen, entries, frame.is_some());
        let count = |n: usize| pen.number(n as f64, 0);
        let (sets, regions) = (count(self.items().len()), count(self.places().count()));
        let values = [("sets", sets.as_str()), ("regions", regions.as_str())];
        pen.summarize(pen.words("Sets: {sets}, regions: {regions}", &values));
    }
}

fn words(lines: &[Line]) -> String {
    let words: Vec<&str> = lines.iter().map(|line| line.words.as_str()).collect();
    words.join(", ")
}

/// The line from a region to the edge of its text.
fn way_to(from: At, text: &Placed) -> [At; 2] {
    let [x, y] = [text.middle[0] - from[0], text.middle[1] - from[1]];
    let [w, h] = text.size.map(|v| v / 2.0 + 3.0);
    // The part of the way that lies within the box of the text.
    let inside = (w / x.abs().max(1e-3)).min(h / y.abs().max(1e-3)).min(1.0);
    let end = [from[0] + x * (1.0 - inside), from[1] + y * (1.0 - inside)];
    [from, end]
}

impl Sets {
    fn is_marked(&self, mask: usize) -> bool {
        self.content(mask).is_some_and(super::SetRegion::is_marked)
    }

    /// The sets without those that have the outline of an earlier one.
    fn own_outlines(&self) -> impl Iterator<Item = usize> + use<'_> {
        (0..self.items().len()).filter(|&at| self.twin(at) == at)
    }

    /// The first set with the same outline.
    fn twin(&self, at: usize) -> usize {
        let outlines = self.outlines();
        let same = |n: &usize| outlines[*n].is_same(&outlines[at]);
        (0..at).find(same).unwrap_or(at)
    }

    fn shape(&self, pen: &mut Sketch<'_>, at: usize, paint: Paint) {
        let outline = &self.outlines()[at];
        if outline.radii[0] == outline.radii[1] {
            pen.circle(place(outline.center), outline.radii[0] as f32, paint);
        } else {
            pen.shape(self.edge(at), paint);
        }
    }

    fn edge(&self, at: usize) -> Vec<At> {
        let step = |n: u16| f64::from(n) / 180.0 * std::f64::consts::TAU;
        let outline = &self.outlines()[at];
        (0..180).map(|n| place(outline.at(step(n)))).collect()
    }

    /// The name of a set, with those that are equal to it.
    fn full_name(&self, at: usize) -> String {
        let same = (0..self.items().len()).filter(|&n| self.twin(n) == at);
        let names: Vec<&str> = same.map(|n| self.items()[n].name()).collect();
        names.join(" = ")
    }

    /// The names of all sets and the content of all regions at their places.
    fn texts(&self, pen: &Sketch<'_>) -> Vec<Placed> {
        let placed = |middle: At, lines: Vec<Line>| Placed {
            middle,
            size: size(pen, &lines),
            lines,
            from: None,
        };
        let mut texts = Vec::new();
        for at in self.own_outlines() {
            let Some((on, away)) = self.name_place(at) else {
                continue;
            };
            let lines = vec![Line {
                words: self.full_name(at),
                style: Type::Strong,
                tone: Tone::Ink,
                entry: None,
            }];
            let mut text = placed(place(on), lines);
            let (away, gap) = (place(away), pen.spacing().control);
            let side = away.map(|v| if v.abs() < 0.1 { 0.0 } else { v.signum() });
            for n in 0..2 {
                text.middle[n] += away[n] * gap + side[n] * text.size[n] / 2.0;
            }
            texts.push(text);
        }
        let mut tight = Vec::new();
        for (mask, region) in self.places() {
            let lines = self.lines(pen, mask);
            if lines.is_empty() {
                continue;
            }
            let text = placed(place(region.middle), lines);
            if region.fits([text.size[0] + 4.0, text.size[1]]) {
                texts.push(text);
            } else {
                tight.push(text);
            }
        }
        for mut text in tight {
            text.from = Some(text.middle);
            text.middle = self.beside(&text, &texts);
            texts.push(text);
        }
        texts
    }

    /// The nearest place beside the diagram for a text without room in its region, to which a line
    /// leads that crosses no other text.
    fn beside(&self, text: &Placed, others: &[Placed]) -> At {
        let [x, y] = text.middle;
        let [w, h] = text.size.map(|v| v / 2.0 + 4.0);
        let mut best = (f32::INFINITY, text.middle);
        for turn in 0..32u8 {
            let (sin, cos) = (f32::from(turn) * std::f32::consts::PI / 16.0).sin_cos();
            let at = |far: f32| [x + cos * far, y + sin * far];
            // Out of all sets with the whole text.
            let free = |far: &f32| {
                let [x, y] = at(*far);
                let steps = [-1.0f32, -0.5, 0.0, 0.5, 1.0];
                let mut places = steps
                    .iter()
                    .flat_map(|a| steps.map(|b| [x + a * w, y + b * h]));
                places.all(|p| self.is_outside(p))
            };
            let mut steps = (1..200u16).map(|n| f32::from(n) * 5.0);
            // A little farther than it has to be.
            let Some(far) = steps.find(free).map(|far| far + 10.0) else {
                continue;
            };
            let mut way = (0..=40u8).map(|n| at(far * f32::from(n) / 40.0));
            let crossed = way.any(|p| others.iter().any(|o| o.is_near(p, 3.0)));
            let [cx, cy] = at(far);
            let covered = others.iter().any(|o| {
                let [l, t, r, b] = o.rect();
                cx + w > l && cx - w < r && cy + h > t && cy - h < b
            });
            // A line that is upright or level looks calmer than a slanting one.
            let slant = if turn % 8 == 0 { 0.0 } else { 6.0 };
            let blocked = if crossed || covered { 10_000.0 } else { 0.0 };
            let cost = far + slant + blocked;
            if cost < best.0 {
                best = (cost, at(far));
            }
        }
        best.1
    }

    fn is_outside(&self, at: At) -> bool {
        let at = at.map(f64::from);
        self.outlines().iter().all(|o| o.outside(at) > 0.0)
    }

    /// What stands in a region: the names of sets that lie within others, then its content.
    fn lines(&self, pen: &Sketch<'_>, mask: usize) -> Vec<Line> {
        let within = |at: &usize| mask & (1 << at) != 0 && self.name_place(*at).is_none();
        // Only in the innermost region of the set.
        let least = |at: &usize| {
            let own = self.places().filter(|(m, _)| m & (1 << at) != 0);
            own.map(|(m, _)| m).min_by_key(|m| m.count_ones()) == Some(mask)
        };
        let names = self.own_outlines().filter(|at| within(at) && least(at));
        let mut lines: Vec<Line> = names
            .map(|at| Line {
                words: self.full_name(at),
                style: Type::Strong,
                tone: Tone::Ink,
                entry: None,
            })
            .collect();
        let Some(content) = self.content(mask) else {
            return lines;
        };
        if let Some(value) = content.amount() {
            lines.push(Line {
                words: pen.number(value, decimals(value)),
                style: Type::Label,
                tone: Tone::Ink,
                entry: None,
            });
        }
        let entries = content.shown_entries().iter().enumerate();
        lines.extend(entries.map(|(at, entry)| Line {
            words: entry.clone(),
            style: Type::Small,
            tone: Tone::Ink,
            entry: Some((mask, at)),
        }));
        lines
    }

    /// The name of a region as sets are written: what it is in, without what it is not in.
    fn region_name(&self, mask: usize) -> String {
        let names = |inside: bool| {
            let own = (0..self.items().len()).filter(|at| (mask & (1 << at) != 0) == inside);
            own.map(|at| self.items()[at].name()).collect::<Vec<_>>()
        };
        let (within, without) = (names(true).join(" ∩ "), names(false));
        match without.as_slice() {
            [] => within,
            [one] => format!("{within} \\ {one}"),
            more => format!("{within} \\ ({})", more.join(" ∪ ")),
        }
    }

    /// The frame of what the sets are taken from, as left, top, width and height.
    fn frame(&self, pen: &mut Sketch<'_>, texts: &[Placed]) -> Option<[f32; 4]> {
        let name = self.frame_name()?;
        let around = |[l, t, r, b]: [f32; 4], [x, y, z, w]: [f32; 4]| {
            [l.min(x), t.min(y), r.max(z), b.max(w)]
        };
        let sets = self.bounds().map(|v| v as f32);
        let [l, t, r, b] = texts.iter().map(Placed::rect).fold(sets, around);
        let [wide, high] = pen.measure(name, Type::Strong);
        // Many lines about what is in no set make it higher.
        let rest = size(pen, &self.lines(pen, 0));
        let (top, bottom) = (t - FRAME - high, b + FRAME.max(rest[1]));
        let wide = (r - l).max(wide).max(rest[0]) + 2.0 * FRAME;
        let rect = [f32::midpoint(l, r) - wide / 2.0, top, wide, bottom - top];
        let mut paint = Paint::outline(Stroke::new(Tone::Quiet, Weight::Line));
        if self.is_marked(0) {
            paint.fill = Paint::clear(Tone::Series(0), MARKED).fill;
        }
        pen.rect(rect, pen.spacing().related, paint);
        Some(rect)
    }

    /// The name of the frame at its upper left, and what is in no set at its lower right.
    fn outside(
        &self,
        pen: &mut Sketch<'_>,
        [x, y, w, h]: [f32; 4],
        entries: &mut Vec<(usize, usize, [f32; 4])>,
    ) {
        let name = self.frame_name().unwrap_or_default().to_owned();
        let edge = pen.spacing().related + 4.0;
        let high = pen.measure(&name, Type::Strong)[1];
        let at = [x + edge, y + edge + high / 2.0];
        pen.text(at, Anchor::Start, &name, Type::Strong, Tone::Ink);
        let lines = self.lines(pen, 0);
        let [mut wide, mut tall] = size(pen, &lines);
        if lines.is_empty() {
            // The corner stands for what is in no set, so that something can go there.
            (wide, tall) = (edge, edge);
        }
        let at = [x + w - edge - wide / 2.0, y + h - edge - tall / 2.0];
        write(pen, at, &lines, entries);
        let sets: Vec<&str> = self.items().iter().map(super::SetItem::name).collect();
        let rect = [at[0] - wide / 2.0, at[1] - tall / 2.0, wide, tall];
        let title = format!("{name} \\ ({})", sets.join(" ∪ "));
        let id = Id::new("region/0");
        pen.part(&id, title, words(&lines), Area::Rect(rect));
        // Everywhere in the frame but in the sets is outside of them.
        pen.lands(&id, Area::Rect([x, y, w, h]));
    }

    /// Makes a part of each entry, which the user can drag into another region.
    fn entries(&self, pen: &mut Sketch<'_>, entries: Vec<(usize, usize, [f32; 4])>, framed: bool) {
        let masks = self.places().map(|(mask, _)| mask);
        let masks: Vec<usize> = masks.chain(framed.then_some(0)).collect();
        let regions = masks.iter().map(|mask| Id::new(format!("region/{mask}")));
        let regions: Arc<[Id]> = regions.collect();
        for (mask, n, rect) in entries {
            let Some(words) = self.content(mask).and_then(|c| c.shown_entries().get(n)) else {
                continue;
            };
            let Some(id) = self.entry_id(mask, n) else {
                continue;
            };
            let detail = match (mask, self.frame_name()) {
                (0, name) => name.unwrap_or_default().to_owned(),
                _ => self.region_name(mask),
            };
            pen.part(&id, words.clone(), detail, Area::Rect(rect));
            let own = masks.iter().position(|other| *other == mask);
            let own = own.map(|at| at..at + 1).into_iter().collect();
            pen.movable_onto_most(&id, &regions, own);
        }
    }
}
