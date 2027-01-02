//! `MaskedInput` and `CodeInput`: texts with a fixed form, such as a time or a one-time code
//! (`special-inputs`).

use std::fmt;
use std::rc::Rc;

use rune::{Autocapitalize, Autofill, El, InputMode, TextEdit, Tx, col, el, row, text_input};
use rune_kit::headless::TextField;
use rune_kit::{Kit, TextInput};

use super::super::field_frame::{Frame, frame_setters};
use crate::model::form::Mask;
use crate::view::messages::{InputMessages, Messages};
use crate::view::render::digit_width;
use crate::view::tokens::{measures, text_roles};

/// What the user is typing into a masked field. The host keeps it. Its debug output does not
/// contain the text.
#[derive(Clone, Default)]
pub struct MaskDraft {
    edit: TextEdit,
    /// Whether the user has left the field.
    left: bool,
    /// The text that the host knows.
    told: String,
}

impl fmt::Debug for MaskDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MaskDraft").finish_non_exhaustive()
    }
}

impl MaskDraft {
    /// The text with its separators.
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// Shows a value of the host.
    pub fn set(&mut self, mask: &Mask, value: &str) {
        self.edit.replace_text(mask.apply(value));
        self.told.clone_from(&self.edit.text);
        self.left = false;
    }

    /// Empties the field, which keeps the focus.
    pub fn clear(&mut self) {
        self.edit.replace_text(String::new());
        self.told.clear();
        self.left = false;
    }

    /// Brings what was typed into its form and keeps the cursor at its letter. Whether the host has
    /// to hear of it: a sign that does not fit changes nothing.
    fn shape(&mut self, mask: &Mask) -> bool {
        let (text, cursor) = mask.with_cursor(&self.edit.text, self.edit.focus);
        if text != self.edit.text {
            self.edit.replace_text(text);
            self.edit.anchor = cursor;
            self.edit.focus = cursor;
        }
        let new = self.told != self.edit.text;
        self.told.clone_from(&self.edit.text);
        new
    }
}

/// What the user did in a masked field. Its debug output does not contain the text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MaskEvent {
    /// The value changed.
    Changed {
        /// The letters and digits without the separators.
        typed: String,
        /// Whether that is all the mask needs.
        complete: bool,
    },
    /// Enter was pressed.
    Submitted,
}

type Handler<S, E> = Rc<dyn Fn(&mut S, E, &mut Tx)>;
type Wired = Box<dyn FnOnce(TextInput) -> TextInput>;

impl fmt::Debug for MaskEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaskEvent::Changed { complete, .. } => f
                .debug_struct("Changed")
                .field("complete", complete)
                .finish_non_exhaustive(),
            MaskEvent::Submitted => f.write_str("Submitted"),
        }
    }
}

/// A field that puts the separators of a [`Mask`] into what is typed or pasted.
///
/// ```
/// # use rune_kit_extended::model::form::Mask;
/// # use rune_kit_extended::view::patterns::{MaskDraft, MaskEvent, MaskedInput};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     iban: MaskDraft,
/// }
/// let app = App { iban: MaskDraft::default() };
/// let mask = Mask::new("AA99 9999 9999 9999 9999 99")?;
/// let element = MaskedInput::new("iban", "IBAN", &mask, &app.iban)
///     .placeholder("DE00 0000 0000 0000 0000 00")
///     .on_event(|app: &mut App| &mut app.iban, |app, event, _| {
///         if let MaskEvent::Changed { typed, complete: true } = event {
///             // Check and keep the value.
///             let _ = typed;
///         }
///     })
///     .build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::form::MaskError>(())
/// ```
#[must_use = "build gives the element"]
pub struct MaskedInput<'a> {
    frame: Frame,
    mask: &'a Mask,
    draft: &'a MaskDraft,
    placeholder: String,
    wire: Option<Wired>,
}

