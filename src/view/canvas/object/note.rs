//! Draws a [`Note`] of a canvas.

use std::rc::Rc;

use rune::{Align, El, Family, Icon, Key, TextStyle, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::Kit;

use super::{ObjectLink, ObjectState, Setting};
use crate::model::base::effort::brief;
use crate::model::canvas::{
    CanvasColor, Hue, Look, Note, NoteReaction, Object, Paper, ReactionSign, TAGS, TEXT, Tag,
};
use crate::view::messages::{CanvasNoteMessages, fill};
use crate::view::render::written_size;
use crate::view::tokens::{Design, text_roles};

pub(super) mod parts;

use parts::{Act, Face, Fields, LINE, Spot, Tagging, Written, sign_button};

/// The sizes that letters can have, in points of the drawing.
const LETTERS: [f32; 15] = [
    10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 56.0, 64.0,
];
/// Less than the width of a letter in a text, as a share of its size.
const NARROW: f32 = 0.15;
/// The share of the sides of a circle in which a square fits.
const ROUND: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The most bytes of the name of a tag.
pub(super) const NAME: usize = 100;

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct NoteState {
    fields: Fields,
    /// Whether the field for a new tag shows.
    tagging: bool,
    /// The size that the text needs, where that is more than the note has.
    size: Option<[f32; 2]>,
}

impl NoteState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, old: &Note) -> Option<(Note, Option<[f32; 2]>)> {
        let new = self.merged(old);
        (new != *old).then_some((new, self.size.take()))
    }

    /// The note with what was typed.
    fn merged(&self, old: &Note) -> Note {
        let mut new = old.clone();
        if let Some(text) = self.fields.text(Spot::Text) {
            text.clone_into(&mut new.text);
        }
        self.fields.tagged(&mut new.tags);
        new
    }
}

/// The room between the edge of a note and its text, on each side.
fn inset(paper: Paper, size: [f32; 2], face: &Face<'_>) -> [f32; 2] {
    let pad = face.layout.space.group;
    match paper {
        Paper::Round => size.map(|side| (side * (1.0 - ROUND) / 2.0).max(pad)),
        _ => [pad; 2],
    }
}

fn letters(size: f32, family: Family) -> TextStyle {
    TextStyle::new(size, 400.0).family(family).lh(size * LINE)
}

/// Whether a text of this size fits into the room, also its longest word.
fn fits(words: &str, size: f32, room: [f32; 2], family: Family) -> bool {
    let lines = (room[1] / (size * LINE)).floor().max(0.0);
    // Most sizes that are far too large need no measuring.
    let least = words.chars().take(TEXT).count() as f32 * size * NARROW;
    if least > room[0] * lines {
        return false;
    }
    let style = letters(size, family);
    let [_, high] = written_size(words, style, Some(room[0]));
    let [word, _] = written_size(words, style, Some(0.0));
    high <= room[1] && word <= room[0]
}

/// The largest letters with which a text fits, or the smallest there are.
fn fitting(words: &str, room: [f32; 2], family: Family) -> f32 {
    let more = LETTERS.partition_point(|size| fits(words, *size, room, family));
    LETTERS[more.saturating_sub(1)]
}

fn sign(of: ReactionSign) -> &'static Icon {
    match of {
        ReactionSign::Agree => &parts::THUMB,
        ReactionSign::Love => &parts::HEART,
        ReactionSign::Idea => &parts::BULB,
        ReactionSign::Question => &parts::ASK,
    }
}

fn sign_name(of: ReactionSign, messages: &CanvasNoteMessages) -> &str {
    match of {
        ReactionSign::Agree => &messages.agree,
        ReactionSign::Love => &messages.love,
        ReactionSign::Idea => &messages.idea,
        ReactionSign::Question => &messages.question,
    }
}

/// The height below the text for tags, author and reactions, with the room above them.
fn foot(note: &Note, wide: f32, live: Option<&NoteState>, face: &Face<'_>) -> f32 {
    let gap = face.layout.space.control;
    let tags = match live {
        Some(state) => face.tagging_high(&note.tags, state.tagging, wide),
        None => face.tags_high(&note.tags, wide),
    };
    let last = live.is_some() || note.author.is_some() || !note.reactions.is_empty();
    let mut high = 0.0;
    if tags > 0.0 {
        high += gap + tags;
    }
    if last {
        high += gap + face.chip();
    }
    high
}

