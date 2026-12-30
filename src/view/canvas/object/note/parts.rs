//! What notes and cards share: their colors, tags, signs and fields.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{Align, Color, El, Icon, Key, KeyEvent, TextEdit, TextStyle, Tx, TxHandler, el, icon};
use rune::{row, text, text_input};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit};

use super::super::{ObjectLink, ObjectState};
use crate::model::base::effort::brief;
use crate::model::canvas::{CanvasColor, Hue, Look, Tag};
use crate::view::canvas::paint::Colors;
use crate::view::messages::{CanvasNoteMessages, fill};
use crate::view::render::written_size;
use crate::view::tokens::{Design, Measures, caption, contrast, measures};

/// The least contrast of letters.
const READABLE: f32 = 4.5;
/// The height of a line of text, as a share of the size of the letters.
pub(in crate::view::canvas) const LINE: f32 = 1.25;

/// A place in a note or a card where one can write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::view) enum Spot {
    Title,
    Text,
    Person,
    Due,
    Tag,
    Task(usize),
}

impl Spot {
    pub(in crate::view::canvas) fn key(self, object: &str) -> String {
        match self {
            Spot::Title => format!("{object}/title"),
            Spot::Text => format!("{object}/text"),
            Spot::Person => format!("{object}/person"),
            Spot::Due => format!("{object}/due"),
            Spot::Tag => format!("{object}/tag"),
            Spot::Task(at) => format!("{object}/task/{at}"),
        }
    }
}

/// What was typed and is not part of the object yet.
#[derive(Debug, Default)]
pub(in crate::view) struct Fields {
    edits: HashMap<Spot, TextEdit>,
    /// Whether the first field has had the focus.
    begun: bool,
}

impl Fields {
    /// What a field holds, if the user has been in it.
    pub(in crate::view::canvas) fn text(&self, spot: Spot) -> Option<&str> {
        self.edits.get(&spot).map(|edit| edit.text.as_str())
    }

    fn edit(&mut self, spot: Spot, text: &str) -> &mut TextEdit {
        self.edits
            .entry(spot)
            .or_insert_with(|| TextEdit::new(text))
    }

    /// Forgets the fields that stand for something else after a change of the object. That for a new
    /// tag is empty then, and keeps the focus.
    pub(in crate::view::canvas) fn settle(&mut self) {
        self.edits.retain(|spot, _| !matches!(spot, Spot::Task(_)));
        if let Some(edit) = self.edits.get_mut(&Spot::Tag) {
            edit.replace_text(String::new());
        }
    }

    /// The tags with the one that was typed last, if it is a new one.
    pub(in crate::view::canvas) fn tagged(&self, tags: &mut Vec<Tag>) {
        let name = self.text(Spot::Tag).unwrap_or_default().trim();
        if !name.is_empty() && tags.iter().all(|tag| tag.name != name) {
            tags.push(Tag::named(name));
        }
    }
}

/// The colors and measures that an object is drawn with.
pub(in crate::view::canvas) struct Face<'a> {
    pub(in crate::view::canvas) kit: &'a Kit,
    pub(in crate::view::canvas) layout: Measures,
    pub(in crate::view::canvas) colors: Colors,
    /// The ground of the object.
    pub(in crate::view::canvas) area: Color,
    /// Its letters.
    pub(in crate::view::canvas) ink: Color,
    /// Letters that matter less.
    pub(in crate::view::canvas) quiet: Color,
}

/// The color, moved towards black or white until letters in it can be read on this ground.
fn readable(ink: Color, area: Color) -> Color {
    let ends = [Color::srgb(0), Color::srgb(0x00ff_ffff)];
    let [dark, light] = ends.map(|end| contrast(end, area));
    let end = ends[usize::from(light > dark)];
    (0..=10_u8)
        .map(|step| ink.mix(end, f32::from(step) / 10.0))
        .find(|color| contrast(*color, area) >= READABLE)
        .unwrap_or(end)
}

