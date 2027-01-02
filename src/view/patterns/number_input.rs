//! `NumberInput`: a number typed with the separators of the user's locale (`advanced-inputs`).

use std::fmt;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, TextEdit, Tx};
use rune_kit::{Kit, TextInput};

use super::field_frame::{Frame, frame_setters};
use crate::model::form::{
    Number, NumberError, NumberFormat, NumberRules, format_number, read_number, step_number,
};
use crate::view::messages::{Locale, Messages, fill};

/// The separators of the locale that the `Kit` carries, for [`read_number`] and
/// [`format_number`].
pub fn number_format(kit: &Kit) -> NumberFormat {
    let locale = kit.ext::<Locale>();
    NumberFormat {
        decimal: locale.decimal,
        group: locale.group,
    }
}

/// What the user is typing into one number field. The host keeps it. Its debug output does not
/// contain the text.
#[derive(Clone, Default)]
pub struct NumberDraft {
    edit: TextEdit,
    /// The text of the last commit, so that leaving an unchanged field reports nothing.
    committed: String,
    touched: bool,
}

impl fmt::Debug for NumberDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NumberDraft")
            .field("touched", &self.touched)
            .finish_non_exhaustive()
    }
}

impl NumberDraft {
    /// A field that shows this text, such as one that [`format_number`] gave.
    pub fn new(text: impl Into<String>) -> NumberDraft {
        let text = text.into();
        NumberDraft {
            edit: TextEdit::new(text.clone()),
            committed: text,
            touched: false,
        }
    }

    /// The typed text, unchanged.
    pub fn text(&self) -> &str {
        &self.edit.text
    }

    /// Whether the user left the field or pressed Enter, after which its error shows.
    pub fn touched(&self) -> bool {
        self.touched
    }
}

/// The text and what it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberReading {
    /// The text as typed.
    pub text: String,
    /// The exact number, `None` for an empty field, or why the text gives none.
    pub value: Result<Option<Number>, NumberError>,
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberEvent {
    /// Typed, or stepped with a key.
    Changed(NumberReading),
    /// Pressed Enter, or left the field after changing it.
    Committed(NumberReading),
}

type Handler<S> = Rc<dyn Fn(&mut S, NumberEvent, &mut Tx)>;

/// Connects the text field to the host, whose type the input does not name.
trait Wire {
    fn wire(&self, input: TextInput, rules: NumberRules, format: NumberFormat) -> TextInput;
}

struct Host<S> {
    draft: fn(&mut S) -> &mut NumberDraft,
    handler: Handler<S>,
}

struct Link<S> {
    draft: fn(&mut S) -> &mut NumberDraft,
    handler: Handler<S>,
    rules: NumberRules,
    format: NumberFormat,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            handler: Rc::clone(&self.handler),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    fn reading(&self, s: &mut S) -> NumberReading {
        let text = (self.draft)(s).edit.text.clone();
        NumberReading {
            value: read_number(&text, &self.format, &self.rules),
            text,
        }
    }

    fn changed(&self, s: &mut S, tx: &mut Tx) {
        let reading = self.reading(s);
        (self.handler)(s, NumberEvent::Changed(reading), tx);
    }

    /// Shows the error from now on; reports if the text changed or Enter was pressed.
    fn commit(&self, s: &mut S, pressed: bool, tx: &mut Tx) {
        let draft = (self.draft)(s);
        draft.touched = true;
        if !pressed && draft.committed == draft.edit.text {
            return;
        }
        draft.committed.clone_from(&draft.edit.text);
        let reading = self.reading(s);
        (self.handler)(s, NumberEvent::Committed(reading), tx);
    }

    /// The arrow and page keys step the value. `true` keeps the key from the text.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let by = match event.key {
            Key::Up => 1,
            Key::Down => -1,
            Key::PageUp => 10,
            Key::PageDown => -10,
            _ => return false,
        };
        let draft = (self.draft)(s);
        // Text that is no number stays as it is: a key must not replace it by a guess.
        if let Some(next) = step_number(&draft.edit.text, &self.format, &self.rules, by) {
            let text = format_number(next, &self.format);
            if text != draft.edit.text {
                draft.edit.replace_text(text);
                self.changed(s, tx);
            }
        }
        true
    }
}

