//! One block of the document.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::edit::RichStyle;
use rune::image::Image;
use rune::{
    Align, El, Key, KeyEvent, PillStyle, TextStyle, Tx, col, el, icon, row, text, text_input,
};
use rune_kit::{Button, ButtonVariant, Checkbox, ControlSize, Kit, glyphs};

use super::super::places::highlights;
use super::act::Link;
use super::choice::name_of;
use super::field::Field;
use super::state::BlockEditorState;
use super::together::spot_of;
use super::{keys, table};
use crate::model::editor::{BlockKind, DocumentBlock};
use crate::model::references::theorem_sign;
use crate::view::document::{DocumentLimits, fits};
use crate::view::messages::EditorMessages;
use crate::view::patterns::people;
use crate::view::tokens::{DocumentTokens, EditorTokens, caption, measures, text_roles};

/// Finds the picture of an address.
pub(super) type Pictures = Rc<dyn Fn(&str) -> Option<Image>>;

/// What draws the blocks.
#[derive(Clone)]
pub(super) struct Rows<S> {
    pub(super) link: Link<S>,
    pub(super) kit: Kit,
    pub(super) pictures: Option<Pictures>,
    /// The number of each block in its list.
    pub(super) numbers: Rc<Vec<usize>>,
}

/// How a field looks.
pub(super) struct Face {
    pub(super) style: TextStyle,
    /// What a screen reader calls it.
    pub(super) name: String,
    /// What it says while it is empty.
    pub(super) empty: String,
    pub(super) align: Align,
}

