//! `SignaturePad`: a place to sign by hand, or by name (`special-inputs`).

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{Drag, El, Phase, TextEdit, Tx, TxHandler, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput};

use super::super::field_frame::{Frame, frame_setters};
use crate::model::form::Signature;
use crate::view::messages::{InputMessages, Messages};
use crate::view::render::pen_lines;
use crate::view::tokens::{measures, text_roles};

/// The height of the pad as a share of its width.
const HEIGHT: f32 = 0.4;
/// Where the line to sign on stands, as a share of the height.
const GROUND: f32 = 0.75;

/// What the user has signed with so far. The host keeps it. Its debug output contains neither the
/// name nor the lines.
#[derive(Clone, Default)]
pub struct SignatureDraft {
    drawn: Signature,
    name: TextEdit,
    by_name: bool,
    /// Whether a line is being drawn.
    drawing: bool,
}

impl fmt::Debug for SignatureDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignatureDraft").finish_non_exhaustive()
    }
}

/// A finished signature. Its debug output names neither the lines nor the name.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum SignatureValue {
    /// It was drawn.
    Drawn(Signature),
    /// The user typed the name instead.
    Typed(String),
}

impl fmt::Debug for SignatureValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SignatureValue::Drawn(_) => "Drawn(..)",
            SignatureValue::Typed(_) => "Typed(..)",
        })
    }
}

impl SignatureDraft {
    /// A draft that shows a stored signature.
    pub fn of(value: SignatureValue) -> SignatureDraft {
        let mut draft = SignatureDraft::default();
        match value {
            SignatureValue::Drawn(drawn) => draft.drawn = drawn,
            SignatureValue::Typed(name) => {
                draft.name.replace_text(name);
                draft.by_name = true;
            }
        }
        draft
    }

    /// The signature; none while the pad or the name is empty.
    pub fn value(&self) -> Option<SignatureValue> {
        let name = self.name.text.trim();
        if self.by_name {
            (!name.is_empty()).then(|| SignatureValue::Typed(name.to_owned()))
        } else {
            (!self.drawn.is_empty()).then(|| SignatureValue::Drawn(self.drawn.clone()))
        }
    }

    fn drag(&mut self, drag: &Drag) -> bool {
        if drag.w <= 0.0 {
            return false;
        }
        let at = [drag.x / drag.w, drag.y / drag.w];
        match drag.phase {
            Phase::Down => {
                self.drawing = self.drawn.begin(at);
                false
            }
            Phase::Move => {
                if self.drawing {
                    self.drawn.go_on(at);
                }
                false
            }
            Phase::Up => {
                if self.drawing {
                    self.drawn.go_on(at);
                }
                std::mem::take(&mut self.drawing)
            }
        }
    }
}

/// What a button of the pad does.
#[derive(Clone, Copy)]
enum Act {
    Undo,
    Clear,
    Switch,
}

/// Connects the pad to the host, whose type it does not name.
trait Wire {
    fn pad(&self, pad: El) -> El;
    fn name(&self, input: TextInput) -> TextInput;
    fn act(&self, act: Act, focus: String) -> TxHandler;
}

type Changed<S> = Rc<dyn Fn(&mut S, &mut Tx)>;

struct Host<S> {
    draft: fn(&mut S) -> &mut SignatureDraft,
    changed: Changed<S>,
}

impl<S: 'static> Wire for Host<S> {
    fn pad(&self, pad: El) -> El {
        let (draft, changed) = (self.draft, Rc::clone(&self.changed));
        pad.on_drag(move |s: &mut S, drag: &mut Drag, tx| {
            if draft(s).drag(drag) {
                changed(s, tx);
            }
        })
        // A finger draws from where it lands instead of moving the page.
        .touch_drags_at_once()
    }

    fn name(&self, input: TextInput) -> TextInput {
        let (draft, changed) = (self.draft, Rc::clone(&self.changed));
        input
            .on_edit(move |s: &mut S| &mut draft(s).name)
            .on_change(move |s: &mut S, tx: &mut Tx| changed(s, tx))
    }

    fn act(&self, act: Act, focus: String) -> TxHandler {
        let (draft, changed) = (self.draft, Rc::clone(&self.changed));
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let own = draft(s);
            match act {
                Act::Undo => own.drawn.undo(),
                Act::Clear => own.drawn = Signature::default(),
                Act::Switch => own.by_name = !own.by_name,
            }
            tx.focus(focus.clone(), true);
            changed(s, tx);
        })
    }
}