/// The lines of a hidden note, as shares of its width.
const VEILED: [f32; 3] = [0.8, 0.65, 0.5];
/// How much of the color of the letters they have.
const VEIL: f32 = 0.25;

/// The size that a note needs so that its text can be read, where it has less.
fn grown(note: &Note, [w, h]: [f32; 2], kit: &Kit) -> Option<[f32; 2]> {
    let face = Face::new(kit, Look::default(), None);
    let family = text_roles(kit).families.body;
    let [left, top] = inset(note.paper, [w, h], &face);
    let wide = (w - 2.0 * left).max(LETTERS[0]);
    let [_, words] = written_size(
        &brief(note.text.clone()),
        letters(LETTERS[0], family),
        Some(wide),
    );
    let inner = words + foot(note, wide, None, &face);
    if inner <= h - 2.0 * top {
        return None;
    }
    let high = match note.paper {
        Paper::Round => (inner / ROUND).max(inner + 2.0 * top),
        _ => inner + 2.0 * top,
    };
    Some([w, high.ceil()])
}

/// Changes the live note, with what was typed, as one step.
fn act<S: 'static>(setting: &Setting<'_>, link: &ObjectLink<S>) -> Act<S, Note> {
    let (link, kit, size) = (link.clone(), setting.kit.clone(), setting.size);
    Rc::new(move |s, change, tx| {
        let Some(Object::Note(old)) = (link.object)(s) else {
            return;
        };
        let state = &mut (link.state_mut)(s).note;
        let mut new = state.merged(&old);
        state.fields.settle();
        change(&mut new);
        let size = grown(&new, size, &kit);
        (link.change)(s, Object::Note(new), size, tx);
    })
}

fn fields(state: &mut ObjectState) -> &mut Fields {
    &mut state.note.fields
}

fn tags_of(note: &mut Note) -> &mut Vec<Tag> {
    &mut note.tags
}

/// What is drawn of a note.
struct Drawing<'a, S> {
    note: &'a Note,
    setting: &'a Setting<'a>,
    link: &'a ObjectLink<S>,
    face: Face<'a>,
    messages: CanvasNoteMessages,
    act: Act<S, Note>,
}

/// The paper of a note with gray lines instead of what it says. They tell nothing about its length.
pub(in crate::view) fn veiled(object: &Note, setting: &Setting<'_>) -> El {
    let paper = setting.look.fill.unwrap_or(CanvasColor::Named(Hue::Yellow));
    let face = Face::new(setting.kit, setting.look, Some(paper));
    let [w, h] = setting.size;
    let [left, _] = inset(object.paper, [w, h], &face);
    let wide = (w - 2.0 * left).max(1.0);
    let high = face.layout.space.group;
    let corners = match object.paper {
        Paper::Round => w.min(h) / 2.0,
        _ => face.layout.shape.small,
    };
    let round = high / 2.0;
    let lines = VEILED.map(|share| {
        el().size(wide * share, high)
            .radius(round)
            .fill(face.area.mix(face.ink, VEIL))
    });
    let sheet = col()
        .size(w, h)
        .items_center()
        .justify_center()
        .gap(high)
        .radius(corners)
        .fill(face.area)
        .clip_soft(0.0)
        .children(lines);
    let shadow = &setting.kit.ext::<Design>().level[1].shadow;
    setting.kit.elevate(sheet, shadow)
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Note,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let kit = setting.kit;
    let look = setting.look;
    let paper = look.fill.unwrap_or(CanvasColor::Named(Hue::Yellow));
    Drawing {
        note: object,
        setting,
        link,
        face: Face::new(kit, look, Some(paper)),
        messages: kit.ext::<CanvasNoteMessages>().into_owned(),
        act: act(setting, link),
    }
    .paper()
}

impl<S: 'static> Drawing<'_, S> {
    fn paper(&self) -> El {
        let (face, live) = (&self.face, self.setting.live);
        let [w, h] = self.setting.size;
        let [left, top] = inset(self.note.paper, [w, h], face);
        let wide = (w - 2.0 * left).max(1.0);
        let below = foot(
            self.note,
            wide,
            live.then_some(&self.setting.state.note),
            face,
        );
        let room = [wide, (h - 2.0 * top - below).max(LETTERS[0] * LINE)];
        let corners = match self.note.paper {
            Paper::Round => w.min(h) / 2.0,
            _ => face.layout.shape.small,
        };
        let sheet = col()
            .size(w, h)
            .px(left)
            .py(top)
            .gap(face.layout.space.control)
            .radius(corners)
            .fill(face.area)
            .clip_soft(0.0)
            .child(self.words(room))
            .children(self.tags())
            .children(self.last());
        let shadow = &face.kit.ext::<Design>().level[1].shadow;
        face.kit.elevate(sheet, shadow)
    }

