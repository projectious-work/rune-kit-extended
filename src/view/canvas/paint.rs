//! The elements of a canvas on the screen.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Align, Anim, Color, El, SurfaceFit, TextStyle, el, memo, text};
use rune_kit::Kit;

use super::camera::Camera;
use super::detail::Plain;
use super::gesture::Doing;
use super::grip::ROOM;
use super::object::{self, ObjectLink, ObjectState, Setting, Stand};
use super::state::CanvasState;
use super::view::SlotView;
use super::writing::{Fonts, text_box};
use crate::model::base::Id;
use crate::model::base::effort::{Room, name as name_of};
use crate::model::canvas::{
    CanvasColor, Element, Form, Hue, Object, Stroke, TextAlign, Words, bounds, strokes, turned,
};
use crate::view::messages::{CanvasMessages, fill};
use crate::view::render::{Inks, Placing, stroked};
use crate::view::tokens::{CanvasTokens, blend, caption, contrast, exact, measures};

/// The least size of letters that are drawn, in points of the view.
const LEGIBLE: f32 = 2.5;
/// The least size of the name of a frame, in points of the view.
const READABLE: f32 = 7.0;
/// How many frames can make the name of another one smaller.
const FRAMES: usize = 500;
/// How much is left of an element that the eraser has touched.
const GOING: f32 = 0.25;
/// The room between a line and the letters of its label, as a share of their size.
const BESIDE: f32 = 0.3;
/// How much of its color an area has on a dark ground, where the color is not one of the theme.
const DIM: f32 = 0.35;

/// An element with its strokes and a number that no other drawing has.
type Drawn = (Rc<Element>, Rc<Vec<Stroke>>, u64);

/// The strokes of the elements that were drawn last, so that only changed ones are found again.
#[derive(Debug, Default)]
pub(super) struct Kept {
    all: HashMap<Id, Drawn>,
    version: u64,
}

impl Kept {
    fn strokes(&mut self, element: &Rc<Element>) -> (Rc<Vec<Stroke>>, u64) {
        if let Some((old, strokes, version)) = self.all.get(&element.id)
            && Rc::ptr_eq(old, element)
        {
            return (Rc::clone(strokes), *version);
        }
        self.version += 1;
        let drawn = Rc::new(strokes(element));
        let kept = (Rc::clone(element), Rc::clone(&drawn), self.version);
        self.all.insert(element.id.clone(), kept);
        (drawn, self.version)
    }

    /// Forgets elements that are gone, once there are many of them.
    fn tidy(&mut self, count: usize) {
        if self.all.len() > 2 * count + 64 {
            self.all.clear();
        }
    }
}

/// The colors of a drawing in this theme.
pub(super) struct Colors {
    pub(super) tokens: CanvasTokens,
    pub(super) ground: Color,
    dark: bool,
    text: Color,
}

impl Colors {
    pub(super) fn new(kit: &Kit, ground: Option<CanvasColor>) -> Colors {
        let tokens = kit.ext::<CanvasTokens>().into_owned();
        let mut colors = Colors {
            ground: tokens.ground,
            dark: kit.dark,
            text: blend(kit.c.text_base, tokens.ground),
            tokens,
        };
        if let Some(ground) = ground {
            colors.ground = match ground {
                CanvasColor::Named(Hue::Ink) => colors.tokens.ground,
                other => colors.area(other),
            };
        }
        colors
    }

    fn of(hue: Hue) -> usize {
        Hue::ALL.iter().position(|h| *h == hue).unwrap_or_default()
    }

    pub(super) fn ink(&self, color: CanvasColor) -> Color {
        match color {
            CanvasColor::Named(hue) => self.tokens.ink[Colors::of(hue)],
            // A color from elsewhere moves towards that of text until it can be seen on this ground.
            CanvasColor::Rgb(own) => {
                let own = exact(own);
                (0..=10u8)
                    .map(|step| own.mix(self.text, f32::from(step) / 10.0))
                    .find(|color| contrast(*color, self.ground) >= 2.0)
                    .unwrap_or(self.text)
            }
        }
    }

    pub(super) fn area(&self, color: CanvasColor) -> Color {
        match color {
            CanvasColor::Named(hue) => self.tokens.area[Colors::of(hue)],
            CanvasColor::Rgb(own) => {
                let own = exact(own);
                if self.dark {
                    self.tokens.ground.mix(own, DIM)
                } else {
                    own
                }
            }
        }
    }