/// A place to sign with a finger, a pen or the mouse. Who cannot draw types the name instead: the
/// button below the pad switches.
///
/// ```
/// # use rune_kit_extended::view::patterns::{SignatureDraft, SignaturePad};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     signature: SignatureDraft,
/// }
/// let app = App { signature: SignatureDraft::default() };
/// let element = SignaturePad::new("signature", "Signature", &app.signature)
///     .on_change(|app: &mut App| &mut app.signature, |app, _| {
///         // `None` while nothing is there.
///         let _value = app.signature.value();
///     })
///     .build(&Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct SignaturePad<'a> {
    frame: Frame,
    draft: &'a SignatureDraft,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> SignaturePad<'a> {
    /// A field with this label.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        draft: &'a SignatureDraft,
    ) -> SignaturePad<'a> {
        SignaturePad {
            frame: Frame::new(key, label),
            draft,
            wire: None,
        }
    }

    frame_setters!();

    /// Tells the host after each finished line and each change of the name; `draft` finds the
    /// [`SignatureDraft`] in the host. Without it the field is disabled.
    pub fn on_change<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut SignatureDraft,
        changed: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some(Box::new(Host {
            draft,
            changed: Rc::new(changed),
        }));
        self
    }

    /// The element.
    pub fn build(mut self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let texts = kit.ext::<InputMessages>();
        let layout = measures(kit);
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let wire = wire.as_deref();
        let key = self.frame.key.clone();
        let label = self.frame.shown_label(&messages);
        let width = layout.size.reading / 2.0;
        let own = if self.draft.by_name {
            let roles = text_roles(kit);
            let input = TextInput::new(&self.draft.name)
                .label(texts.signature_name.clone())
                .placeholder(texts.signature_name.clone())
                .text_style(roles.style(roles.h4))
                .width(None)
                .invalid(self.frame.error.is_some());
            let input = match wire {
                Some(wire) => wire.name(input),
                None => input.disabled(true),
            };
            input.build(kit).key(format!("{key}/name"))
        } else {
            self.pad(kit, &texts, wire, label.clone(), width)
        };
        let some = !self.draft.drawn.is_empty() && !self.draft.by_name;
        let switch = if self.draft.by_name {
            &texts.signature_draw
        } else {
            &texts.signature_type
        };
        // What was pressed may be disabled afterwards, so the focus goes to what always works.
        let button = |name: &str, label: &str, act, on: bool| {
            let button = Button::new(label.to_owned())
                .variant(ButtonVariant::Ghost)
                .press_on_return(true);
            let button = match wire.filter(|_| on) {
                Some(wire) => button.on_press(wire.act(act, format!("{key}/switch"))),
                None => button.disabled(true),
            };
            button.build(kit).key(format!("{key}/{name}"))
        };
        let mut buttons = row().w_full().flex_wrap().gap(layout.space.related);
        if !self.draft.by_name {
            buttons = buttons
                .child(button("undo", &texts.signature_undo, Act::Undo, some))
                .child(button("clear", &texts.signature_clear, Act::Clear, some));
        }
        let buttons = buttons.child(button("switch", switch, Act::Switch, true));
        let control = col()
            .role("group")
            .label(label)
            .w_full()
            .max_w(width)
            .gap(layout.space.related)
            .child(own)
            .child(buttons);
        self.frame.wrap(kit, &messages, None, control)
    }

    fn pad(
        &self,
        kit: &Kit,
        texts: &InputMessages,
        wire: Option<&dyn Wire>,
        label: String,
        width: f32,
    ) -> El {
        let layout = measures(kit);
        let empty = self.draft.drawn.is_empty();
        let line = if self.frame.error.is_some() {
            kit.c.danger.fg
        } else {
            kit.c.border_base
        };
        let said = if empty {
            &texts.signature_empty
        } else {
            &texts.signature_there
        };
        // The line to sign on lies behind what is drawn.
        let ground = col()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .px(layout.space.panel)
            .a11y_hidden()
            .child(el().w_full().grow(GROUND))
            .child(el().w_full().h(layout.shape.line).fill(kit.c.border_base))
            .child(
                col()
                    .w_full()
                    .grow(1.0 - GROUND)
                    .py(layout.space.hairline)
                    .children(empty.then(|| {
                        text(texts.signature_hint.clone())
                            .readable(kit)
                            .font(kit.ty.small)
                            .color(kit.c.text_muted)
                    })),
            );
        let pad = col()
            .key(format!("{}/pad", self.frame.key))
            .role("img")
            .label(label)
            .description(said.clone())
            .w_full()
            .max_w(width)
            .max_h(width * HEIGHT)
            .aspect_fit(1.0 / HEIGHT)
            .radius(layout.shape.control)
            .border(layout.shape.line, line)
            .child(ground)
            .child(
                col()
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .child(pen_lines(self.draft.drawn.lines(), kit.c.text_strong)),
            );
        match wire {
            Some(wire) => wire.pad(pad),
            None => pad,
        }
    }
}