impl<'a> Face<'a> {
    /// The face on an area of the color `fill`, or on the ground of the theme for things above it.
    pub(in crate::view::canvas) fn new(
        kit: &'a Kit,
        look: Look,
        fill: Option<CanvasColor>,
    ) -> Face<'a> {
        let colors = Colors::new(kit, None);
        let area = fill.map_or(kit.ext::<Design>().level[1].surface, |fill| {
            colors.area(fill)
        });
        let area = crate::view::tokens::blend(area, colors.ground);
        let ink = readable(colors.ink(look.ink), area);
        let quiet = crate::view::tokens::blend(kit.c.text_muted, area);
        Face {
            kit,
            layout: measures(kit),
            area,
            ink,
            quiet: readable(quiet, area),
            colors,
        }
    }

    /// One of the named colors, for letters on the object.
    pub(in crate::view::canvas) fn named(&self, hue: Hue) -> Color {
        readable(self.colors.ink(CanvasColor::Named(hue)), self.area)
    }

    /// Letters that say that something is wrong.
    pub(in crate::view::canvas) fn danger(&self) -> Color {
        readable(self.kit.c.danger.fg, self.area)
    }

    /// The ground of what stands on the object, such as a tag.
    fn plate(&self) -> Color {
        self.colors.ground
    }

    /// The height of a tag, a reaction or a fact.
    pub(in crate::view::canvas) fn chip(&self) -> f32 {
        let high = caption(self.kit).line_px() + 2.0 * self.layout.space.hairline;
        high.max(self.layout.target)
    }

    /// The width of a chip with this text, and beside it things this wide.
    pub(in crate::view::canvas) fn chip_wide(&self, words: &str, more: f32) -> f32 {
        let [wide, _] = written_size(&brief(words.to_owned()), caption(self.kit), None);
        wide + 1.0 + 2.0 * self.layout.space.related + more
    }

    /// How high chips of these widths stand in rows of this width.
    pub(in crate::view::canvas) fn rows(&self, chips: &[f32], wide: f32) -> f32 {
        let gap = self.layout.space.control;
        let (mut rows, mut used) = (0_u8, f32::INFINITY);
        for chip in chips {
            let chip = chip.min(wide);
            if used + gap + chip > wide {
                rows = rows.saturating_add(1);
                used = chip;
            } else {
                used += gap + chip;
            }
        }
        let rows = f32::from(rows);
        (rows * (self.chip() + gap) - gap).max(0.0)
    }

    /// The height that the tags need.
    pub(in crate::view::canvas) fn tags_high(&self, tags: &[Tag], wide: f32) -> f32 {
        let chips = tags.iter().map(|tag| self.chip_wide(&tag.name, 0.0));
        self.rows(&chips.collect::<Vec<_>>(), wide)
    }

    /// The height that the tags need while they are written, with their buttons and the new one.
    pub(in crate::view::canvas) fn tagging_high(&self, tags: &[Tag], new: bool, wide: f32) -> f32 {
        let button = REMOVE.max(self.layout.target);
        let chips = tags.iter().map(|tag| self.chip_wide(&tag.name, button));
        let chips = chips.chain(new.then_some(TAG_FIELD));
        self.rows(&chips.collect::<Vec<_>>(), wide)
    }

    /// A row that goes on below.
    pub(in crate::view::canvas) fn line(&self) -> El {
        row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(self.layout.space.control)
    }

    /// A small text on a plate of its own.
    pub(in crate::view::canvas) fn plated(&self, ink: Color) -> El {
        row()
            .h(self.chip())
            .max_w_full()
            .items_center()
            .px(self.layout.space.related)
            .gap(self.layout.space.control)
            .radius(self.layout.shape.small)
            .fill(self.plate())
            .border(self.layout.shape.line, self.plate().mix(ink, 0.5))
    }

    pub(in crate::view::canvas) fn small(&self, words: &str, ink: Color) -> El {
        text(brief(words.to_owned()))
            .font(caption(self.kit))
            .color(ink)
            .single_line()
            .truncate()
            .min_w(0.0)
    }

    /// A tag. Its color is only in the letters and the edge, so that it can be told on every paper.
    pub(in crate::view::canvas) fn tag(&self, tag: &Tag) -> El {
        let ink = readable(self.colors.ink(tag.color), self.plate());
        self.plated(ink).child(self.small(&tag.name, ink))
    }

    /// A small sign with a word beside it.
    pub(in crate::view::canvas) fn fact(&self, sign: &'static Icon, words: &str, ink: Color) -> El {
        row()
            .h(self.chip())
            .max_w_full()
            .items_center()
            .gap(self.layout.space.control)
            .child(icon(sign, self.layout.icon.small).color(ink))
            .child(self.small(words, ink))
    }
}

/// Where the fields of a kind of object are in what the user does.
pub(in crate::view::canvas) type FieldsOf = fn(&mut ObjectState) -> &mut Fields;
/// Changes an object after what was typed was taken over.
pub(in crate::view::canvas) type Act<S, T> = Rc<dyn Fn(&mut S, &mut dyn FnMut(&mut T), &mut Tx)>;
type Pressed<S> = Rc<dyn Fn(&mut S, &KeyEvent, &mut Tx) -> bool>;
type Typed<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