    fn hatch(&self, color: CanvasColor) -> Color {
        match color {
            CanvasColor::Named(hue) => self.tokens.hatch[Colors::of(hue)],
            CanvasColor::Rgb(_) => self.ink(color),
        }
    }

    pub(super) fn inks(&self, element: &Element) -> Inks {
        let look = element.look;
        let fill = look.fill.unwrap_or_default();
        Inks {
            line: self.ink(look.ink),
            area: self.area(fill),
            hatch: self.hatch(fill),
        }
    }
}

/// What an element is, and its text if it has one.
pub(super) fn kind_and_text<'a>(
    element: &Element,
    messages: &'a CanvasMessages,
) -> (&'a String, Option<String>) {
    let (kind, own) = match &element.form {
        Form::Rectangle => (&messages.rectangle, None),
        Form::Diamond => (&messages.diamond, None),
        Form::Ellipse => (&messages.ellipse, None),
        Form::Shape(_) => (&messages.shape, None),
        Form::Line(line)
            if line
                .heads
                .iter()
                .any(|h| *h != crate::model::canvas::Head::None) =>
        {
            (&messages.arrow, None)
        }
        Form::Line(_) => (&messages.line, None),
        Form::Pen(_) => (&messages.pen, None),
        Form::Text(_) => (&messages.text, None),
        Form::Image(_) => (&messages.image, None),
        Form::Frame(name) => (&messages.frame, Some(name.clone())),
        Form::Object(object) => match &**object {
            Object::Note(note) => (&messages.note, Some(note.text.clone())),
            Object::Card(card) => (&messages.card, Some(card.title.clone())),
            Object::Table(_) => (&messages.table, None),
            Object::Records(records) => (&messages.records, Some(records.title.clone())),
            Object::Mind(mind) => (&messages.mind, Some(mind.root.text.clone())),
            Object::Slot(slot) => (&messages.slot, Some(slot.name.clone())),
        },
    };
    (
        kind,
        own.or_else(|| element.words().map(|words| words.text.clone())),
    )
}

/// What an element is called.
pub(super) fn named(element: &Element, messages: &CanvasMessages) -> String {
    let (kind, own) = kind_and_text(element, messages);
    match own.filter(|own| !own.trim().is_empty()) {
        Some(own) => fill(&messages.named, &[("kind", kind), ("text", &own)]),
        None => kind.clone(),
    }
}

/// What draws elements.
pub(super) struct Painter<'a, S> {
    pub(super) state: &'a CanvasState,
    pub(super) kit: &'a Kit,
    pub(super) messages: &'a CanvasMessages,
    pub(super) fonts: Fonts,
    pub(super) colors: Colors,
    pub(super) camera: Camera,
    pub(super) key: &'a str,
    pub(super) link: ObjectLink<S>,
    pub(super) slot: Option<&'a SlotView<S>>,
    pub(super) host: &'a S,
    pub(super) idle: ObjectState,
    pub(super) today: Option<i64>,
    /// Whether it draws a slide: without what the user is doing, and without the edges of frames.
    pub(super) still: bool,
    /// Where the frames are, for the room that their names have.
    pub(super) frames: Vec<[f32; 4]>,
    /// What the texts in view may cost together.
    pub(super) room: Room,
}

/// Where the frames of a state are.
pub(super) fn frames(state: &CanvasState) -> Vec<[f32; 4]> {
    let frames = state.canvas.elements();
    let frames = frames.filter(|e| matches!(e.form, Form::Frame(_)));
    frames.map(bounds).take(FRAMES).collect()
}

impl<S: 'static> Painter<'_, S> {
    /// The elements that show in a view of this size.
    pub(super) fn elements(&self, view: [f32; 2]) -> Vec<El> {
        self.state
            .kept
            .borrow_mut()
            .tidy(self.state.canvas.elements().len());
        let shown = self.camera.shown(view);
        let above = self.above();
        let below = self.state.seen(shown).filter(|e| above != Some(&e.id));
        let below: Vec<_> = below.collect();
        let plain = Plain::among(below.iter().map(|e| &***e), self.camera.scale);
        below.iter().map(|e| self.element(e, &plain)).collect()
    }