    fn words(&self, room: [f32; 2]) -> El {
        let (face, state) = (&self.face, &self.setting.state.note);
        let live = self.setting.live;
        let typed = state.fields.text(Spot::Text).filter(|_| live);
        let words = brief(typed.unwrap_or(&self.note.text).to_owned());
        let family = text_roles(face.kit).families.body;
        let empty = words.is_empty();
        let shown = if empty {
            &self.messages.note_empty
        } else {
            &words
        };
        let size = fitting(shown, room, family);
        // An empty note does not shout.
        let size = if empty { size.min(LETTERS[6]) } else { size };
        let style = letters(size, family);
        let inner = if live {
            self.field(style)
        } else {
            let lines = (room[1] / style.line_height).floor().max(1.0);
            text(words)
                .font(style)
                .color(face.ink)
                .align(Align::Center)
                .wrap()
                .max_lines(lines as usize)
                .w_full()
        };
        col()
            .key(format!("{}/words", self.setting.key))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .justify_center()
            .child(inner)
    }

    fn field(&self, style: TextStyle) -> El {
        let (face, link) = (&self.face, self.link);
        let state = Rc::clone(&link.state_mut);
        let object = Rc::clone(&link.object);
        let (kit, size) = (face.kit.clone(), self.setting.size);
        let field = Written {
            key: self.setting.key,
            spot: Spot::Text,
            fields: &self.setting.state.note.fields,
            of: fields,
            link,
            text: self.note.text.clone(),
            name: self.messages.note_text.clone(),
            empty: self.messages.note_empty.clone(),
            style,
            align: Align::Center,
            ink: face.ink,
            quiet: face.quiet,
            lines: true,
            most: TEXT,
            pressed: None,
            typed: Some(Rc::new(move |s, _| {
                if let Some(Object::Note(old)) = object(s) {
                    let state = &mut state(s).note;
                    state.size = grown(&state.merged(&old), size, &kit);
                }
            })),
        };
        let key = Spot::Text.key(self.setting.key);
        parts::first(field.build(), key, fields, link)
    }

    fn tags(&self) -> Option<El> {
        let (face, note) = (&self.face, self.note);
        let state = &self.setting.state.note;
        if !self.setting.live {
            let tags = note.tags.iter().map(|tag| face.tag(tag));
            let tags: Vec<El> = tags.collect();
            return (!tags.is_empty()).then(|| {
                let key = format!("{}/tags", self.setting.key);
                let line = face.line().key(key).children(tags);
                if note.paper == Paper::Round {
                    line.justify_center()
                } else {
                    line
                }
            });
        }
        let field = (state.tagging && note.tags.len() < TAGS).then(|| {
            let add = Rc::clone(&self.act);
            let field = tag_field(self.setting.key, &state.fields, fields, self.link, face);
            Written {
                name: self.messages.tag.clone(),
                empty: self.messages.tag.clone(),
                pressed: Some(Rc::new(move |s, event, tx| {
                    let enters = event.key == Key::Enter;
                    if enters {
                        // What was typed becomes part of the note with every change.
                        add(s, &mut |_| {}, tx);
                    }
                    enters
                })),
                ..field
            }
        });
        Tagging {
            face,
            key: self.setting.key,
            messages: &self.messages,
            act: Rc::clone(&self.act),
            tags_of,
            field,
        }
        .build(&note.tags)
    }