impl<S: 'static> Wire for Host<S> {
    fn wire(&self, input: TextInput, rules: NumberRules, format: NumberFormat) -> TextInput {
        let link = Link {
            draft: self.draft,
            handler: Rc::clone(&self.handler),
            rules,
            format,
        };
        let (draft, changes, keys) = (self.draft, link.clone(), link.clone());
        let (enter, left) = (link.clone(), link);
        input
            .on_edit(move |s: &mut S| &mut draft(s).edit)
            .on_change(move |s: &mut S, tx: &mut Tx| changes.changed(s, tx))
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .on_submit(move |s: &mut S, tx: &mut Tx| enter.commit(s, true, tx))
            .on_focus_change(move |s: &mut S, focused, tx| {
                if !focused {
                    left.commit(s, false, tx);
                }
            })
    }
}

/// A number field. Its text stays as typed; its value is the exact number that the text says.
/// Arrow keys step it, PageUp and PageDown by ten steps.
///
/// ```
/// # use rune_kit_extended::model::form::NumberRules;
/// # use rune_kit_extended::view::patterns::{NumberDraft, NumberInput};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     price: NumberDraft,
/// }
/// let app = App { price: NumberDraft::new("12.50") };
/// let element = NumberInput::new("price", "Price", &app.price, NumberRules::default())
///     .on_event(|app: &mut App| &mut app.price, |_app, _event, _| {})
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct NumberInput<'a> {
    frame: Frame,
    draft: &'a NumberDraft,
    rules: NumberRules,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> NumberInput<'a> {
    /// A field with this label. `key` starts the keys of its elements.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        draft: &'a NumberDraft,
        rules: NumberRules,
    ) -> NumberInput<'a> {
        NumberInput {
            frame: Frame::new(key, label),
            draft,
            rules,
            wire: None,
        }
    }

    frame_setters!();

    /// Reports what the user does; `draft` finds the [`NumberDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut NumberDraft,
        handler: impl Fn(&mut S, NumberEvent, &mut Tx) + 'static,
    ) -> NumberInput<'a> {
        self.wire = Some(Box::new(Host {
            draft,
            handler: Rc::new(handler),
        }));
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let format = number_format(kit);
        let mut rules = self.rules;
        rules.required |= self.frame.required;
        let mut frame = self.frame;
        // A field that the rules require is marked as such too.
        frame.required = rules.required;
        let own = read_number(&self.draft.edit.text, &format, &rules).err();
        let own = own
            .filter(|_| self.draft.touched && !frame.disabled)
            .map(|error| describe_number(&messages, &format, error));
        let input = TextInput::new(&self.draft.edit)
            .label(frame.shown_label(&messages))
            .width(None)
            .invalid(own.is_some() || frame.error.is_some())
            .required(frame.required);
        let input = match self.wire {
            Some(wire) if !frame.disabled => wire.wire(input, rules, format),
            _ => input.disabled(true),
        };
        let input = input.build(kit).key(format!("{}/input", frame.key));
        frame.wrap(kit, &messages, own, input)
    }

    /// Without handlers but not disabled, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> NumberInput<'a> {
        self.wire = Some(Box::new(Idle));
        self
    }
}

#[cfg(feature = "stories")]
struct Idle;

#[cfg(feature = "stories")]
impl Wire for Idle {
    fn wire(&self, input: TextInput, _: NumberRules, _: NumberFormat) -> TextInput {
        input
    }
}

/// The text of an error of a number.
pub(super) fn describe_number(
    messages: &Messages,
    format: &NumberFormat,
    error: NumberError,
) -> String {
    let written = |n: Number| format_number(n, format);
    match error {
        NumberError::Required => messages.form_required.clone(),
        NumberError::Invalid => {
            let example = Number::parse("1234.5").unwrap_or(Number::ONE);
            fill(&messages.number_invalid, &[("example", &written(example))])
        }
        NumberError::TooLong => messages.number_too_long.clone(),
        NumberError::TooPrecise(0) => messages.number_whole.clone(),
        NumberError::TooPrecise(places) => {
            fill(&messages.number_places, &[("places", &places.to_string())])
        }
        NumberError::BelowMin(min) => fill(&messages.number_below, &[("min", &written(min))]),
        NumberError::AboveMax(max) => fill(&messages.number_above, &[("max", &written(max))]),
    }
}

/// The story: text that the locale does not explain.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_number(kit: &Kit) -> El {
    let mut draft = NumberDraft::new("12,5");
    draft.touched = true;
    NumberInput::new("number", "Price", &draft, NumberRules::default())
        .hint("In euros.")
        .required()
        .idle()
        .build(kit)
}
