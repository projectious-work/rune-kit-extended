//! What the formula input remembers.

use std::fmt;
use std::ops::Range;

use rune::TextEdit;

use super::palette::Group;
use super::text;
use crate::model::base::ModelError;
use crate::model::math::{Formula, MOST_BYTES, MathError, MathStyle};

/// What the user is typing into a [`FormulaInput`](super::FormulaInput). The host keeps it. Its debug
/// output does not contain the formula.
#[derive(Clone)]
pub struct FormulaDraft {
    pub(super) edit: TextEdit,
    style: MathStyle,
    formula: Option<Formula>,
    /// What the preview shows: the last text without a mistake, with a box in each empty group.
    pub(super) preview: Option<Formula>,
    error: Option<MathError>,
    pub(super) group: Group,
}

impl fmt::Debug for FormulaDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormulaDraft")
            .field("style", &self.style)
            .finish_non_exhaustive()
    }
}

impl FormulaDraft {
    /// An empty draft of a formula in this style.
    pub fn new(style: MathStyle) -> FormulaDraft {
        FormulaDraft {
            edit: TextEdit::new(""),
            style,
            formula: None,
            preview: None,
            error: None,
            group: Group::default(),
        }
    }

    /// Shows a formula of the host, in TeX without dollar signs. The steps of undo go. A text above
    /// 4,000 bytes changes nothing and gives the limit `formula_bytes`.
    pub fn open(&mut self, tex: &str) -> Result<(), ModelError> {
        if tex.len() > MOST_BYTES {
            return Err(ModelError::LimitExceeded {
                limit: "formula_bytes",
            });
        }
        self.edit.replace_text(tex.to_owned());
        self.edit.clear_history();
        self.edit.set_selection(tex.len(), tex.len());
        self.preview = None;
        self.read();
        Ok(())
    }

    /// The text as it is, also with a mistake in it.
    pub fn tex(&self) -> &str {
        &self.edit.text
    }

    /// The formula, if there is one and it has no mistake.
    pub fn formula(&self) -> Option<&Formula> {
        self.formula.as_ref()
    }

    /// The mistake in the text. An empty text has none.
    pub fn mistake(&self) -> Option<&MathError> {
        self.error.as_ref()
    }

    /// Whether nothing is typed.
    pub fn is_empty(&self) -> bool {
        self.edit.text.trim().is_empty()
    }

    /// Whether the formula stands within a sentence or on its own.
    pub fn style(&self) -> MathStyle {
        self.style
    }

    /// Sets it for a formula within a sentence or on its own.
    pub fn set_style(&mut self, style: MathStyle) {
        if self.style != style {
            self.style = style;
            self.read();
        }
    }

    /// Reads the text after a change.
    pub(super) fn read(&mut self) {
        (self.formula, self.error) = (None, None);
        if self.is_empty() {
            self.preview = None;
            return;
        }
        match Formula::parse(&self.edit.text, self.style) {
            Ok(formula) => {
                let boxes = text::with_boxes(&self.edit.text);
                let boxes = Formula::parse(&boxes, self.style);
                self.preview = Some(boxes.unwrap_or_else(|_| formula.clone()));
                self.formula = Some(formula);
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Where the mistake shows. One at the end of the text shows at what stands before it.
    pub(super) fn marked(&self) -> Option<Range<usize>> {
        let tex = &self.edit.text;
        let at = self.error.as_ref()?.at()?;
        let end = tex.floor_char_boundary(at.end);
        let start = tex.floor_char_boundary(at.start.min(end));
        if start < end {
            return Some(start..end);
        }
        let last = tex[..start].trim_end().char_indices().next_back();
        last.map(|(at, sign)| at..at + sign.len_utf8())
    }

    /// Puts a template at the caret as one step of undo; `true` if something is to be written there.
    pub(super) fn insert(&mut self, template: &str) -> bool {
        let (from, to) = self.edit.range();
        let change = text::insert(&self.edit.text, from..to, template);
        self.edit.clear_extra_carets();
        self.edit.undo_group(|edit| {
            edit.set_selection(change.range.start, change.range.end);
            edit.insert(&change.insert);
            edit.set_selection(change.caret, change.caret);
        });
        self.read();
        change.open
    }

    /// Goes to the next empty group, or the one before; `false` if there is none.
    pub(super) fn step(&mut self, back: bool) -> bool {
        let slot = text::next_slot(&self.edit.text, self.edit.focus, back);
        if let Some(slot) = slot {
            self.edit.clear_extra_carets();
            self.edit.set_selection(slot, slot);
        }
        slot.is_some()
    }
}
