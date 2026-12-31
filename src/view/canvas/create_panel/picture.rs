//! The small pictures of what a panel offers.

use rune::{Color, El, el, memo};
use rune_kit::Kit;

use super::item::CreateItem;
use crate::model::base::Id;
use crate::model::canvas::{
    CanvasColor, Element, Form, Hand, Hatch, Head, Hue, Look, Object, Record, Records, Stroke,
    TemplateWords, around, bounds, strokes,
};
use crate::view::canvas::paint::Colors;
use crate::view::render::{Over, over};
use crate::view::tokens::measures;

/// How wide a letter is and how high a line of text, as shares of the size of the letters.
const LETTER: f32 = 0.5;
const LINE: f32 = 0.35;
/// How much of its color a line of text has in a picture.
const QUIET: f32 = 0.6;
/// The room between the parts of a board, the height of its heads with that of its title, and the most
/// height of a card, in points of the drawing.
const BOARD_GAP: f32 = 16.0;
const BOARD_HEAD: f32 = 90.0;
const BOARD_CARD: f32 = 110.0;

/// An element without a hand.
fn plain(mut element: Element, fill: Option<Hue>) -> Element {
    element.look = Look {
        fill: fill.map(CanvasColor::Named),
        hatch: Hatch::Solid,
        hand: Hand::Ruler,
        round: false,
        ..element.look
    };
    element
}

fn boxes(all: &[([f32; 4], Option<Hue>)]) -> Vec<Element> {
    let one = |(at, (area, fill)): (usize, &([f32; 4], Option<Hue>))| {
        let id = Id::new(format!("box-{at}"));
        plain(Element::new(id, Form::Rectangle, *area), *fill)
    };
    all.iter().enumerate().map(one).collect()
}

fn mind() -> Vec<Element> {
    let ends = [[0.0, 0.0], [0.0, 68.0], [120.0, 0.0], [120.0, 68.0]];
    let line = |[x, y]: [f32; 2]| {
        let way = [[75.0, 45.0], [x + 15.0, y + 11.0]];
        plain(Element::line(Id::new("line"), &way, [Head::None; 2]), None)
    };
    let topic = |area, fill| {
        plain(
            Element::new(Id::new("topic"), Form::Ellipse, area),
            Some(fill),
        )
    };
    let mut out: Vec<Element> = ends.into_iter().map(line).collect();
    out.push(topic([47.0, 28.0, 56.0, 34.0], Hue::Blue));
    out.extend(ends.map(|[x, y]| topic([x, y, 30.0, 22.0], Hue::Green)));
    out
}

/// What stands for a thing in its tile: elements in a small drawing.
fn sketch(item: CreateItem, words: &TemplateWords) -> Vec<Element> {
    let (ink, blue) = (Some(Hue::Ink), Some(Hue::Blue));
    match item {
        CreateItem::Template(template) => {
            let drawing = template.canvas(words).unwrap_or_default();
            drawing.elements().cloned().collect()
        }
        CreateItem::Note => boxes(&[([0.0, 0.0, 90.0, 90.0], Some(Hue::Yellow))]),
        CreateItem::Card => boxes(&[
            ([0.0, 0.0, 140.0, 90.0], None),
            ([15.0, 18.0, 90.0, 14.0], ink),
            ([15.0, 48.0, 60.0, 14.0], ink),
        ]),
        CreateItem::Table => boxes(&[
            ([0.0, 0.0, 150.0, 30.0], blue),
            ([0.0, 0.0, 150.0, 90.0], None),
            ([0.0, 30.0, 150.0, 30.0], None),
            ([50.0, 0.0, 50.0, 90.0], None),
        ]),
        CreateItem::Board => boxes(&[
            ([0.0, 0.0, 44.0, 90.0], None),
            ([53.0, 0.0, 44.0, 90.0], None),
            ([106.0, 0.0, 44.0, 90.0], None),
            ([8.0, 9.0, 28.0, 20.0], blue),
            ([8.0, 38.0, 28.0, 20.0], blue),
            ([61.0, 9.0, 28.0, 20.0], blue),
        ]),
        CreateItem::Timeline => boxes(&[
            ([0.0, 0.0, 70.0, 22.0], blue),
            ([40.0, 34.0, 70.0, 22.0], blue),
            ([80.0, 68.0, 70.0, 22.0], blue),
        ]),
        CreateItem::Mind => mind(),
        shape => shape
            .shape()
            .map(|(form, [w, h])| {
                let element = Element::new(Id::new("shape"), form, [0.0, 0.0, w, h]);
                plain(element, None)
            })
            .into_iter()
            .collect(),
    }
}

