//! `FormulaInput`: a field for a formula in TeX with a preview, the place of a mistake and a toolbar
//! of signs (`formula-input`).

mod draft;
mod palette;
mod text;

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Align, El, Key, KeyEvent, Span, Tx, TxHandler, col, row, text as words};
use rune_kit::{
    Field, IconButton, IconButtonVariant, Kit, SegmentedControl, TextArea, TextAreaMetrics,
};

use super::{MathView, math, math_inline, math_words};
use crate::model::math::{MOST_BYTES, MathStyle};
use crate::view::messages::{MathInputMessages, MathMessages, Messages, fill};
use crate::view::tokens::{caption, measures, scrolling, segments, text_roles};
pub use draft::FormulaDraft;
use palette::{Entry, Group};

/// What the user did in a [`FormulaInput`]. The [`FormulaDraft`] has the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormulaInputEvent {
    /// The text changed; it may have a mistake now.
    Changed,
    /// Enter was pressed.
    Submitted,
    /// Escape was pressed. A box around the input closes now.
    Cancelled,
}

/// The lines of the field, at least and at most.
const LINES: (usize, usize) = (2, 6);
/// The height of the preview, in rows of a list.
const PREVIEW: f32 = 3.0;

/// What the parts of the input do in the host.
struct Wires {
    area: Box<dyn FnOnce(TextArea) -> TextArea>,
    groups: Box<dyn FnOnce(SegmentedControl) -> SegmentedControl>,
    insert: Box<dyn Fn(&'static str) -> TxHandler>,
}

/// A field for a formula in TeX. Below it stand the formula as it will look and buttons for what
/// is hard to remember. A mistake is marked in the text and explained in the preview.
///
/// Enter reports [`FormulaInputEvent::Submitted`], Shift+Enter begins a new line, and Tab goes to the
/// next empty group, such as from the numerator to the denominator.
///
/// ```
/// # use rune_kit_extended::model::math::MathStyle;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::math::{FormulaDraft, FormulaInput, FormulaInputEvent};
/// struct App {
///     law: FormulaDraft,
/// }
/// let mut law = FormulaDraft::new(MathStyle::Display);
/// law.open(r"E = m c^2")?;
/// let app = App { law };
/// let element = FormulaInput::new("law", "Law", &app.law)
///     .on_event(|app: &mut App| &mut app.law, |app, event, _| {
///         if let (FormulaInputEvent::Submitted, Some(formula)) = (event, app.law.formula()) {
///             // Here the host keeps `formula.tex()`.
///             let _ = formula.tex();
///         }
///     })
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct FormulaInput<'a> {
    key: String,
    label: String,
    draft: &'a FormulaDraft,
    hint: Option<String>,
    required: bool,
    disabled: bool,
    error: Option<String>,
    wires: Option<Wires>,
}

