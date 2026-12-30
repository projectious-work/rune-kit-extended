//! Formulas that were set once and stay, because a view is built again for every change.

use std::cell::RefCell;
use std::collections::HashMap;

use rune_kit::Kit;

use crate::model::math::{Formula, MathError, MathStyle};
use crate::view::messages::MathMessages;
use crate::view::render::letter_size;

/// How many formulas stay.
const KEPT: usize = 512;

type Set = HashMap<(String, MathStyle), Result<Formula, MathError>>;

thread_local! {
    static FORMULAS: RefCell<Set> = RefCell::default();
}

/// The same as [`Formula::parse`], but a text that was read lately is not read again. Meant for
/// views, which are built often.
///
/// # Errors
///
/// Those of [`Formula::parse`].
pub fn math(tex: &str, style: MathStyle) -> Result<Formula, MathError> {
    // A long text is refused without being kept.
    if tex.len() > crate::model::math::MOST_BYTES {
        return Formula::parse(tex, style);
    }
    FORMULAS.with_borrow_mut(|kept| {
        let key = (tex.to_owned(), style);
        if let Some(found) = kept.get(&key) {
            return found.clone();
        }
        let found = Formula::parse_among(tex, style, |sign| Some(letter_size(sign)));
        if kept.len() >= KEPT {
            kept.clear();
        }
        kept.insert(key, found.clone());
        found
    })
}

/// What a voice says for a formula, in the language of the kit.
pub fn math_words(formula: &Formula, kit: &Kit) -> String {
    kit.ext::<MathMessages>().say(formula)
}