impl<S: 'static> Rows<S> {
    /// The block at `at` with its distance from the one above.
    pub(super) fn row(&self, state: &BlockEditorState, at: usize) -> El {
        let Some(block) = state.document.blocks().get(at) else {
            return el();
        };
        let layout = measures(&self.kit);
        let above = at
            .checked_sub(1)
            .and_then(|at| state.document.blocks().get(at));
        let is_theorem = theorem_sign(block.text.text()).is_some();
        let space = match (&block.kind, above.map(|b| &b.kind)) {
            (_, None) => 0.0,
            (BlockKind::Heading(1 | 2), _) => layout.space.section,
            (BlockKind::Heading(_), _) => layout.space.group,
            // The items of a list belong together.
            (kind, Some(above)) if kind.is_item() && above.is_item() => layout.space.related,
            (BlockKind::Quote, Some(BlockKind::Quote)) if !is_theorem => 0.0,
            _ => layout.space.group,
        };
        let width = self.kit.ext::<DocumentTokens>().content_width;
        let step = layout.size.row * f32::from(block.depth);
        // Others get a margin of their own as soon as they may come, so that no line moves then.
        let margin = if state.with_others() {
            people::margin(&self.kit)
        } else {
            0.0
        };
        let who = people::beside(&self.kit, state.presence.at(&spot_of(block.id)));
        row()
            .key(state.row_key(block.id))
            .w_full()
            .justify_center()
            .pt(space)
            .child(
                row()
                    .w_full()
                    .max_w(width)
                    .pl(step)
                    .child(self.block(state, block, at).grow(1.0).w(0.0).min_w(0.0))
                    .pr(margin)
                    .children(who.map(|signs| signs.pin(None, Some(0.0), Some(0.0), None))),
            )
    }

    fn block(&self, state: &BlockEditorState, block: &DocumentBlock, at: usize) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let room = self.room(state, block);
        let field = Field {
            block: block.id,
            cell: None,
        };
        match &block.kind {
            BlockKind::Divider => self.divider(state, field),
            BlockKind::Table(cells) => table::table(self, state, field, cells, room),
            BlockKind::Image { address } => self.picture(state, block, address),
            BlockKind::Code { language } => {
                let words = self.words(state, field, &block.kind, room);
                let name = (!language.is_empty()).then(|| {
                    text(language.clone())
                        .readable(kit)
                        .font(caption(kit))
                        .color(kit.c.text_muted)
                        .single_line()
                });
                col()
                    .gap(layout.space.control)
                    .padding(layout.space.group)
                    .radius(layout.shape.control)
                    .fill(kit.c.layer_01)
                    .border(layout.shape.line, kit.c.border_base)
                    .children(name)
                    .child(words)
            }
            BlockKind::Quote => row()
                .gap(layout.space.group)
                .child(
                    el().w(layout.shape.line_strong)
                        .self_stretch()
                        .fill(kit.ext::<EditorTokens>().divider),
                )
                .child(
                    self.words(state, field, &block.kind, room)
                        .grow(1.0)
                        .w(0.0)
                        .min_w(0.0),
                ),
            kind if kind.is_item() => {
                let words = self
                    .words(state, field, kind, room)
                    .grow(1.0)
                    .w(0.0)
                    .min_w(0.0);
                row().child(self.sign(state, block, at)).child(words)
            }
            #[cfg(feature = "formulas")]
            BlockKind::Formula => self.formula(state, block),
            kind => self.words(state, field, kind, room),
        }
    }

    /// How wide the words of a block can be, as far as it is known.
    fn room(&self, state: &BlockEditorState, block: &DocumentBlock) -> f32 {
        let layout = measures(&self.kit);
        let width = state.width.get();
        if width <= 0.0 {
            return f32::MAX;
        }
        let steps = f32::from(block.depth) + if block.kind.is_item() { 1.0 } else { 0.0 };
        let width = width.min(self.kit.ext::<DocumentTokens>().content_width);
        (width - steps * layout.size.row).max(layout.size.row)
    }

    /// The dot, number or box before an item.
    fn sign(&self, state: &BlockEditorState, block: &DocumentBlock, at: usize) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let body = text_roles(kit).body;
        let place = row()
            .items_center()
            .w(layout.size.row)
            .h(body.line_height)
            .shrink_by(0.0);
        let sign = |words: String| {
            let roles = text_roles(kit);
            text(words)
                .readable(kit)
                .font(roles.style(roles.body))
                .color(kit.c.text_muted)
                .a11y_hidden()
        };
        match block.kind {
            BlockKind::Task(done) => {
                let messages = kit.ext::<EditorMessages>();
                let id = block.id;
                let name = format!("{}: {}", messages.task_done, block.text.text());
                let mut boxed = Checkbox::new(done)
                    .label(crate::model::base::effort::brief(name))
                    .hide_label();
                if self.link.emit.is_some() && !self.link.still {
                    let link = self.link.clone();
                    boxed = boxed.on_toggle_tx(move |s: &mut S, tx| {
                        link.tick(s, id, tx);
                    });
                } else if !self.link.still {
                    boxed = boxed.disabled(true);
                }
                let key = format!("{}/task/{}", state.key, id.0);
                place.child(boxed.build(kit).key(key))
            }
            BlockKind::Numbered => {
                let number = self.numbers.get(at).copied().unwrap_or(1);
                place.child(sign(format!("{number}.")))
            }
            _ => place.child(sign("•".into())),
        }
    }

    /// The field with the words of a block.
    pub(super) fn words(
        &self,
        state: &BlockEditorState,
        field: Field,
        kind: &BlockKind,
        room: f32,
    ) -> El {
        let messages = self.kit.ext::<EditorMessages>();
        let roles = text_roles(&self.kit);
        let style = match kind {
            BlockKind::Heading(1) => roles.h1,
            BlockKind::Heading(2) => roles.h2,
            BlockKind::Heading(3) => roles.h3,
            BlockKind::Heading(4) => roles.h4,
            BlockKind::Heading(_) => roles.h5,
            BlockKind::Code { .. } | BlockKind::Formula => roles.code,
            _ => roles.body,
        };
        let here = state.active == Some(field) || state.document.blocks().len() == 1;
        let name = name_of(kind, &messages);
        let empty = match kind {
            BlockKind::Paragraph if here => messages.block_placeholder.clone(),
            BlockKind::Paragraph => String::new(),
            _ => name.clone(),
        };
        self.field(
            state,
            field,
            Face {
                style: roles.style(style),
                name,
                empty,
                align: Align::Start,
            },
            room,
        )
    }

    /// A field of the document, no wider than `room`. Its formulas are set while nobody writes.
    pub(super) fn field(
        &self,
        state: &BlockEditorState,
        field: Field,
        face: Face,
        room: f32,
    ) -> El {
        #[cfg(feature = "formulas")]
        if let Some(words) = state.text(field)
            && let Some(set) = self.set_words(state, field, words, &face, room)
        {
            return Self::layered(set, self.input(state, field, face));
        }
        #[cfg(not(feature = "formulas"))]
        let _ = room;
        self.input(state, field, face)
    }

    fn input(&self, state: &BlockEditorState, field: Field, face: Face) -> El {
        let Some(edit) = state.fields.get(&field) else {
            return el();
        };
        let kit = &self.kit;
        let c = &kit.c;
        let tokens = kit.ext::<EditorTokens>();
        let rich = RichStyle {
            code_fg: Some(c.text_base),
            code_bg: c.layer_01,
            code_block_bg: c.layer_01,
            link: c.text_accent,
            quote_bar: tokens.divider,
            marker: Some(tokens.source_marker),
        };
        let pill = PillStyle::default().fg(c.text_accent).bg(c.hover);
        let mut marks = highlights(
            &state.marks,
            Some((field.block, field.cell)),
            &state.key,
            kit,
            Clone::clone,
        );
        marks.extend(state.carets(field, kit, Clone::clone));
        let element = text_input(edit, face.style)
            .key(field.key(&state.key))
            .label(face.name)
            .color(c.text_base)
            .align(face.align)
            .placeholder(face.empty, c.text_muted)
            .min_h(face.style.line_height)
            .rich_style(rich)
            .pill_style(move |_| pill)
            .text_highlights(marks)
            .indent_with_tab(false)
            .return_inserts_newline(true)
            .wrap_anywhere()
            .self_stretch()
            .min_w(0.0);
        if self.link.still || self.link.emit.is_none() {
            return element.read_only(true);
        }
        let state_mut = self.link.state_mut;
        let [typed, moved, focused, pressed] = std::array::from_fn(|_| self.link.clone());
        let messages = kit.ext::<EditorMessages>().into_owned();
        element
            .on_edit_opt(move |s: &mut S| state_mut(s).fields.get_mut(&field))
            .on_input_change(move |s: &mut S, tx| typed.typed(s, field, tx))
            .on_input_selection(move |s: &mut S, tx| moved.moved(s, field, tx))
            .on_focus_change(move |s: &mut S, here, tx| {
                if here {
                    focused.moved(s, field, tx);
                } else {
                    focused.told(s, tx);
                }
            })
            .on_key_preview(move |s: &mut S, event, tx| {
                keys::pressed(&pressed, &messages, s, field, event, tx)
            })
    }

    /// A line across the page. It takes the focus, so that the keys can reach and remove it.
    fn divider(&self, state: &BlockEditorState, field: Field) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let messages = kit.ext::<EditorMessages>();
        let chosen = state.active == Some(field);
        let line = if chosen {
            kit.c.icon_accent
        } else {
            kit.ext::<EditorTokens>().divider
        };
        let place = col()
            .key(field.key(&state.key))
            .role("separator")
            .label(messages.rule.clone())
            .justify_center()
            .h(layout.target.max(layout.size.row))
            .child(el().w_full().h(layout.shape.line).fill(line));
        if self.link.still || self.link.emit.is_none() {
            return place;
        }
        let (focused, pressed) = (self.link.clone(), self.link.clone());
        place
            .focusable(true)
            .on_focus_change(move |s: &mut S, here, tx| {
                if here {
                    focused.moved(s, field, tx);
                } else {
                    focused.told(s, tx);
                }
            })
            .on_key(move |s: &mut S, event, tx| on_block(&pressed, s, field, event, tx))
    }

    /// A picture with the words below it.
    fn picture(&self, state: &BlockEditorState, block: &DocumentBlock, address: &str) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let messages = kit.ext::<EditorMessages>();
        let field = Field {
            block: block.id,
            cell: None,
        };
        let resolved = self.pictures.as_ref().and_then(|find| find(address));
        let limits = DocumentLimits::default();
        let ready = |image: &Image| image.is_ready() && image.error().is_none();
        let resolved = resolved.filter(|image| ready(image) && fits(image, limits));
        #[allow(
            clippy::cast_precision_loss,
            reason = "the size of a picture in points"
        )]
        let shown = match resolved.and_then(|image| Some((image.size()?, image))) {
            Some(([width, height], image)) if width > 0 && height > 0 => el()
                .role("image")
                .label(if block.text.is_empty() {
                    messages.image.clone()
                } else {
                    crate::model::base::effort::brief(block.text.text().to_owned())
                })
                .w_full()
                .max_w(width as f32)
                .aspect_ratio(width as f32 / height as f32)
                .pixels(image.pixels())
                .radius(layout.shape.control),
            _ => self.no_picture(state, field, address, &messages),
        };
        let words = self.field(
            state,
            field,
            Face {
                style: caption(kit),
                name: messages.caption.clone(),
                empty: messages.caption.clone(),
                align: Align::Start,
            },
            f32::MAX,
        );
        col().gap(layout.space.related).child(shown).child(words)
    }

    /// The place of a picture that is not chosen yet or not there.
    fn no_picture(
        &self,
        state: &BlockEditorState,
        field: Field,
        address: &str,
        messages: &EditorMessages,
    ) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let words = if address.is_empty() {
            &messages.image
        } else {
            &messages.image_missing
        };
        let choose = (self.link.images && self.link.writes()).then(|| {
            let link = self.link.clone();
            Button::new(messages.image_choose.clone())
                .variant(ButtonVariant::Neutral)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .on_press(self.link.press(move |s, tx| {
                    (link.state_mut)(s).active = Some(field);
                    link.want_image(s, tx);
                }))
                .build(kit)
                .min_h(layout.target)
                .key(format!("{}/choose/{}", state.key, field.block.0))
        });
        row()
            .flex_wrap()
            .items_center()
            .gap(layout.space.group)
            .padding(layout.space.group)
            .radius(layout.shape.control)
            .border(layout.shape.line, kit.c.border_base)
            .child(icon(&super::super::icons::IMAGE, layout.icon.regular).color(kit.c.icon_muted))
            .child(
                text(words.clone())
                    .readable(kit)
                    .font(kit.ty.ui)
                    .color(kit.c.text_muted)
                    .wrap(),
            )
            .children(choose)
    }
}