    /// The list whose panel is open. It is drawn above everything, so that nothing covers the panel.
    fn above(&self) -> Option<&Id> {
        let live = self.state.live.as_ref().filter(|_| !self.still);
        live.filter(|_| object::is_open(&self.state.inner.records))
    }

    /// The element for [`Self::above`].
    pub(super) fn raised(&self) -> Option<El> {
        let above = self.above()?;
        let mut all = self.state.canvas.shared().iter();
        Some(self.element(all.find(|e| e.id == *above)?, &Plain::default()))
    }

    /// What the pointer holds as cards of a list.
    pub(super) fn floating(&self) -> Option<El> {
        let landing = self.state.landing.as_ref().filter(|_| !self.still)?;
        let Form::Object(object) = &self.state.canvas.get(&landing.looks)?.form else {
            return None;
        };
        let Object::Records(list) = &**object else {
            return None;
        };
        let [x, y, w, h] = landing.area;
        let [left, top] = self.camera.place([x, y]);
        let cards = object::floating(list, &landing.records, self.kit, [w, h]);
        let scale = self.camera.scale;
        Some(
            el().absolute(left, top).size(w * scale, h * scale).child(
                cards
                    .absolute(0.0, 0.0)
                    .origin(0.0, 0.0)
                    .scale(scale)
                    .scale_motion(Anim::INSTANT),
            ),
        )
    }

    /// What assistive technology says of an element.
    fn told(&self, element: &Element) -> String {
        let mut words = vec![self.state.called(element, self.messages)];
        if !self.state.hides(element)
            && let Form::Object(object) = &element.form
        {
            words.extend(object::told(object, self.kit));
        }
        words.join(", ")
    }

    /// A shape of which very many are in view: one box that also says what it is.
    fn plain_shape(&self, element: &Element, plain: &Plain) -> Option<El> {
        let words = element.words().is_some_and(|words| !words.text.is_empty());
        let line = matches!(element.form, Form::Line(_) | Form::Pen(_));
        let gone = matches!(&self.state.doing, Some(Doing::Erase { gone, .. }) if gone.contains(&element.id));
        if words || line || gone || !plain.has(element) {
            return None;
        }
        let place = |at| self.camera.place(at);
        let inks = self.colors.inks(element);
        let drawn = plain.draw(element, place, self.camera.scale, inks);
        let mut drawn = drawn
            .key(format!("{}/element/{}", self.key, element.id.key_part()))
            .role("img")
            .label(self.told(element));
        if !self.still
            && let Some(who) = self.state.said_at(&element.id, &self.kit.ext())
        {
            drawn = drawn.description(who);
        }
        Some(if element.look.opacity < 1.0 {
            drawn.opacity(element.look.opacity)
        } else {
            drawn
        })
    }

    fn element(&self, element: &Rc<Element>, plain: &Plain) -> El {
        if let Some(drawn) = self.plain_shape(element, plain) {
            return drawn;
        }
        let [x, y, w, h] = bounds(element);
        let [left, top] = self.camera.place([x, y]);
        // Assistive technology learns where the element is; what draws it says nothing itself.
        let mut said = el()
            .key(format!("{}/element/{}", self.key, element.id.key_part()))
            .role("img")
            .label(self.told(element))
            .absolute(left, top)
            .size(w * self.camera.scale, h * self.camera.scale);
        if !self.still
            && let Some(who) = self.state.said_at(&element.id, &self.kit.ext())
        {
            said = said.description(who);
        }
        let mut parts = vec![said];
        let place = self.camera.place([element.area[0], element.area[1]]);
        match &element.form {
            Form::Frame(_) if self.still => {}
            Form::Frame(name) => parts.extend(self.frame(element, name)),
            Form::Image(id) => parts.push(self.image(element, id)),
            Form::Object(object) => parts.push(self.object(element, object)),
            Form::Text(_) => {}
            _ if plain.has(element) => {
                let place = |at| self.camera.place(at);
                let inks = self.colors.inks(element);
                parts.push(
                    plain
                        .draw(element, place, self.camera.scale, inks)
                        .a11y_hidden(),
                );
            }
            _ => parts.push(self.strokes(element, place)),
        }
        let writes = self.state.writing.as_ref().filter(|_| !self.still);
        if !writes.is_some_and(|writing| writing.id == element.id) {
            parts.extend(self.words(element));
        }
        let gone = matches!(&self.state.doing, Some(Doing::Erase { gone, .. }) if gone.contains(&element.id));
        let opacity = element.look.opacity * if gone { GOING } else { 1.0 };
        let all = el()
            .key(format!("{}/drawn/{}", self.key, element.id.key_part()))
            .absolute(0.0, 0.0)
            .children(parts);
        if opacity < 1.0 {
            all.opacity(opacity)
        } else {
            all
        }
    }

