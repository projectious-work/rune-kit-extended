//! The examples of the page `formula-input`: a law that the user writes, and a text with a mistake
//! (`formula-input@v1`). The gallery is the host and keeps the last formula in memory.

use rune::{El, Tx, col};
use rune_kit_extended::model::math::MathStyle;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{FormulaDraft, FormulaInput, FormulaInputEvent};

use super::layout::status;
use super::{Gallery, space};

/// The widest that the input stands on the page.
const WIDTH: f32 = 480.0;

/// The state of the examples.
pub struct FormulaInputs {
    law: FormulaDraft,
    wrong: FormulaDraft,
    said: String,
}

fn draft(tex: &str) -> FormulaDraft {
    let mut draft = FormulaDraft::new(MathStyle::Display);
    let _ = draft.open(tex);
    draft
}

impl FormulaInputs {
    pub fn new() -> FormulaInputs {
        FormulaInputs {
            law: draft(r"\int_{0}^{\infty} e^{-x^2} \, dx = \frac{\sqrt{\pi}}{}"),
            wrong: draft(r"\sqrt{a^2 + b^2} = \gama"),
            said: String::from("Enter keeps the formula."),
        }
    }

    fn event(&mut self, event: FormulaInputEvent) {
        if event == FormulaInputEvent::Submitted {
            self.said = match self.law.formula() {
                Some(formula) => format!("Kept in memory: {}", formula.tex()),
                None => String::from("There is no formula to keep yet."),
            };
        }
    }
}

fn law(state: &mut Gallery) -> &mut FormulaDraft {
    &mut state.formula_input.law
}

fn wrong(state: &mut Gallery) -> &mut FormulaDraft {
    &mut state.formula_input.wrong
}

/// A field with a formula that is not finished.
pub fn field(state: &Gallery, k: &Kit) -> El {
    let input = FormulaInput::new("formula", "Formula", &state.formula_input.law)
        .hint("TeX, as in many text programs. Tab goes to the next empty box.")
        .on_event(law, |state: &mut Gallery, event, _: &mut Tx| {
            state.formula_input.event(event);
        });
    col()
        .w_full()
        .max_w(WIDTH)
        .gap(space::of(k).group)
        .child(input.build(k))
        .child(status(k, "formula-said", &state.formula_input.said))
}

/// A field with a command that does not exist.
pub fn mistake(state: &Gallery, k: &Kit) -> El {
    let input = FormulaInput::new("formula-mistake", "Formula", &state.formula_input.wrong)
        .on_event(wrong, |_: &mut Gallery, _, _: &mut Tx| {});
    col().w_full().max_w(WIDTH).child(input.build(k))
}
