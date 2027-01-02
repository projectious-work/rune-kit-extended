//! `ChemicalDrawing`: what the components of this module draw.

use rune::{El, TextStyle};
use rune_kit::Kit;

use crate::model::chemistry::{Equation, Scheme, Sketch, Structure, StructureLook};
use crate::view::messages::{ChemistryMessages, fill};
use crate::view::render::{letters, sketched};
use crate::view::tokens::{ChemistryTokens, text_roles};

/// The least size of letters that is drawn to make a drawing fit, as a share of the wanted size: in
/// a line of text, and in a structure, whose few letters stand far apart.
const LEAST: f32 = 0.75;
const LEAST_STRUCTURE: f32 = 0.6;

/// A formula, a structure or a scheme.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ChemicalDrawing {
    /// A formula or a reaction in a line.
    Equation(Equation),
    /// One structure.
    Structure(Structure),
    /// Structures, formulas and arrows beside each other.
    Scheme(Scheme),
}

impl From<Equation> for ChemicalDrawing {
    fn from(equation: Equation) -> ChemicalDrawing {
        ChemicalDrawing::Equation(equation)
    }
}

impl From<Structure> for ChemicalDrawing {
    fn from(structure: Structure) -> ChemicalDrawing {
        ChemicalDrawing::Structure(structure)
    }
}

impl From<Scheme> for ChemicalDrawing {
    fn from(scheme: Scheme) -> ChemicalDrawing {
        ChemicalDrawing::Scheme(scheme)
    }
}

impl ChemicalDrawing {
    /// The drawing in one line of plain text: the formula, or the names and molecular formulas of
    /// its structures. `None` for a structure without a molecular formula.
    pub fn text(&self) -> Option<String> {
        match self {
            ChemicalDrawing::Equation(equation) => Some(equation.text()),
            ChemicalDrawing::Structure(structure) => structure.formula_text(),
            ChemicalDrawing::Scheme(scheme) => Some(scheme.text()),
        }
    }

    /// What a screen reader says below the title.
    pub(super) fn spoken(&self, words: &ChemistryMessages) -> String {
        self.text().unwrap_or_else(|| {
            let atoms = match self {
                ChemicalDrawing::Structure(structure) => structure.atoms(),
                _ => 0,
            };
            fill(&words.structure, &[("atoms", &atoms.to_string())])
        })
    }

    /// The places in space that the drawing does not show.
    pub(super) fn unshown(&self) -> usize {
        match self {
            ChemicalDrawing::Equation(_) => 0,
            ChemicalDrawing::Structure(structure) => structure.unshown(),
            ChemicalDrawing::Scheme(scheme) => scheme.unshown(),
        }
    }

    /// Whether it has carbon atoms that are only corners.
    pub(super) fn has_corners(&self) -> bool {
        match self {
            ChemicalDrawing::Equation(_) => false,
            ChemicalDrawing::Structure(structure) => structure.has_corners(),
            ChemicalDrawing::Scheme(scheme) => scheme.structures().any(|(s, _)| s.has_corners()),
        }
    }

    fn sketch(&self, width: f32, look: &Look) -> Sketch {
        let (size, structure) = (look.size, look.structure);
        let measure = letters(look.font);
        let draw = |size: f32| match self {
            ChemicalDrawing::Equation(e) => e.sketch_within(width, size, &measure),
            ChemicalDrawing::Structure(s) => s.sketch(size, structure, &measure),
            ChemicalDrawing::Scheme(s) => s.sketch_within(width, size, structure, &measure),
        };
        let drawn = draw(size);
        if drawn.size[0] <= width {
            return drawn;
        }
        let least = match self {
            ChemicalDrawing::Structure(_) => LEAST_STRUCTURE,
            _ => LEAST,
        };
        // Everything grows with the letters, but for the last line break and rounding.
        draw(size * (0.995 * width / drawn.size[0]).clamp(least, 1.0))
    }
}

/// How a drawing looks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    pub(super) size: f32,
    pub(super) structure: StructureLook,
    pub(super) font: TextStyle,
}

impl Look {
    /// Letters in the size of running text, and the hues of the elements.
    pub(super) fn of(kit: &Kit, size: Option<f32>, structure: StructureLook) -> Look {
        let roles = text_roles(kit);
        let font = roles.style(roles.body);
        Look {
            size: size.unwrap_or(font.size),
            structure,
            font,
        }
    }
}

/// The element of a drawing that should stay below `width` points, and how wide it is.
pub(super) fn drawn(drawing: &ChemicalDrawing, width: f32, look: &Look, kit: &Kit) -> (El, f32) {
    let tokens = kit.ext::<ChemistryTokens>().into_owned();
    let sketch = drawing.sketch(width.max(1.0), look);
    let wide = sketch.size[0].ceil();
    let source = drawing.text();
    let element = sketched(sketch, look.font, move |ink| tokens.of(ink))
        .selection_group(true)
        // All of it is copied as plain text, a part with its letters as they follow each other.
        .selection_copy(move |chosen| {
            let texts = chosen.texts();
            if texts.len() > 1 && texts.iter().all(|t| t.is_whole()) && source.is_some() {
                return source.clone();
            }
            Some(texts.iter().map(|t| t.text()).collect())
        });
    (element, wide)
}

/// The width of the window without its margins: the most that anything can have.
pub(super) fn window(kit: &Kit) -> f32 {
    let window = rune::memo::window_size().map_or(f32::INFINITY, |(width, _)| width);
    window - 2.0 * crate::view::tokens::measures(kit).size.gutter
}