    fn strokes(&self, element: &Rc<Element>, [x, y]: [f32; 2]) -> El {
        let (strokes, version) = self.state.kept.borrow_mut().strokes(element);
        let inks = self.colors.inks(element);
        let placing = Placing {
            scale: self.camera.scale,
            angle: element.angle,
            middle: [element.area[2] / 2.0, element.area[3] / 2.0],
        };
        let hue = |c: Color| [c.r, c.g, c.b, c.a].map(f32::to_bits);
        let colors = [hue(inks.line), hue(inks.area), hue(inks.hatch)];
        let version = (version, placing.scale.to_bits(), colors);
        let key = format!("{}/strokes/{}", self.key, element.id.key_part());
        let drawn = memo(key, version, move || {
            let (drawing, [left, top, ..]) = stroked(&strokes, placing, inks);
            el().child(drawing.absolute(left, top))
        });
        el().absolute(x, y).child(drawn)
    }

    /// The text of an element, turned with it.
    fn words(&self, element: &Element) -> Option<El> {
        let words = element.words()?;
        let scale = self.camera.scale;
        if words.size * scale < LEGIBLE || words.text.is_empty() {
            return None;
        }
        // A text that is too much work with the others in view ends early.
        let short = match self.room.text(words.text.clone()) {
            shown if shown == words.text => None,
            shown => Some(element.with_text(shown)),
        };
        let element = short.as_ref().unwrap_or(element);
        let words = element.words()?;
        let (area, wraps) = text_box(element, &self.fonts)?;
        let ink = self.colors.ink(element.look.ink);
        let written = self.written(words, area, element, wraps).color(ink);
        // What lies under the label of a line must not cross its letters.
        Some(if matches!(element.form, Form::Line(_)) {
            let room = BESIDE * words.size * scale;
            let [x, y, w, h] = self.placed(area, element);
            el().absolute(x - room, y)
                .size(w + 2.0 * room, h)
                .rotate(element.angle)
                .rotate_motion(Anim::INSTANT)
                .fill(self.colors.ground)
                .child(written.absolute(room, 0.0).rotate(0.0))
        } else {
            written
        })
    }

    fn written(&self, words: &Words, area: [f32; 4], element: &Element, wraps: bool) -> El {
        let [x, y, w, h] = self.placed(area, element);
        let align = aligned(words.align);
        let line = text(words.text.clone())
            .font(self.fonts.style(words, self.camera.scale))
            .align(align);
        let line = if wraps { line.wrap() } else { line };
        line.absolute(x, y)
            // Letters of another size are not wider in exactly the same way.
            .size(w + 1.0, h + 1.0)
            .rotate(element.angle)
            .rotate_motion(Anim::INSTANT)
            .a11y_hidden()
    }

    /// A box inside an element in the view. It turns about its own middle afterwards.
    pub(super) fn placed(&self, [x, y, w, h]: [f32; 4], element: &Element) -> [f32; 4] {
        let [ex, ey, ew, eh] = element.area;
        let around = [ex + ew / 2.0, ey + eh / 2.0];
        let middle = turned([x + w / 2.0, y + h / 2.0], around, element.angle);
        let [mx, my] = self.camera.place(middle);
        let [w, h] = [w * self.camera.scale, h * self.camera.scale];
        [mx - w / 2.0, my - h / 2.0, w, h]
    }

    fn image(&self, element: &Element, id: &Id) -> El {
        let [x, y, w, h] = self.placed(element.area, element);
        let place = el()
            .absolute(x, y)
            .size(w, h)
            .rotate(element.angle)
            .rotate_motion(Anim::INSTANT);
        match self.state.pixels.get(id) {
            Some(pixels) => place.pixels_fit(pixels, SurfaceFit::Fill),
            None => place
                .fill(self.kit.c.layer_01)
                .border(measures(self.kit).shape.line, self.kit.c.border_base),
        }
    }

