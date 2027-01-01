//! The small picture of a drawing.

use rune::{Anim, Color, El, el, memo, text};
use rune_kit::Kit;

use crate::model::base::effort::Room;
use crate::model::canvas::{
    CanvasColor, Element, Form, Hue, Object, around, bounds, strokes, turned,
};
use crate::view::canvas::detail::Plain;
use crate::view::canvas::paint::{Colors, aligned};
use crate::view::canvas::writing::{Fonts, text_box};
use crate::view::render::{Placing, stroked};
use crate::view::tokens::{measures, text_roles};

/// The most elements of a picture: more cannot be told apart in it.
const ELEMENTS: usize = 300;
/// The least size of letters in a picture, in points. Smaller ones become a bar.
const LEGIBLE: f32 = 5.0;
/// The largest scale of a picture, so that a small drawing does not get thick lines.
const LARGEST: f32 = 1.0;
/// How wide a letter is and how high a bar, as shares of the size of the letters.
const LETTER: f32 = 0.5;
const BAR: f32 = 0.35;
/// How much of its color a bar has.
const QUIET: f32 = 0.6;

struct Picture {
    /// The left top corner of the drawing in the picture.
    at: [f32; 2],
    from: [f32; 2],
    scale: f32,
    colors: Colors,
    fonts: Fonts,
    line: f32,
    border: Color,
    room: Room,
}

impl Picture {
    fn place(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + (x - self.from[0]) * self.scale,
            self.at[1] + (y - self.from[1]) * self.scale,
        ]
    }

    /// A box that stands for what has no strokes.
    fn sheet(&self, element: &Element, fill: Option<Color>) -> El {
        let [x, y, w, h] = element.area;
        let [left, top] = self.place([x, y]);
        let sheet = el()
            .absolute(left, top)
            .size(w * self.scale, h * self.scale)
            .rotate(element.angle)
            .rotate_motion(Anim::INSTANT)
            .border(self.line, self.border);
        match fill {
            Some(fill) => sheet.fill(fill),
            None => sheet,
        }
    }

    fn element(&self, element: &Element, plain: &Plain) -> El {
        let mut all = el().absolute(0.0, 0.0);
        match &element.form {
            Form::Text(_) => {}
            Form::Frame(_) | Form::Image(_) => all = all.child(self.sheet(element, None)),
            Form::Object(object) => {
                let fill = element.look.fill.map(|fill| self.colors.area(fill));
                let fill = fill.or(match &**object {
                    Object::Note(_) => Some(self.colors.area(CanvasColor::Named(Hue::Yellow))),
                    _ => Some(self.colors.ground),
                });
                all = all.child(self.sheet(element, fill));
            }
            _ if plain.has(element) => {
                let inks = self.colors.inks(element);
                all = all.child(plain.draw(element, |at| self.place(at), self.scale, inks));
            }
            _ => {
                let placing = Placing {
                    scale: self.scale,
                    angle: element.angle,
                    middle: [element.area[2] / 2.0, element.area[3] / 2.0],
                };
                let (drawing, [dx, dy, ..]) =
                    stroked(&strokes(element), placing, self.colors.inks(element));
                let [x, y] = self.place([element.area[0], element.area[1]]);
                all = all.child(drawing.absolute(x + dx, y + dy));
            }
        }
        all.children(self.words(element))
            .opacity(element.look.opacity)
    }

    fn words(&self, element: &Element) -> Option<El> {
        let words = element.words().filter(|words| !words.text.is_empty())?;
        // As on the canvas itself.
        let short = match self.room.text(words.text.clone()) {
            shown if shown == words.text => None,
            shown => Some(element.with_text(shown)),
        };
        let element = short.as_ref().unwrap_or(element);
        let words = element.words()?;
        let ([x, y, w, h], wraps) = text_box(element, &self.fonts)?;
        let [ex, ey, ew, eh] = element.area;
        let middle = [ex + ew / 2.0, ey + eh / 2.0];
        let own = turned([x + w / 2.0, y + h / 2.0], middle, element.angle);
        let [mx, my] = self.place(own);
        let ink = self.colors.ink(element.look.ink);
        let turn = |part: El| part.rotate(element.angle).rotate_motion(Anim::INSTANT);
        if words.size * self.scale < LEGIBLE {
            let letters = words
                .text
                .chars()
                .take(200)
                .fold(0.0, |sum, _| sum + LETTER);
            let long = (letters * words.size).min(w) * self.scale;
            let high = words.size * BAR * self.scale;
            let bar = el()
                .absolute(mx - long / 2.0, my - high / 2.0)
                .size(long, high)
                .fill(ink.mix(self.colors.ground, 1.0 - QUIET));
            return Some(turn(bar));
        }
        let [w, h] = [w * self.scale + 1.0, h * self.scale + 1.0];
        let line = text(words.text.clone())
            .font(self.fonts.style(words, self.scale))
            .align(aligned(words.align))
            .color(ink);
        let line = if wraps { line.wrap() } else { line };
        let line = line.absolute(mx - w / 2.0, my - h / 2.0).size(w, h);
        Some(turn(line))
    }
}

/// Where all of a drawing lies.
fn whole(elements: &[Element]) -> [f32; 4] {
    let corners = elements.iter().flat_map(|element| {
        let [x, y, w, h] = bounds(element);
        [[x, y], [x + w, y + h]]
    });
    around(&corners.collect::<Vec<_>>())
}

/// The picture of a drawing in a box of this size, made again only with another version or in other
/// colors.
pub(super) fn picture(
    key: String,
    elements: &[Element],
    version: u64,
    size: [f32; 2],
    kit: &Kit,
) -> El {
    let colors = Colors::new(kit, None);
    let families = text_roles(kit).families;
    let fonts = Fonts {
        hand: colors.tokens.hand.unwrap_or(families.body),
        plain: families.body,
        code: families.code,
    };
    let hue = |c: &Color| [c.r, c.g, c.b, c.a].map(f32::to_bits);
    let tokens = &colors.tokens;
    let shades = tokens.ink.iter().chain(&tokens.area).chain(&tokens.hatch);
    let shades: Vec<_> = shades.chain([&colors.ground]).map(hue).collect();
    let version = (version, size.map(f32::to_bits), shades);
    let own = &elements[..elements.len().min(ELEMENTS)];
    let (line, border) = (measures(kit).shape.line, kit.c.border_strong);
    let drawn = memo(key, version, move || {
        let [x, y, w, h] = whole(own);
        // Half of a line stands outside of its edge.
        let room = size.map(|v| v - 4.0);
        let scale = (room[0] / w.max(1.0))
            .min(room[1] / h.max(1.0))
            .min(LARGEST);
        let picture = Picture {
            at: [(size[0] - w * scale) / 2.0, (size[1] - h * scale) / 2.0],
            from: [x, y],
            scale,
            colors,
            fonts,
            line,
            border,
            room: Room::new(),
        };
        let plain = Plain::among(own.iter(), scale);
        let drawn = own.iter().map(|element| picture.element(element, &plain));
        el().size(size[0], size[1]).children(drawn)
    });
    el().size(size[0], size[1])
        .clip_soft(0.0)
        .a11y_hidden()
        .child(drawn)
}