impl<'a> FormulaInput<'a> {
    /// A field with this label.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        draft: &'a FormulaDraft,
    ) -> FormulaInput<'a> {
        FormulaInput {
            key: key.into(),
            label: label.into(),
            draft,
            hint: None,
            required: false,
            disabled: false,
            error: None,
            wires: None,
        }
    }

    /// A line of help under the label.
    pub fn hint(mut self, text: impl Into<String>) -> Self {
        self.hint = Some(text.into());
        self
    }

    /// Marks the field as required. The host judges an empty one.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Takes every action away.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The error of the host, such as that of its form. A mistake in the formula shows by itself.
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Reports what the user does; `draft` finds the [`FormulaDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        self,
        draft: fn(&mut S) -> &mut FormulaDraft,
        handler: impl Fn(&mut S, FormulaInputEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_event_opt(move |s: &mut S| Some(draft(s)), handler)
    }

    /// As [`FormulaInput::on_event`], for a draft that may be gone, such as that of a closed box.
    pub fn on_event_opt<S: 'static>(
        mut self,
        draft: impl for<'s> Fn(&'s mut S) -> Option<&'s mut FormulaDraft> + Copy + 'static,
        handler: impl Fn(&mut S, FormulaInputEvent, &mut Tx) + 'static,
    ) -> Self {
        let handler = Rc::new(handler);
        let (typed, submits) = (Rc::clone(&handler), Rc::clone(&handler));
        let leaves = Rc::clone(&handler);
        let field = self.field_key();
        self.wires = Some(Wires {
            area: Box::new(move |area| {
                area.on_edit_opt(move |s: &mut S| draft(s).map(|d| &mut d.edit))
                    .on_change(move |s: &mut S, tx| {
                        if let Some(draft) = draft(s) {
                            draft.read();
                            typed(s, FormulaInputEvent::Changed, tx);
                        }
                    })
                    .on_submit(move |s: &mut S, tx| submits(s, FormulaInputEvent::Submitted, tx))
                    .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                        let mods = event.mods;
                        if mods.cmd || mods.alt || mods.ctrl || mods.logo {
                            return false;
                        }
                        match event.key {
                            Key::Tab => draft(s).is_some_and(|draft| draft.step(mods.shift)),
                            Key::Escape => {
                                leaves(s, FormulaInputEvent::Cancelled, tx);
                                false
                            }
                            _ => false,
                        }
                    })
            }),
            groups: Box::new(move |groups| {
                groups.on_pick(move |s: &mut S, at, _| {
                    if let (Some(draft), Some(group)) = (draft(s), Group::ALL.get(at)) {
                        draft.group = *group;
                    }
                })
            }),
            insert: Box::new(move |template| {
                let (handler, field) = (Rc::clone(&handler), field.clone());
                TxHandler::new(move |s: &mut S, tx| {
                    let Some(draft) = draft(s) else { return };
                    let open = draft.insert(template);
                    handler(s, FormulaInputEvent::Changed, tx);
                    // Someone with a pointer goes on typing. With keys the toolbar keeps the focus,
                    // unless the sign has an empty group to fill.
                    if open || !tx.by_keys() {
                        tx.focus(field.clone(), false);
                    }
                })
            }),
        });
        self
    }

    /// The key of the text field, for `Tx::focus`.
    pub fn field_key(&self) -> String {
        format!("{}/tex", self.key)
    }

    /// The element, as wide as its parent.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let label = if self.required {
            fill(&messages.form_required_label, &[("label", &self.label)])
        } else {
            std::mem::take(&mut self.label)
        };
        let (area, tools) = match self.wires.take().filter(|_| !self.disabled) {
            Some(wires) => (Some(wires.area), Some((wires.groups, wires.insert))),
            None => (None, None),
        };
        let mut field = Field::new()
            .label(label.clone())
            .error_opt(self.error.clone());
        if let Some(hint) = self.hint.take() {
            field = field.prefix(hint);
        }
        let field = field.control(self.area(kit, label, area));
        let tools = tools.map(|(groups, insert)| self.tools(kit, groups, &insert));
        col()
            .key(self.key.clone())
            .w_full()
            .gap(measures(kit).space.group)
            .child(field.build(kit))
            .child(self.preview(kit))
            .children(tools)
    }

    fn area(
        &self,
        kit: &Kit,
        label: String,
        wire: Option<Box<dyn FnOnce(TextArea) -> TextArea>>,
    ) -> El {
        let texts = kit.ext::<MathInputMessages>();
        let roles = text_roles(kit);
        // The signs of TeX are easier to tell apart in the type of code.
        let mut own = kit.clone();
        own.metrics.text_area = Some(TextAreaMetrics {
            style: roles.style(roles.code),
            ..TextAreaMetrics::kit(kit)
        });
        let danger = kit.c.danger.fg;
        let mark = |at: std::ops::Range<usize>| {
            Span::new(at.start, at.end)
                .color(danger)
                .bg(kit.alpha(danger, MARKED), 0.0)
                .underline(danger)
        };
        let marks: Vec<Span> = self.draft.marked().into_iter().map(mark).collect();
        let area = TextArea::new(&self.draft.edit)
            .label(label)
            .placeholder(texts.placeholder.clone())
            .width(None)
            .auto_grow(LINES.0, LINES.1)
            .spellcheck(false)
            .smart_quotes(false)
            .smart_dashes(false)
            .text_replacement(false)
            .indent_with_tab(false)
            .max_len(MOST_BYTES)
            .required(self.required)
            .invalid(self.error.is_some() || self.draft.mistake().is_some())
            .spans(marks);
        let area = match (self.mistake(kit), wire) {
            (Some(mistake), Some(wire)) => wire(area.description(mistake)),
            (None, Some(wire)) => wire(area),
            (_, None) => area.disabled(true),
        };
        area.build(&own).key(self.field_key())
    }

    /// The mistake in words.
    fn mistake(&self, kit: &Kit) -> Option<String> {
        let mistake = self.draft.mistake()?;
        Some(kit.ext::<MathMessages>().fault(mistake))
    }

    /// The formula as it will look, or as it was before the mistake.
    fn preview(&self, kit: &Kit) -> El {
        let texts = kit.ext::<MathInputMessages>();
        let layout = measures(kit);
        let quiet = |text: String, color| {
            words(text)
                .readable(kit)
                .font(caption(kit))
                .color(color)
                .wrap()
                .align(Align::Center)
        };
        let mistake = self.mistake(kit);
        let body = match &self.draft.preview {
            Some(formula) => {
                let color = if mistake.is_some() {
                    kit.c.text_muted
                } else {
                    kit.c.text_strong
                };
                let said = math_words(formula, kit);
                Some(
                    MathView::new(formula)
                        .size(text_roles(kit).body_large.size)
                        .color(color)
                        .label(fill(&texts.preview, &[("formula", &said)]))
                        .build(format!("{}/preview", self.key), kit),
                )
            }
            None if mistake.is_none() => Some(quiet(texts.empty.clone(), kit.c.text_muted)),
            None => None,
        };
        let said = mistake.map(|mistake| {
            quiet(mistake.clone(), kit.c.danger.fg)
                .key(format!("{}/mistake", self.key))
                .role("status")
                .label(mistake)
        });
        col()
            .self_stretch()
            .min_h(layout.size.row * PREVIEW)
            .padding(layout.space.related)
            .gap(layout.space.control)
            .center()
            .radius(layout.shape.control)
            .fill(kit.c.layer_01)
            .children(body)
            .children(said)
    }

    /// The choice of a group and its buttons.
    fn tools(
        &self,
        kit: &Kit,
        wire: Box<dyn FnOnce(SegmentedControl) -> SegmentedControl>,
        insert: &dyn Fn(&'static str) -> TxHandler,
    ) -> El {
        let texts = kit.ext::<MathInputMessages>();
        let space = measures(kit).space;
        let group = self.draft.group;
        let names = Group::ALL.map(|group| group.name(&texts));
        let at = Group::ALL.iter().position(|one| *one == group);
        let groups = SegmentedControl::new(&names, at)
            .key(format!("{}/groups", self.key))
            .label(texts.groups.clone())
            .fit();
        let buttons = group.entries().iter().map(|entry| {
            let press = insert(entry.template);
            self.button(kit, &texts, entry, press)
        });
        let line = row()
            .key(format!("{}/signs", self.key))
            .role("toolbar")
            .label(format!("{}: {}", texts.signs, group.name(&texts)))
            .focus_group()
            .focus_group_memory(true)
            .self_stretch()
            .flex_wrap()
            .gap(space.related)
            .children(buttons.collect::<Vec<_>>());
        col()
            .self_stretch()
            .items_start()
            .gap(space.related)
            .child(scrolling(kit, wire(groups)).build(&segments(kit)))
            .child(line)
    }

    fn button(
        &self,
        kit: &Kit,
        texts: &MathInputMessages,
        entry: &'static Entry,
        press: TxHandler,
    ) -> El {
        let layout = measures(kit);
        let formula = math(entry.shown, MathStyle::Text).ok();
        let name = match (entry.name, &formula) {
            (Some(name), _) => name(texts).clone(),
            (None, Some(formula)) => math_words(formula, kit),
            (None, None) => entry.id.to_owned(),
        };
        let body = text_roles(kit).body.size;
        // A matrix is smaller than the other signs, so that it stays within its button.
        let size = formula.as_ref().map_or(body, |formula| {
            let needs = math_inline(formula, body, kit.c.text_base, kit).0;
            let room = layout.size.row * FILLED;
            body * (room / needs.width().max(needs.height())).min(1.0)
        });
        let drawn = kit.clone();
        IconButton::from_el_with(move |color| match &formula {
            Some(formula) => math_inline(formula, size, color, &drawn).1,
            None => words(entry.shown).color(color),
        })
        .variant(IconButtonVariant::Ghost)
        .side(layout.size.row)
        .help(name.clone())
        .press_on_return(true)
        .on_press(press)
        .build(kit)
        .key(format!("{}/signs/{}", self.key, entry.id))
        .label(name)
    }
}

/// How much of a button its sign fills at most.
const FILLED: f32 = 0.85;
/// How strong the color behind a mistake is.
const MARKED: f32 = 0.12;