    fn frame(&self, element: &Element, name: &str) -> [El; 2] {
        let [x, y, w, h] = self.placed(element.area, element);
        let layout = measures(self.kit);
        let style = caption(self.kit);
        // The frame around what is chosen passes below the name.
        let high = style.line_px() + ROOM + layout.shape.line;
        // Seen from far away, frames stand closer than the name is high: it gets smaller there.
        let free = self.free_above(element, high);
        let part = (free / high).min(1.0);
        let style = TextStyle {
            size: style.size * part,
            line_height: style.line_px() * part,
            ..style
        };
        let name = if style.size < READABLE { "" } else { name };
        let high = high * part;
        let key = format!("{}/frame/{}", self.key, element.id.key_part());
        [
            el().key(format!("{key}/edge"))
                .absolute(x, y)
                .size(w, h)
                .radius(layout.shape.small)
                .border(layout.shape.line, self.kit.c.border_strong),
            text(name_of(name))
                .key(format!("{key}/name"))
                .font(style)
                .color(self.kit.c.text_muted)
                .absolute(x, y - high)
                .w(w.max(layout.size.touch))
                .truncate()
                .a11y_hidden(),
        ]
    }

    /// How many points of the view are free above a frame, up to the next edge of another one, at most
    /// `most`.
    fn free_above(&self, element: &Element, most: f32) -> f32 {
        let scale = self.camera.scale;
        let [x, y, w, _] = element.area;
        let beside = self.frames.iter();
        let beside = beside.filter(|[ox, _, ow, _]| *ox < x + w && ox + ow > x);
        // The lower edge of a frame above, or the upper one of a frame around.
        let edges = beside.filter_map(|[_, oy, _, oh]| {
            let low = oy + oh;
            if low <= y {
                Some(low)
            } else {
                (*oy < y).then_some(*oy)
            }
        });
        edges.map(|edge| (y - edge) * scale).fold(most, f32::min)
    }

    fn object(&self, element: &Element, object: &Object) -> El {
        let [x, y, w, h] = self.placed(element.area, element);
        let size = [element.area[2], element.area[3]];
        let live = !self.still && self.state.live.as_ref() == Some(&element.id);
        let key = format!("{}/object/{}", self.key, element.id.key_part());
        let landing = self.state.landing.as_ref().filter(|_| !self.still);
        let landing = landing.and_then(|landing| landing.target.as_ref());
        let landing = landing.filter(|(list, _)| *list == element.id);
        let landing = landing.map(|(_, records)| records.as_slice());
        let setting = Setting {
            key: &key,
            kit: self.kit,
            look: element.look,
            size,
            scale: self.camera.scale,
            shown: (element.angle == 0.0).then(|| {
                let [x, y, w, h] = self.camera.shown(self.state.view.get());
                [x - element.area[0], y - element.area[1], w, h]
            }),
            live,
            today: self.today,
            landing: landing.unwrap_or_default(),
            state: if live { &self.state.inner } else { &self.idle },
        };
        setting.state.stand.set(Stand {
            at: [x, y],
            zoom: self.camera.scale,
            view: self.state.view.get(),
        });
        let hidden = self.state.hides(element);
        let own = hidden.then(|| object::veiled(object, &setting)).flatten();
        let own = own.or_else(|| object::view(object, &setting, &self.link));
        let own = own.or_else(|| match object {
            Object::Slot(slot) => {
                let build = self.slot?;
                Some(build(self.host, slot, size, self.kit))
            }
            _ => None,
        });
        let own = own.unwrap_or_else(|| {
            let layout = measures(self.kit);
            el().size(size[0], size[1])
                .radius(layout.shape.panel)
                .fill(self.kit.c.layer_01)
                .border(layout.shape.line, self.kit.c.border_base)
        });
        let own = if live { own } else { own.inert() };
        el().absolute(x, y)
            .size(w, h)
            .rotate(element.angle)
            .rotate_motion(Anim::INSTANT)
            .child(
                own.absolute(0.0, 0.0)
                    .origin(0.0, 0.0)
                    .scale(self.camera.scale)
                    .scale_motion(Anim::INSTANT),
            )
    }
}

pub(super) fn aligned(align: TextAlign) -> Align {
    match align {
        TextAlign::Left => Align::Start,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::End,
    }
}