/// The keys of a block without words.
fn on_block<S: 'static>(
    link: &Link<S>,
    s: &mut S,
    field: Field,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let mods = event.mods;
    if mods.cmd {
        match (&event.key, mods.shift) {
            (Key::Command('z' | 'Z'), shift) => link.step(s, !shift, tx),
            (Key::Command('y' | 'Y'), false) => link.step(s, false, tx),
            (Key::Command('s' | 'S'), false) => link.save(s, tx),
            _ => return false,
        }
        return true;
    }
    if mods.ctrl || mods.logo {
        return false;
    }
    let up = matches!(event.key, Key::Up | Key::Left);
    match event.key {
        Key::Up | Key::Down if mods.alt && mods.shift => {
            link.act_on(s, tx, |document| document.shift(field.block, up));
            true
        }
        _ if mods.alt => false,
        Key::Up | Key::Down | Key::Left | Key::Right => {
            let place = keys::beside((link.state)(s), field, up);
            keys::leave(link, s, place, tx)
        }
        Key::Backspace | Key::Delete => {
            link.act(s, tx, |document| document.remove(field.block));
            true
        }
        Key::Enter => link.act(s, tx, |document| {
            document.insert_below(field.block, BlockKind::Paragraph)
        }),
        _ => false,
    }
}

/// The sign that a menu has beside its name.
pub(super) fn chevron(kit: &Kit) -> impl Fn(rune::Color) -> El + 'static {
    let size = measures(kit).icon.small;
    move |color| icon(&glyphs::CHEVRON_DOWN, size).color(color)
}