/// A field without a box in an object.
pub(in crate::view::canvas) struct Written<'a, S> {
    pub(in crate::view::canvas) key: &'a str,
    pub(in crate::view::canvas) spot: Spot,
    pub(in crate::view::canvas) fields: &'a Fields,
    pub(in crate::view::canvas) of: FieldsOf,
    pub(in crate::view::canvas) link: &'a ObjectLink<S>,
    /// What the object holds.
    pub(in crate::view::canvas) text: String,
    pub(in crate::view::canvas) name: String,
    /// Stands in the empty field.
    pub(in crate::view::canvas) empty: String,
    pub(in crate::view::canvas) style: TextStyle,
    pub(in crate::view::canvas) align: Align,
    pub(in crate::view::canvas) ink: Color,
    pub(in crate::view::canvas) quiet: Color,
    /// Whether Enter begins a new line.
    pub(in crate::view::canvas) lines: bool,
    /// The most bytes.
    pub(in crate::view::canvas) most: usize,
    /// Keys that mean something else here.
    pub(in crate::view::canvas) pressed: Option<Pressed<S>>,
    /// Told after each change.
    pub(in crate::view::canvas) typed: Option<Typed<S>>,
}

impl<S: 'static> Written<'_, S> {
    pub(in crate::view::canvas) fn build(self) -> El {
        let (spot, of) = (self.spot, self.of);
        let fresh;
        let edit = if let Some(edit) = self.fields.edits.get(&spot) {
            edit
        } else {
            fresh = TextEdit::new(&self.text);
            &fresh
        };
        let (own, most, lines) = (self.text, self.most, self.lines);
        let state = Rc::clone(&self.link.state_mut);
        let leave = Rc::clone(&self.link.leave);
        let (pressed, typed) = (self.pressed, self.typed);
        let field = text_input(edit, self.style)
            .key(spot.key(self.key))
            .label(self.name)
            .color(self.ink)
            .align(self.align)
            .placeholder(self.empty, self.quiet)
            .indent_with_tab(false)
            .return_inserts_newline(lines)
            .w_full()
            .min_w(0.0)
            .min_h(self.style.line_height)
            .on_edit_opt(move |s: &mut S| {
                let edit = of(state(s)).edit(spot, &own);
                edit.set_max_len(Some(most));
                Some(edit)
            })
            .on_input_change(move |s: &mut S, tx: &mut Tx| {
                if let Some(typed) = &typed {
                    typed(s, tx);
                }
            })
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
                let whole = event.mods.cmd || event.mods.ctrl;
                if event.key == Key::Escape || (event.key == Key::Enter && whole) {
                    leave(s, tx);
                    return true;
                }
                if pressed
                    .as_ref()
                    .is_some_and(|pressed| pressed(s, event, tx))
                {
                    return true;
                }
                event.key == Key::Enter && !lines
            });
        if lines { field.wrap_anywhere() } else { field }
    }
}

/// Gives the first field of an object the focus when the user goes into it.
pub(in crate::view::canvas) fn first<S: 'static>(
    field: El,
    key: String,
    of: FieldsOf,
    link: &ObjectLink<S>,
) -> El {
    let state = Rc::clone(&link.state_mut);
    field.on_layout_tx(move |s: &mut S, _, tx: &mut Tx| {
        let fields = of(state(s));
        if !fields.begun {
            fields.begun = true;
            tx.focus(key.clone(), true);
        }
    })
}

/// A small button with a sign.
pub(in crate::view::canvas) fn sign_button<S: 'static>(
    kit: &Kit,
    key: String,
    sign: &'static Icon,
    name: String,
    press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    IconButton::new(sign)
        .variant(IconButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .help(name.clone())
        .press_on_return(true)
        .on_press(TxHandler::new(press))
        .build(kit)
        .key(key)
        .label(name)
}

/// What the tags of a live object need beside the tags.
pub(in crate::view::canvas) struct Tagging<'a, S, T> {
    pub(in crate::view::canvas) face: &'a Face<'a>,
    pub(in crate::view::canvas) key: &'a str,
    pub(in crate::view::canvas) messages: &'a CanvasNoteMessages,
    pub(in crate::view::canvas) act: Act<S, T>,
    pub(in crate::view::canvas) tags_of: fn(&mut T) -> &mut Vec<Tag>,
    /// Whether a new tag is being written.
    pub(in crate::view::canvas) field: Option<Written<'a, S>>,
}