/// Where a drawing lies in a tile, and what draws it.
struct Frame<'a> {
    from: [f32; 2],
    to: [f32; 2],
    scale: [f32; 2],
    line: f32,
    words: &'a TemplateWords,
    colors: &'a Colors,
}

impl Frame<'_> {
    fn place(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            self.to[0] + (x - self.from[0]) * self.scale[0],
            self.to[1] + (y - self.from[1]) * self.scale[1],
        ]
    }

    fn corners(&self, [x, y, w, h]: [f32; 4]) -> Vec<[f32; 2]> {
        let corners = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        corners.map(|at| self.place(at)).into()
    }

    fn draw(&self, element: &Element, out: &mut Vec<Over>) {
        let ink = self.colors.ink(element.look.ink);
        let fill = element.look.fill.map(|fill| self.colors.area(fill));
        let ground = self.colors.ground;
        match &element.form {
            Form::Text(_) => {}
            Form::Frame(_) => out.push(Over::Area(self.corners(element.area), ground)),
            Form::Object(object) => {
                if let Object::Records(list) = &**object {
                    self.board(list, element.area, out);
                    return;
                }
                let kind = match &**object {
                    Object::Table(_) => CreateItem::Table,
                    Object::Mind(_) => CreateItem::Mind,
                    _ => {
                        let corners = self.corners(element.area);
                        out.push(Over::Area(corners, fill.unwrap_or(ground)));
                        return;
                    }
                };
                self.inner(kind, element.area, out);
            }
            _ => self.strokes(element, ink, fill.unwrap_or(ground), out),
        }
        self.words(element, ink.mix(ground, 1.0 - QUIET), out);
    }

    /// The columns of a list with a card for each of its entries.
    fn board(&self, list: &Records, area: [f32; 4], out: &mut Vec<Over>) {
        let Some(field) = list.column_field() else {
            self.inner(CreateItem::Board, area, out);
            return;
        };
        let columns = list.groups_by(field);
        let lanes = list.section_field();
        let groups = lanes.map_or_else(Vec::new, |field| list.groups_by(field));
        let lines = groups.len().max(1);
        let gap = BOARD_GAP;
        let wide = (area[2] - gap) / columns.len() as f32 - gap;
        let high = (area[3] - BOARD_HEAD) / lines as f32 - gap;
        for (column, group) in columns.iter().enumerate() {
            let x = area[0] + gap + column as f32 * (wide + gap);
            let color = CanvasColor::Named(group.color.unwrap_or(Hue::Gray));
            let head = [x, area[1] + gap, wide, BOARD_HEAD - 2.0 * gap];
            out.push(Over::Area(self.corners(head), self.colors.ink(color)));
            for line in 0..lines {
                let y = area[1] + BOARD_HEAD + line as f32 * (high + gap);
                let ground = self.colors.area(CanvasColor::Named(Hue::Ink));
                out.push(Over::Area(self.corners([x, y, wide, high]), ground));
                let here = |record: &&Record| {
                    let lane = lanes.zip(groups.get(line));
                    list.belongs(record, field, group)
                        && lane.is_none_or(|(field, group)| list.belongs(record, field, group))
                };
                let card = (high - gap).min(BOARD_CARD) - gap;
                let most = ((high - gap) / (card + gap)).floor().max(1.0) as usize;
                for at in 0..list.records().iter().filter(here).count().min(most) {
                    let y = y + gap + at as f32 * (card + gap);
                    let place = [x + gap, y, wide - 2.0 * gap, card];
                    out.push(Over::Area(self.corners(place), self.colors.area(color)));
                }
            }
        }
    }

    /// The picture of an object that stands in a drawing, over all of its box.
    fn inner(&self, kind: CreateItem, area: [f32; 4], out: &mut Vec<Over>) {
        let parts = sketch(kind, self.words);
        let own = whole(&parts);
        let frame = Frame {
            from: [own[0], own[1]],
            to: self.place([area[0], area[1]]),
            scale: [
                area[2] / own[2] * self.scale[0],
                area[3] / own[3] * self.scale[1],
            ],
            ..*self
        };
        for part in &parts {
            frame.draw(part, out);
        }
    }

    fn strokes(&self, element: &Element, ink: Color, fill: Color, out: &mut Vec<Over>) {
        let [x, y, ..] = element.area;
        let placed = |points: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
            let points = points.into_iter().map(|p| [x + p[0], y + p[1]]);
            points.map(|at| self.place(at)).collect()
        };
        for stroke in strokes(element) {
            match stroke {
                Stroke::Line { points, .. } => {
                    out.push(Over::Line(placed(points), false, self.line, ink));
                }
                Stroke::Area { points, .. } => out.push(Over::Area(placed(points), fill)),
            }
        }
    }

    /// A bar for each text: the letters themselves would be too small to read.
    fn words(&self, element: &Element, color: Color, out: &mut Vec<Over>) {
        let Some(words) = element.words().filter(|w| !w.text.is_empty()) else {
            return;
        };
        if matches!(element.form, Form::Line(_)) {
            return;
        }
        let [x, y, w, h] = element.area;
        let long = (words.text.chars().count() as f32 * words.size * LETTER).min(w * 0.7);
        let high = words.size * LINE;
        let left = if words.align == crate::model::canvas::TextAlign::Left {
            x
        } else {
            x + (w - long) / 2.0
        };
        let bar = [left, y + (h - high) / 2.0, long, high];
        out.push(Over::Area(self.corners(bar), color));
    }
}

