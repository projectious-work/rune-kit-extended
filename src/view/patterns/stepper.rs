//! `Stepper`: the steps of a longer task.

use crate::view::tokens::Readable;
use rune::{Current, El, Tx, el, icon, row, text};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::Emit;
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::PatternTokens;
use crate::view::tokens::{caption, measures};

/// How far a step is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StepState {
    /// Finished.
    Done,
    /// The one the user works on.
    Current,
    /// Not reached yet.
    Upcoming,
    /// It has an error.
    Error,
}

/// One step.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Its identity, unique in the list.
    pub id: Id,
    /// Its name.
    pub label: String,
    /// How far it is.
    pub state: StepState,
}

impl Step {
    /// A step in this state.
    pub fn new(id: Id, label: impl Into<String>, state: StepState) -> Step {
        Step {
            id,
            label: label.into(),
            state,
        }
    }
}

/// The steps of a longer task in order. The host owns their states and decides whether the user may
/// go to a step.
#[must_use = "build gives the element"]
pub struct Stepper<'a> {
    key: String,
    steps: &'a [Step],
    emit: Option<Emit<Id>>,
}

impl<'a> Stepper<'a> {
    /// The steps in order.
    pub fn new(key: impl Into<String>, steps: &'a [Step]) -> Stepper<'a> {
        Stepper {
            key: key.into(),
            steps,
            emit: None,
        }
    }

    /// Reports the step that the user chooses. Without a handler the steps are disabled.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Id, &mut Tx) + 'static,
    ) -> Stepper<'a> {
        self.emit = Some(Emit::new(f));
        self
    }

    /// Enabled controls that report nothing, for the stories.
    #[cfg(feature = "stories")]
    pub(in crate::view) fn idle(mut self) -> Stepper<'a> {
        self.emit = Some(Emit::idle());
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let steps = self.steps.iter().enumerate();
        let items = steps.map(|(i, step)| el().role("listitem").child(self.step(kit, i, step)));
        row()
            .key(self.key.clone())
            .role("list")
            .label(messages.steps.clone())
            .flex_wrap()
            .gap(measures(kit).space.related)
            .items_center()
            .children(items)
    }

    fn step(&self, kit: &Kit, index: usize, step: &Step) -> El {
        let messages = kit.ext::<Messages>();
        let state = match step.state {
            StepState::Done => &messages.step_done,
            StepState::Current => &messages.step_current,
            StepState::Upcoming => &messages.step_upcoming,
            StepState::Error => &messages.step_error,
        };
        let number = (index + 1).to_string();
        let name = fill(
            &messages.step,
            &[
                ("step", &number),
                ("steps", &self.steps.len().to_string()),
                ("label", &step.label),
                ("state", state),
            ],
        );
        let here = step.state == StepState::Current;
        let button = Button::new(&step.label)
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .leading(sign(kit, step.state, number));
        let button = match &self.emit {
            Some(emit) => button.on_press(emit.handler((!here).then(|| step.id.clone()))),
            None => button.disabled(true),
        };
        let button = button
            .build(kit)
            .key(format!("{}/step/{}", self.key, step.id.key_part()))
            .label(name);
        if here {
            button.current(Current::Step)
        } else {
            button
        }
    }
}

/// A glyph or the number in a ring, so that the states differ without color.
fn sign(kit: &Kit, state: StepState, number: String) -> El {
    let tokens = kit.ext::<PatternTokens>();
    let layout = measures(kit);
    let (side, shape) = (layout.icon.large, layout.shape);
    let ring = |width, color| {
        el().size(side, side)
            .radius(shape.full)
            .border(width, color)
            .items_center()
            .justify_center()
            .child(
                text(number)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_base),
            )
    };
    match state {
        StepState::Done => icon(&glyphs::CHECK, side).color(tokens.step_done),
        StepState::Error => icon(&glyphs::WARNING, side).color(tokens.step_error),
        StepState::Current => ring(shape.line_strong, tokens.step_current),
        StepState::Upcoming => ring(shape.line, tokens.step_upcoming),
    }
}