impl<S: 'static, T: 'static> Tagging<'_, S, T> {
    /// The tags, each with a button that takes it away, and the field for a new one.
    pub(in crate::view::canvas) fn build(self, tags: &[Tag]) -> Option<El> {
        if tags.is_empty() && self.field.is_none() {
            return None;
        }
        let face = self.face;
        let chips = tags.iter().enumerate().map(|(at, tag)| {
            let name = fill(&self.messages.tag_remove, &[("name", &tag.name)]);
            let (act, of) = (Rc::clone(&self.act), self.tags_of);
            let gone = tag.name.clone();
            let key = format!("{}/tag/{at}/remove", self.key);
            let button = sign_button(
                face.kit,
                key,
                face.kit.glyph.close,
                name,
                move |s: &mut S, tx| {
                    act(s, &mut |object| of(object).retain(|t| t.name != gone), tx);
                },
            );
            row()
                .key(format!("{}/tag/{}", self.key, tag.name))
                .max_w_full()
                .items_center()
                .child(face.tag(tag).shrink())
                .child(button)
        });
        let field = self.field.map(|field| {
            let field = field.build();
            face.plated(face.ink)
                .key(format!("{}/tag/new", self.key))
                .w(TAG_FIELD)
                .child(el().grow(1.0).min_w(0.0).child(field))
        });
        let line = face.line().key(format!("{}/tags", self.key));
        Some(line.children(chips.collect::<Vec<_>>()).children(field))
    }
}

/// The width of the button that takes a tag away.
const REMOVE: f32 = 28.0;
/// The width of the field for a new tag.
const TAG_FIELD: f32 = 120.0;

macro_rules! signs {
    ($($(#[$doc:meta])+ $name:ident: $id:literal, $path:literal;)+) => {
        $($(#[$doc])+ pub(in crate::view::canvas) static $name: Icon = Icon {
            name: $id,
            view: 16.0,
            body: concat!(
                r#"<path d=""#, $path,
                r#"" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };)+
    };
}

signs! {
    /// A thumb.
    THUMB: "canvas-agree", "M2.5 7.2H4.8V13H2.5ZM4.8 7.6L7.4 2.6C8.5 2.6 9.1 3.4 8.9 4.5L8.5 6.4H12.1C13 6.4 13.6 7.2 13.4 8.1L12.5 11.8C12.3 12.5 11.7 13 11 13H4.8";
    /// A heart.
    HEART: "canvas-love", "M8 13.2C4.6 10.9 2.6 8.9 2.6 6.4C2.6 4.6 3.9 3.3 5.5 3.3C6.6 3.3 7.5 3.9 8 4.8C8.5 3.9 9.4 3.3 10.5 3.3C12.1 3.3 13.4 4.6 13.4 6.4C13.4 8.9 11.4 10.9 8 13.2Z";
    /// A bulb.
    BULB: "canvas-idea", "M6.2 11.2C6.2 9.7 4 8.9 4 6.4C4 4.2 5.8 2.5 8 2.5C10.2 2.5 12 4.2 12 6.4C12 8.9 9.8 9.7 9.8 11.2ZM6.7 13.5H9.3";
    /// A question mark.
    ASK: "canvas-question", "M5.4 5.8C5.4 4.2 6.5 3 8.1 3C9.7 3 10.8 4 10.8 5.5C10.8 7.5 8 7.6 8 9.8M8 12.9V13";
    /// A person.
    PERSON: "canvas-person", "M8 8A2.6 2.6 0 1 0 8 2.8A2.6 2.6 0 0 0 8 8ZM3.2 13.4C3.4 11.2 5.3 9.9 8 9.9C10.7 9.9 12.6 11.2 12.8 13.4";
    /// A tag.
    LABEL: "canvas-tag", "M2.8 3.3V7.6L8.6 13.4L13.4 8.6L7.6 2.8H3.3ZM5.4 5.4V5.5";
    /// Steps.
    STEPS: "canvas-steps", "M2.8 4.4L3.8 5.4L5.6 3.2M2.8 11L3.8 12L5.6 9.8M8 4.4H13.2M8 11H13.2";
    /// Not begun.
    OPEN: "canvas-open", "M8 13A5 5 0 1 0 8 3A5 5 0 0 0 8 13Z";
    /// Half done.
    DOING: "canvas-doing", "M8 13A5 5 0 1 0 8 3A5 5 0 0 0 8 13ZM8 5.6V8L9.8 9.2";
    /// Not possible now.
    BLOCKED: "canvas-blocked", "M8 13A5 5 0 1 0 8 3A5 5 0 0 0 8 13ZM5.6 8H10.4";
    /// Finished.
    DONE: "canvas-done", "M8 13A5 5 0 1 0 8 3A5 5 0 0 0 8 13ZM5.8 8.1L7.3 9.6L10.2 6.5";
    /// An empty box.
    BOX: "canvas-box", "M4 3H12A1 1 0 0 1 13 4V12A1 1 0 0 1 12 13H4A1 1 0 0 1 3 12V4A1 1 0 0 1 4 3Z";
    /// A box with a tick.
    TICKED: "canvas-ticked", "M4 3H12A1 1 0 0 1 13 4V12A1 1 0 0 1 12 13H4A1 1 0 0 1 3 12V4A1 1 0 0 1 4 3ZM5.6 8.1L7.3 9.8L10.4 6.3";
}