fn whole(elements: &[Element]) -> [f32; 4] {
    let corners = elements.iter().flat_map(|element| {
        let [x, y, w, h] = bounds(element);
        [[x, y], [x + w, y + h]]
    });
    around(&corners.collect::<Vec<_>>())
}

/// The picture of a thing in a box of this size, made again only with other colors or words.
pub(super) fn picture(
    key: &str,
    item: CreateItem,
    size: [f32; 2],
    kit: &Kit,
    words: &TemplateWords,
) -> El {
    let colors = Colors::new(kit, None);
    let layout = measures(kit);
    let strong = layout.shape.line * 1.5;
    let line = if matches!(item, CreateItem::Template(_)) {
        layout.shape.line
    } else {
        strong
    };
    let hue = |c: Color| [c.r, c.g, c.b, c.a].map(f32::to_bits);
    let shades: Vec<_> = Hue::ALL
        .into_iter()
        .flat_map(|h| {
            let color = CanvasColor::Named(h);
            [hue(colors.ink(color)), hue(colors.area(color))]
        })
        .chain([hue(colors.ground)])
        .collect();
    // The words of the host only matter where a template shows them.
    let texts = matches!(item, CreateItem::Template(_)).then(|| format!("{words:?}"));
    let version = (item, size.map(f32::to_bits), line.to_bits(), shades, texts);
    let key = format!("{key}/picture");
    let own = words.clone();
    let drawn = memo(key.clone(), version, move || {
        let parts = sketch(item, &own);
        let [x, y, w, h] = whole(&parts);
        // Half of a line stands outside of its edge.
        let room = size.map(|v| v - 2.0 * line);
        let scale = (room[0] / w.max(1.0)).min(room[1] / h.max(1.0));
        let frame = Frame {
            from: [x, y],
            to: [(size[0] - w * scale) / 2.0, (size[1] - h * scale) / 2.0],
            scale: [scale; 2],
            line,
            words: &own,
            colors: &colors,
        };
        let mut all = Vec::new();
        for part in &parts {
            frame.draw(part, &mut all);
        }
        el().size(size[0], size[1])
            .child(over(format!("{key}/lines"), all))
    });
    el().size(size[0], size[1]).child(drawn)
}