impl<'a> MaskedInput<'a> {
    /// A field with this label.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        mask: &'a Mask,
        draft: &'a MaskDraft,
    ) -> MaskedInput<'a> {
        MaskedInput {
            frame: Frame::new(key, label),
            mask,
            draft,
            placeholder: String::new(),
            wire: None,
        }
    }

    frame_setters!();

    /// An example of the form, shown while the field is empty.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Reports what the user does; `draft` finds the [`MaskDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut MaskDraft,
        handler: impl Fn(&mut S, MaskEvent, &mut Tx) + 'static,
    ) -> Self {
        let mask = self.mask.clone();
        let handler: Handler<S, MaskEvent> = Rc::new(handler);
        let submit = Rc::clone(&handler);
        self.wire = Some(Box::new(move |input| {
            input
                .on_edit(move |s: &mut S| &mut draft(s).edit)
                .on_change(move |s: &mut S, tx: &mut Tx| {
                    let own = draft(s);
                    if !own.shape(&mask) {
                        return;
                    }
                    let event = MaskEvent::Changed {
                        typed: mask.typed(&own.edit.text),
                        complete: mask.is_complete(&own.edit.text),
                    };
                    handler(s, event, tx);
                })
                .on_submit(move |s: &mut S, tx: &mut Tx| {
                    draft(s).left = true;
                    submit(s, MaskEvent::Submitted, tx);
                })
                .on_focus_change(move |s: &mut S, focused, _| draft(s).left = !focused)
        }));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let text = &self.draft.edit.text;
        let missing = self.draft.left && !text.is_empty() && !self.mask.is_complete(text);
        let own = missing.then(|| kit.ext::<InputMessages>().mask_incomplete.clone());
        let input = TextInput::new(&self.draft.edit)
            .label(self.frame.shown_label(&messages))
            .placeholder(std::mem::take(&mut self.placeholder))
            .width(None)
            .spellcheck(false)
            .required(self.frame.required)
            .invalid(own.is_some() || self.frame.error.is_some());
        let input = if self.mask.is_numeric() {
            input.input_mode(InputMode::Numeric)
        } else {
            input
        };
        let input = match wire {
            Some(wire) => wire(input),
            None => input.disabled(true),
        };
        let key = format!("{}/input", self.frame.key);
        self.frame
            .wrap(kit, &messages, own, input.build(kit).key(key))
    }
}

/// What the user is typing into the field of a one-time code. The host keeps it. Its debug output
/// does not contain the code.
#[derive(Clone, Default)]
pub struct CodeDraft(MaskDraft);

impl fmt::Debug for CodeDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CodeDraft").finish_non_exhaustive()
    }
}

impl CodeDraft {
    /// What is typed so far.
    pub fn code(&self) -> &str {
        self.0.text()
    }

    /// Empties the field, which keeps the focus, after a code was wrong.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// What the user did in the field of a one-time code.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CodeEvent {
    /// The code changed and is not complete.
    Changed,
    /// The last sign is there. The host checks the code.
    Completed(String),
}

impl fmt::Debug for CodeEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CodeEvent::Changed => "Changed",
            CodeEvent::Completed(_) => "Completed(..)",
        })
    }
}

/// The least and most signs of a one-time code.
const CODE: (usize, usize) = (3, 10);

/// A field for a code that was sent to the user, with a box for each sign. It is one text field,
/// so pasting works, and a phone offers the code of a message.
///
/// ```
/// # use rune_kit_extended::view::patterns::{CodeDraft, CodeEvent, CodeInput};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     code: CodeDraft,
/// }
/// let app = App { code: CodeDraft::default() };
/// let element = CodeInput::new("code", "Code from the message", 6, &app.code)
///     .on_event(|app: &mut App| &mut app.code, |app, event, _| {
///         if let CodeEvent::Completed(code) = event {
///             // Ask the server; after a wrong code, `app.code.clear()` empties the boxes.
///             let _ = code;
///         }
///     })
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct CodeInput<'a> {
    frame: Frame,
    count: usize,
    letters: bool,
    draft: &'a CodeDraft,
    wire: Option<Box<dyn FnOnce(El, Mask) -> El>>,
}