    /// The author and the reactions.
    fn last(&self) -> Option<El> {
        let (face, note) = (&self.face, self.note);
        let gap = face.layout.space.control;
        let line = row()
            .key(format!("{}/last", self.setting.key))
            .w_full()
            .h(face.chip())
            .items_center()
            .gap(gap);
        if self.setting.live {
            let all = ReactionSign::ALL.map(|sign| {
                let given = note.reactions.iter().find(|r| r.sign == sign);
                self.reaction(given.copied().unwrap_or(NoteReaction {
                    sign,
                    count: 0,
                    mine: false,
                }))
            });
            let add = (note.tags.len() < TAGS).then(|| self.tag_button());
            let free = el().grow(1.0).min_w(0.0);
            return Some(line.children(add).child(free).children(all));
        }
        if note.author.is_none() && note.reactions.is_empty() {
            return None;
        }
        let author = note.author.as_deref().unwrap_or_default();
        let author = face.small(author, face.quiet).grow(1.0).shrink();
        let given = note.reactions.iter().map(|r| self.reaction(*r));
        Some(line.child(author).children(given.collect::<Vec<_>>()))
    }

    fn tag_button(&self) -> El {
        let state = Rc::clone(&self.link.state_mut);
        let key = self.setting.key;
        let field = Spot::Tag.key(key);
        sign_button(
            self.face.kit,
            format!("{key}/tag-add"),
            &parts::LABEL,
            self.messages.tag_add.clone(),
            move |s: &mut S, tx: &mut Tx| {
                state(s).note.tagging = true;
                tx.focus(field.clone(), true);
            },
        )
    }

    /// A reaction with its number. In a live note a press gives it or takes it back.
    fn reaction(&self, reaction: NoteReaction) -> El {
        let face = &self.face;
        let name = sign_name(reaction.sign, &self.messages);
        let ink = if reaction.count > 0 {
            face.ink
        } else {
            face.quiet
        };
        let count = (reaction.count > 0).then(|| reaction.count.to_string());
        let said = match &count {
            Some(count) => fill(&self.messages.reaction, &[("sign", name), ("count", count)]),
            None => name.to_owned(),
        };
        let edge = if reaction.mine { face.ink } else { face.area };
        let chip = row()
            .h(face.chip())
            .min_w(face.chip())
            .items_center()
            .justify_center()
            .px(face.layout.space.control)
            .gap(face.layout.space.hairline)
            .radius(face.layout.shape.small)
            .border(face.layout.shape.line, edge)
            .child(icon(sign(reaction.sign), face.layout.icon.small).color(ink))
            .children(count.map(|count| face.small(&count, ink)));
        if !self.setting.live {
            return chip;
        }
        let act = Rc::clone(&self.act);
        let sign = reaction.sign;
        chip.key(format!("{}/react/{sign:?}", self.setting.key))
            .role("button")
            .label(said)
            .help(name.to_owned())
            .checked(reaction.mine)
            .focusable(true)
            .press_on_return()
            .hover_fill(face.area.mix(face.ink, 0.1))
            .focus_ring(face.layout.focus_width, 0.0, face.kit.c.border_focus)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                act(s, &mut |note| note.react(sign), tx);
            }))
    }
}

/// The field for a new tag, still without its texts and keys.
pub(super) fn tag_field<'a, S>(
    key: &'a str,
    fields: &'a Fields,
    of: parts::FieldsOf,
    link: &'a ObjectLink<S>,
    face: &Face<'_>,
) -> Written<'a, S> {
    Written {
        key,
        spot: Spot::Tag,
        fields,
        of,
        link,
        text: String::new(),
        name: String::new(),
        empty: String::new(),
        style: crate::view::tokens::caption(face.kit),
        align: Align::Start,
        ink: face.ink,
        quiet: face.quiet,
        lines: false,
        most: NAME,
        pressed: None,
        typed: None,
    }
}

/// What a note says beside its text, for those who do not see it.
#[allow(dead_code, reason = "the canvas names its elements itself")]
pub(in crate::view::canvas) fn told(note: &Note, messages: &CanvasNoteMessages) -> Vec<String> {
    let author = note.author.as_ref();
    let author = author.map(|name| fill(&messages.author, &[("name", name)]));
    let given = note.reactions.iter().map(|r| {
        let count = r.count.to_string();
        let sign = sign_name(r.sign, messages);
        fill(&messages.reaction, &[("sign", sign), ("count", &count)])
    });
    author
        .into_iter()
        .chain(tags_told(&note.tags, messages))
        .chain(given)
        .collect()
}

pub(super) fn tags_told(tags: &[Tag], messages: &CanvasNoteMessages) -> Option<String> {
    let names: Vec<&str> = tags.iter().map(|tag| tag.name.as_str()).collect();
    (!names.is_empty()).then(|| fill(&messages.tags, &[("names", &names.join(", "))]))
}
