//! `ChemicalNotation`: a formula or structure without anything around it.

use rune::El;
use rune_kit::Kit;

use super::drawing::{ChemicalDrawing, Look, drawn, window};
use crate::model::chemistry::StructureLook;
use crate::view::messages::ChemistryMessages;

/// A drawing in its own size, for a line of text, a cell or a card.
///
/// ```
/// use rune_kit_extended::model::chemistry::Equation;
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::chemistry::ChemicalNotation;
///
/// let water = Equation::parse("H2O")?;
/// let element = ChemicalNotation::new(water).build(&Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::chemistry::ChemistryError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChemicalNotation {
    drawing: ChemicalDrawing,
    label: Option<String>,
    size: Option<f32>,
    width: Option<f32>,
    look: StructureLook,
}

impl ChemicalNotation {
    /// A formula, structure or scheme. A screen reader says its plain text.
    pub fn new(drawing: impl Into<ChemicalDrawing>) -> ChemicalNotation {
        ChemicalNotation {
            drawing: drawing.into(),
            label: None,
            size: None,
            width: None,
            look: StructureLook::default(),
        }
    }

    /// Another accessible name, such as that of the substance.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The size of its letters in points, instead of that of running text. A bond of a structure is
    /// about twice as long.
    pub fn size(mut self, points: f32) -> Self {
        self.size = Some(points);
        self
    }

    /// The width that it should not exceed: formulas and schemes go on in the next line, and what
    /// is still wider gets smaller, down to three quarters, a structure to three fifths.
    /// Without it that is the window.
    pub fn width(mut self, points: f32) -> Self {
        self.width = Some(points);
        self
    }

    /// Which atoms a structure writes and how.
    pub fn look(mut self, look: StructureLook) -> Self {
        self.look = look;
        self
    }

    /// The element.
    pub fn build(self, kit: &Kit) -> El {
        let look = Look::of(kit, self.size, self.look);
        let width = self.width.unwrap_or_else(|| window(kit));
        let (element, _) = drawn(&self.drawing, width, &look, kit);
        let label = self.label;
        let words = || self.drawing.spoken(&kit.ext::<ChemistryMessages>());
        element.role("img").label(label.unwrap_or_else(words))
    }
}