impl<'a> CodeInput<'a> {
    /// A field with this label for a code of 3 to 10 digits.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        count: usize,
        draft: &'a CodeDraft,
    ) -> CodeInput<'a> {
        CodeInput {
            frame: Frame::new(key, label),
            count: count.clamp(CODE.0, CODE.1),
            letters: false,
            draft,
            wire: None,
        }
    }

    frame_setters!();

    /// Takes letters too.
    pub fn letters(mut self) -> Self {
        self.letters = true;
        self
    }

    /// Reports what the user does; `draft` finds the [`CodeDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut CodeDraft,
        handler: impl Fn(&mut S, CodeEvent, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some(Box::new(move |input, mask| {
            input
                .on_edit(move |s: &mut S| &mut draft(s).0.edit)
                .on_input_change(move |s: &mut S, tx: &mut Tx| {
                    let own = &mut draft(s).0;
                    if !own.shape(&mask) {
                        return;
                    }
                    let event = if mask.is_complete(&own.edit.text) {
                        CodeEvent::Completed(own.edit.text.clone())
                    } else {
                        CodeEvent::Changed
                    };
                    handler(s, event, tx);
                })
        }));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let layout = measures(kit);
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let sign = if self.letters { "*" } else { "9" };
        let mask = Mask::new(&sign.repeat(self.count));
        let roles = text_roles(kit);
        // One field over all boxes: each sign is as wide as a box and stands in its middle.
        let mut style = roles.style(roles.code);
        style.size = roles.h4.size;
        style.line_height = roles.h4.line_height;
        style.tracking = 0.0;
        let between = layout.space.control;
        let high = layout.size.touch;
        // Many boxes get narrower on a phone, never lower.
        let count = self.count as f32;
        let window = rune::memo::window_size().map_or(f32::INFINITY, |(w, _)| w);
        let room = window - 2.0 * layout.size.gutter + between;
        let width = digit_width(style);
        let side = high.min(room / count - between).max(width + between);
        style.tracking = side + between - width;
        let invalid = self.frame.error.is_some();
        let edit = &self.draft.0.edit;
        let current = edit.focused.then(|| edit.text.chars().count());
        let boxes = (0..self.count).map(|at| {
            let line = if invalid {
                kit.c.danger.fg
            } else if current.map(|c| c.min(self.count - 1)) == Some(at) {
                kit.c.icon_accent
            } else {
                kit.c.border_base
            };
            el().size(side, high)
                .radius(layout.shape.control)
                .border(layout.shape.line, line)
        });
        let mode = if self.letters {
            InputMode::Text
        } else {
            InputMode::Numeric
        };
        // Without the box of Rune Kit's field, whose padding would move the signs.
        let raw = text_input(edit, style)
            .color(kit.c.text_strong)
            .w_full()
            .spellcheck(false)
            .autofill(Autofill::OneTimeCode)
            .autocapitalize(Autocapitalize::Characters)
            .input_mode(mode);
        let input = TextField::wrap(raw)
            .single_line()
            .label(self.frame.shown_label(&messages))
            .required(self.frame.required)
            .invalid(invalid)
            .disabled(wire.is_none())
            .build();
        let input = match (wire, mask) {
            (Some(wire), Ok(mask)) => wire(input, mask),
            _ => input,
        };
        let all = (side + between) * count - between;
        // The room after the last sign keeps the cursor there in view.
        let input = col()
            .absolute((side - width) / 2.0, 0.0)
            .w(all + between)
            .h(high)
            .justify_center()
            .child(input.key(format!("{}/input", self.frame.key)));
        // A press anywhere on the boxes reaches the one field.
        let control = TextField::textbox_container(col())
            .key(format!("{}/boxes", self.frame.key))
            .w(all)
            .h(high)
            .child(
                row()
                    .gap(between)
                    .a11y_hidden()
                    .children(boxes.collect::<Vec<_>>()),
            )
            .child(input);
        self.frame.wrap(kit, &messages, None, control)
    }
}
